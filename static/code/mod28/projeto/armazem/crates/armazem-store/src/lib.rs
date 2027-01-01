//! Adapter em memória com sharding para a porta [`Armazem`].
//!
//! Cada shard tem o próprio `Mutex`: chaves que caem em shards diferentes não
//! disputam o mesmo lock. O handle clonável compartilha o vetor de shards via
//! `Arc`, e o lock nunca escapa de um método.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use armazem_core::{Armazem, Chave, ErroArmazem, Metricas, MetricasSnapshot, Resultado, Valor};

/// Limite superior de shards aceito pelo adapter.
pub const MAX_SHARDS: usize = 64;

type Mapa = BTreeMap<String, Vec<u8>>;

/// Armazém em memória particionado por hash estável da chave.
#[derive(Clone)]
pub struct ArmazemSharded {
    shards: Arc<Vec<Mutex<Mapa>>>,
    metricas: Metricas,
}

impl ArmazemSharded {
    /// Cria um armazém com a quantidade de shards informada.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroArmazem::Configuracao`] quando `shards` está fora de
    /// `1..=MAX_SHARDS`.
    pub fn novo(shards: usize) -> Resultado<Self> {
        if !(1..=MAX_SHARDS).contains(&shards) {
            return Err(ErroArmazem::Configuracao(format!(
                "shards deve estar entre 1 e {MAX_SHARDS} (recebido {shards})"
            )));
        }
        let shards = (0..shards).map(|_| Mutex::new(BTreeMap::new())).collect();
        Ok(Self {
            shards: Arc::new(shards),
            metricas: Metricas::nova(),
        })
    }

    /// Devolve um handle clonável para as métricas deste armazém.
    #[must_use]
    pub fn metricas(&self) -> Metricas {
        self.metricas.clone()
    }

    /// Retrato atual dos contadores.
    #[must_use]
    pub fn metricas_snapshot(&self) -> MetricasSnapshot {
        self.metricas.snapshot()
    }

    #[must_use]
    pub fn shards(&self) -> usize {
        self.shards.len()
    }

    /// Hash FNV-1a de 64 bits: estável entre execuções, diferente do
    /// `RandomState` padrão de `HashMap`.
    fn hash(chave: &str) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in chave.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }

    fn indice(&self, chave: &str) -> usize {
        // `as usize` trunca em plataformas de 32 bits; o módulo continua válido.
        (Self::hash(chave) as usize) % self.shards.len()
    }

    fn bloquear(&self, indice: usize) -> Resultado<MutexGuard<'_, Mapa>> {
        self.shards[indice]
            .lock()
            .map_err(|_| ErroArmazem::FalhaInterna("shard envenenado".to_owned()))
    }

    /// Retrato ordenado de todas as chaves e valores, usado em snapshots.
    #[must_use]
    pub fn exportar(&self) -> Vec<(String, Vec<u8>)> {
        let mut itens = Vec::new();
        for indice in 0..self.shards.len() {
            if let Ok(shard) = self.bloquear(indice) {
                itens.extend(
                    shard
                        .iter()
                        .map(|(chave, valor)| (chave.clone(), valor.clone())),
                );
            }
        }
        itens.sort_by(|(a, _), (b, _)| a.cmp(b));
        itens
    }

    /// Indica se a chave existe sem contar como leitura de valor.
    #[must_use]
    pub fn existe(&self, chave: &str) -> bool {
        let indice = self.indice(chave);
        self.bloquear(indice)
            .map(|shard| shard.contains_key(chave))
            .unwrap_or(false)
    }

    /// Soma as quantidades dos shards, travando um de cada vez.
    ///
    /// Não é um snapshot global: inserções concorrentes podem aparecer em
    /// alguns shards e não em outros.
    #[must_use]
    pub fn quantidade(&self) -> usize {
        (0..self.shards.len())
            .filter_map(|indice| self.bloquear(indice).ok().map(|mapa| mapa.len()))
            .sum()
    }
}

impl Armazem for ArmazemSharded {
    fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()> {
        let indice = self.indice(chave.as_str());
        let mut shard = match self.bloquear(indice) {
            Ok(shard) => shard,
            Err(erro) => {
                self.metricas.registrar_erro();
                return Err(erro);
            }
        };
        shard.insert(chave.as_str().to_owned(), valor.into_bytes());
        drop(shard);
        self.metricas.registrar_insercao();
        Ok(())
    }

