//! Camada de aplicação do `armazem` no Módulo 09.
//!
//! Neste módulo o serviço conecta o armazenamento local, a importação e o
//! cluster real por RPC TCP. O Módulo 10 acrescenta observabilidade,
//! protocolo administrativo v2, perfil rápido do WAL e caos sobre esta mesma
//! base.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

use armazem_core::{Armazem, Chave, ErroArmazem, Metricas, MetricasSnapshot, Resultado, Valor};
use armazem_import::Importador;
use armazem_persist::{Fsync, Persistente};
use armazem_store::ArmazemSharded;

pub mod cluster;
pub use cluster::{ArmazemReplicado, ClusterRuntime, ConfigCluster, JournalRaft};

/// Onde os dados ficam guardados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModoArmazenamento {
    Memoria,
    Arquivo(String),
    Cluster(ConfigCluster),
}

/// Configuração validada do serviço.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigServico {
    pub modo: ModoArmazenamento,
    pub shards: usize,
    pub capacidade_importacao: usize,
    pub fsync: Fsync,
    pub usar_mmap: bool,
}

impl Default for ConfigServico {
    fn default() -> Self {
        Self {
            modo: ModoArmazenamento::Memoria,
            shards: 8,
            capacidade_importacao: 64,
            fsync: Fsync::Sempre,
            usar_mmap: false,
        }
    }
}

#[derive(Debug)]
pub enum ErroServico {
    Configuracao(String),
    Armazem(ErroArmazem),
    Persistencia(String),
}

impl fmt::Display for ErroServico {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Configuracao(detalhe) => write!(formatter, "configuração inválida: {detalhe}"),
            Self::Armazem(erro) => write!(formatter, "{erro}"),
            Self::Persistencia(detalhe) => write!(formatter, "persistência: {detalhe}"),
        }
    }
}

impl std::error::Error for ErroServico {}

impl From<ErroArmazem> for ErroServico {
    fn from(erro: ErroArmazem) -> Self {
        Self::Armazem(erro)
    }
}

/// Serviço de aplicação usado pelo servidor e, no Módulo 10, também pela CLI.
pub struct Servico {
    armazem: Arc<dyn Armazem>,
    importador: Mutex<Option<Importador>>,
    metricas: Metricas,
    config: ConfigServico,
    cluster: Option<Arc<ClusterRuntime>>,
    encerrado: Mutex<bool>,
}

impl Servico {
    /// Abre o serviço local ou cluster.
    ///
    /// # Errors
    ///
    /// Retorna erro de configuração, persistência, diário do cluster ou
    /// armazenamento.
    pub fn abrir(config: ConfigServico) -> Result<Self, ErroServico> {
        let (armazem, metricas, cluster): (
            Arc<dyn Armazem>,
            Metricas,
            Option<Arc<ClusterRuntime>>,
        ) = match &config.modo {
            ModoArmazenamento::Memoria => {
                let store = ArmazemSharded::novo(config.shards)
                    .map_err(|erro| ErroServico::Configuracao(erro.to_string()))?;
                let metricas = store.metricas();
                (Arc::new(store), metricas, None)
            }
            ModoArmazenamento::Arquivo(caminho) => {
                if config.usar_mmap && std::path::Path::new(caminho).exists() {
                    Persistente::verificar_com_mmap(caminho)
                        .map_err(|erro| ErroServico::Persistencia(erro.to_string()))?;
                }
                let persistente = Persistente::abrir(caminho, config.shards, config.fsync)
                    .map_err(|erro| ErroServico::Persistencia(erro.to_string()))?;
                let metricas = persistente.metricas();
                (Arc::new(persistente), metricas, None)
            }
            ModoArmazenamento::Cluster(cluster_config) => {
                let persistente =
                    Persistente::abrir(&cluster_config.data_dir, config.shards, config.fsync)
                        .map_err(|erro| ErroServico::Persistencia(erro.to_string()))?;
                let metricas = persistente.metricas();
                let local: Arc<dyn Armazem> = Arc::new(persistente);
                let runtime = ClusterRuntime::abrir(cluster_config.clone(), local)
                    .map_err(ErroServico::Configuracao)?;
                let replicado: Arc<dyn Armazem> =
                    Arc::new(ArmazemReplicado::novo(Arc::clone(&runtime)));
                (replicado, metricas, Some(runtime))
            }
        };
        let importador = Importador::novo(
            Arc::clone(&armazem),
            config.capacidade_importacao,
            metricas.clone(),
        )
        .map_err(ErroServico::Armazem)?;
        Ok(Self {
            armazem,
            importador: Mutex::new(Some(importador)),
            metricas,
            config,
            cluster,
            encerrado: Mutex::new(false),
        })
    }

    #[must_use]
    pub fn config(&self) -> &ConfigServico {
        &self.config
    }

    #[must_use]
    pub fn metricas(&self) -> Metricas {
        self.metricas.clone()
    }

    #[must_use]
    pub fn metricas_snapshot(&self) -> MetricasSnapshot {
        self.metricas.snapshot()
    }

    pub fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        self.verificar_aberto()?;
        self.armazem.inserir(chave, valor)
    }

    pub fn obter(&self, chave: &Chave) -> Resultado<Valor> {
        self.verificar_aberto()?;
        self.armazem.obter(chave)
    }

    pub fn remover(&self, chave: &Chave) -> Resultado<Valor> {
        self.verificar_aberto()?;
        self.armazem.remover(chave)
    }

    pub fn listar(&self, prefixo: &str) -> Resultado<Vec<Chave>> {
        self.verificar_aberto()?;
        self.armazem.listar(prefixo)
    }

    pub fn importar(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        self.verificar_aberto()?;
        let guarda = self
            .importador
            .lock()
            .expect("importador sem envenenamento");
        let importador = guarda
            .as_ref()
            .ok_or_else(|| ErroArmazem::FalhaInterna("importador encerrado".to_owned()))?;
        importador.importar(chave, valor)
    }

    /// Fecha o importador, drena e interrompe o cluster, se houver.
    ///
    /// # Errors
    ///
    /// Propaga erro do worker de importação.
    pub fn encerrar(&self) -> Resultado<()> {
        let mut guarda = self
            .importador
            .lock()
            .expect("importador sem envenenamento");
        let resultado = match guarda.take() {
            Some(mut importador) => importador.encerrar(),
            None => Ok(()),
        };
        if let Some(runtime) = &self.cluster {
            runtime.parar();
        }
        *self
            .encerrado
            .lock()
            .expect("estado de encerramento sem envenenamento") = true;
        resultado
    }

    fn verificar_aberto(&self) -> Resultado<()> {
        let encerrado = *self
            .encerrado
            .lock()
            .expect("estado de encerramento sem envenenamento");
        if encerrado {
            Err(ErroArmazem::Encerrado)
        } else {
            Ok(())
        }
    }

    #[must_use]
    pub fn cluster(&self) -> Option<Arc<ClusterRuntime>> {
        self.cluster.clone()
    }

    #[must_use]
    pub fn formatar_saude(&self) -> String {
        let base = match &self.config.modo {
            ModoArmazenamento::Memoria => "modo=memoria".to_owned(),
            ModoArmazenamento::Arquivo(caminho) => format!("modo=arquivo:{caminho}"),
            ModoArmazenamento::Cluster(_) => "modo=cluster".to_owned(),
        };
        match &self.cluster {
            Some(runtime) => format!(
                "ok: {base} cluster_id={} lider={:?} termo={}",
                runtime.id(),
                runtime.lider(),
                runtime.termo()
            ),
            None => format!("ok: {base}"),
        }
    }
}

impl Armazem for Servico {
    fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        self.inserir(chave, valor)
    }

    fn obter(&self, chave: &Chave) -> Resultado<Valor> {
        self.obter(chave)
    }

    fn remover(&self, chave: &Chave) -> Resultado<Valor> {
        self.remover(chave)
    }

    fn listar(&self, prefixo: &str) -> Resultado<Vec<Chave>> {
        self.listar(prefixo)
    }
}

/// Usado apenas para manter o tipo do lock explícito em testes de compilação.
type _GuardaImportador<'a> = MutexGuard<'a, Option<Importador>>;

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn servico_local_encapsula_store_e_importador() {
        let servico = Servico::abrir(ConfigServico::default()).expect("serviço");
        let chave = Chave::nova("sku-1").unwrap();
        servico
            .importar(chave.clone(), Valor::novo(b"abc".to_vec()).unwrap())
            .expect("importar");
        assert_eq!(servico.obter(&chave).expect("obter").as_slice(), b"abc");
        servico.encerrar().expect("encerrar");
        assert_eq!(servico.obter(&chave), Err(ErroArmazem::Encerrado));
    }
}