    fn obter(&self, chave: &Chave) -> Resultado<Valor> {
        self.metricas.registrar_leitura();
        let indice = self.indice(chave.as_str());
        let shard = match self.bloquear(indice) {
            Ok(shard) => shard,
            Err(erro) => {
                self.metricas.registrar_erro();
                return Err(erro);
            }
        };
        let bytes = match shard.get(chave.as_str()).cloned() {
            Some(bytes) => bytes,
            None => {
                self.metricas.registrar_erro();
                return Err(ErroArmazem::NaoEncontrado(chave.clone()));
            }
        };
        drop(shard);
        Ok(Valor::novo(bytes)?)
    }

    fn remover(&self, chave: &Chave) -> Resultado<Valor> {
        let indice = self.indice(chave.as_str());
        let mut shard = match self.bloquear(indice) {
            Ok(shard) => shard,
            Err(erro) => {
                self.metricas.registrar_erro();
                return Err(erro);
            }
        };
        let bytes = match shard.remove(chave.as_str()) {
            Some(bytes) => bytes,
            None => {
                self.metricas.registrar_erro();
                return Err(ErroArmazem::NaoEncontrado(chave.clone()));
            }
        };
        drop(shard);
        let valor = Valor::novo(bytes)?;
        self.metricas.registrar_remocao();
        Ok(valor)
    }

    fn listar(&self, prefixo: &str) -> Resultado<Vec<Chave>> {
        // Um shard por vez: não há lock simultâneo de dois shards, portanto
        // não existe ciclo de espera entre operações concorrentes.
        let mut nomes = Vec::new();
        for indice in 0..self.shards.len() {
            let shard = match self.bloquear(indice) {
                Ok(shard) => shard,
                Err(erro) => {
                    self.metricas.registrar_erro();
                    return Err(erro);
                }
            };
            nomes.extend(
                shard
                    .keys()
                    .filter(|chave| chave.starts_with(prefixo))
                    .cloned(),
            );
        }
        nomes.sort();
        nomes
            .into_iter()
            .map(|nome| Chave::nova(nome).map_err(ErroArmazem::from))
            .collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Barrier;
    use std::thread;

    fn chave(texto: &str) -> Chave {
        Chave::nova(texto).expect("chave de teste")
    }

    fn valor(texto: &str) -> Valor {
        Valor::novo(texto.as_bytes().to_vec()).expect("valor de teste")
    }

    fn armazem() -> ArmazemSharded {
        ArmazemSharded::novo(4).expect("4 shards")
    }

    #[test]
    fn rejeita_quantidade_invalida_de_shards() {
        assert!(matches!(
            ArmazemSharded::novo(0),
            Err(ErroArmazem::Configuracao(_))
        ));
        assert!(matches!(
            ArmazemSharded::novo(MAX_SHARDS + 1),
            Err(ErroArmazem::Configuracao(_))
        ));
    }

    #[test]
    fn contrato_inserir_obter_sobrescrever() {
        let armazem = armazem();
        armazem
            .inserir(chave("sku-1"), valor("abc"))
            .expect("insercao");
        assert_eq!(
            armazem.obter(&chave("sku-1")).expect("obter").as_slice(),
            b"abc"
        );

        armazem
            .inserir(chave("sku-1"), valor("defg"))
            .expect("sobrescrever");
        assert_eq!(
            armazem.obter(&chave("sku-1")).expect("obter").as_slice(),
            b"defg"
        );
        assert_eq!(armazem.quantidade(), 1);
    }

    #[test]
    fn contrato_chave_ausente_e_remocao() {
        let armazem = armazem();
        let ausente = chave("sku-9");
        assert_eq!(
            armazem.obter(&ausente),
            Err(ErroArmazem::NaoEncontrado(ausente.clone()))
        );
        assert_eq!(
            armazem.remover(&ausente),
            Err(ErroArmazem::NaoEncontrado(ausente))
        );

        armazem
            .inserir(chave("sku-2"), valor("xyz"))
            .expect("insercao");
        let removido = armazem.remover(&chave("sku-2")).expect("remocao");
        assert_eq!(removido.as_slice(), b"xyz");
        assert_eq!(armazem.quantidade(), 0);
    }

    #[test]
    fn contrato_listar_ordenado_entre_shards() {
        let armazem = armazem();
        for (k, v) in [
            ("sku-b", "2"),
            ("sku-a", "1"),
            ("outro", "3"),
            ("sku-d", "4"),
            ("sku-c", "5"),
        ] {
            armazem.inserir(chave(k), valor(v)).expect("insercao");
        }

        let lista = armazem.listar("sku-").expect("listar");
        let nomes: Vec<&str> = lista.iter().map(Chave::as_str).collect();
        assert_eq!(nomes, ["sku-a", "sku-b", "sku-c", "sku-d"]);
        assert_eq!(armazem.listar("nada").expect("listar vazio").len(), 0);
    }

    #[test]
    fn clone_compartilha_estado_e_outras_chaves() {
        let original = armazem();
        let copia = original.clone();
        original
            .inserir(chave("sku-1"), valor("abc"))
            .expect("insercao");
        assert_eq!(
            copia.obter(&chave("sku-1")).expect("obter").as_slice(),
            b"abc"
        );
        copia
            .inserir(chave("sku-2"), valor("def"))
            .expect("insercao");
        assert_eq!(original.quantidade(), 2);
    }

    #[test]
    fn metricas_contam_sucesso_e_erro() {
        let armazem = armazem();
        let metricas = armazem.metricas();
        assert_eq!(metricas.snapshot(), MetricasSnapshot::default());

        armazem
            .inserir(chave("sku-1"), valor("abc"))
            .expect("insercao");
        let _ = armazem.obter(&chave("sku-1")).expect("obter");
        assert!(armazem.obter(&chave("ausente")).is_err());
        let _ = armazem.remover(&chave("sku-1")).expect("remover");
        assert!(armazem.remover(&chave("sku-1")).is_err());
        let _ = armazem.listar("sku-").expect("listar");

        let snapshot = metricas.snapshot();
        assert_eq!(snapshot.insercoes, 1);
        assert_eq!(snapshot.leituras, 2);
        assert_eq!(snapshot.remocoes, 1);
        assert_eq!(snapshot.erros, 2);
        assert_eq!(snapshot.importados, 0);
    }

    #[test]
    fn insercoes_concorrentes_preservam_chaves_e_contadores() {
        const THREADS: usize = 4;
        const POR_THREAD: usize = 200;

        let armazem = armazem();
        let metricas = armazem.metricas();
        let barreira = Arc::new(Barrier::new(THREADS));
        let mut handles = Vec::new();

        for thread in 0..THREADS {
            let armazem = armazem.clone();
            let barreira = Arc::clone(&barreira);
            handles.push(thread::spawn(move || {
                barreira.wait();
                for indice in 0..POR_THREAD {
                    let chave = chave(&format!("th-{thread}-k-{indice}"));
                    let valor = valor(&format!("v-{thread}-{indice}"));
                    armazem.inserir(chave, valor).expect("insercao concorrente");
                }
            }));
        }

        for handle in handles {
            handle.join().expect("thread sem panic");
        }

        let total = THREADS * POR_THREAD;
        assert_eq!(armazem.quantidade(), total);
        assert_eq!(metricas.snapshot().insercoes, total as u64);
        assert_eq!(metricas.snapshot().erros, 0);
        let chaves = armazem.listar("th-").expect("listar");
        assert_eq!(chaves.len(), total);
        assert!(
            chaves
                .windows(2)
                .all(|par| par[0].as_str() < par[1].as_str())
        );
    }

    #[test]
    fn leitores_e_escritor_concorrentes_veem_valor_inteiro() {
        let armazem = armazem();
        armazem
            .inserir(chave("sku-hot"), valor("inicial"))
            .expect("insercao");

        let barreira = Arc::new(Barrier::new(4));
        let mut handles = Vec::new();

        let escritor = armazem.clone();
        let barreira_escritor = Arc::clone(&barreira);
        handles.push(thread::spawn(move || {
            barreira_escritor.wait();
            for _ in 0..200 {
                escritor
                    .inserir(chave("sku-hot"), valor("atualizado"))
                    .expect("escrita");
            }
        }));

        for _ in 0..3 {
            let leitor = armazem.clone();
            let barreira_leitor = Arc::clone(&barreira);
            handles.push(thread::spawn(move || {
                barreira_leitor.wait();
                for _ in 0..200 {
                    let bytes = leitor.obter(&chave("sku-hot")).expect("leitura");
                    assert!(
                        bytes.as_slice() == b"inicial" || bytes.as_slice() == b"atualizado",
                        "valor corrompido: {:?}",
                        bytes.as_slice()
                    );
                }
            }));
        }

        for handle in handles {
            handle.join().expect("thread sem panic");
        }
        assert_eq!(
            armazem
                .obter(&chave("sku-hot"))
                .expect("leitura")
                .as_slice(),
            b"atualizado"
        );
    }
}
