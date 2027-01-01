//! Servidor TCP do `armazem` com protocolo binário versionado.
//!
//! O codec e os payloads ficam em `armazem-proto`. Esta crate cuida de
//! handshake, sessão, handler de `GET`/`PUT`/`DELETE`/`SCAN`, fila de escrita
//! limitada, timeout de ociosidade/handshake e shutdown gracioso.

use std::collections::VecDeque;
use std::fmt;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use armazem_core::{Armazem, Chave, ErroArmazem, MetricasSnapshot, Valor};
use armazem_obs::trace::TraceContext;
use armazem_persist::{Fsync, PerfilWal};
use armazem_proto::*;
use armazem_runtime::executor::{Executor, Spawner};
use armazem_runtime::net::{TcpListener, TcpStream};
use armazem_runtime::reactor::{Ou, Reactor};
use armazem_runtime::sinal::Sinal;
use armazem_service::{ConfigCluster, ConfigServico, ModoArmazenamento, Servico};
use armazem_store::MAX_SHARDS;

/// Limite de bytes de respostas aguardando escrita por conexão.
const FILA_MAX_BYTES: usize = 64 * 1024;
/// Maior página de `SCAN` aceita na versão 1.
const SCAN_LIMITE_MAX: u16 = 64;

#[derive(Debug)]
pub enum ErroServidor {
    Configuracao(String),
    Io(io::Error),
    Armazem(ErroArmazem),
    Protocolo(String),
}

impl fmt::Display for ErroServidor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Configuracao(detalhe) => write!(formatter, "configuração inválida: {detalhe}"),
            Self::Io(erro) => write!(formatter, "erro de I/O: {erro}"),
            Self::Armazem(erro) => write!(formatter, "erro do armazém: {erro}"),
            Self::Protocolo(detalhe) => write!(formatter, "erro de protocolo: {detalhe}"),
        }
    }
}

impl std::error::Error for ErroServidor {}

impl From<io::Error> for ErroServidor {
    fn from(erro: io::Error) -> Self {
        Self::Io(erro)
    }
}

impl From<ErroArmazem> for ErroServidor {
    fn from(erro: ErroArmazem) -> Self {
        Self::Armazem(erro)
    }
}

/// Configuração validada do servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub endereco: String,
    pub shards: usize,
    /// Timeout de ociosidade e de handshake, por conexão.
    pub timeout: Duration,
    /// Diretório de dados persistente; `None` mantém tudo em memória.
    pub data_dir: Option<String>,
    /// Política de `fsync` do WAL quando há diretório de dados.
    pub fsync: Fsync,
    /// Valida snapshot e segmentos por `mmap` antes de abrir o diretório.
    pub usar_mmap: bool,
    /// Perfil de leitura do WAL usado pelo serviço.
    pub perfil_wal: PerfilWal,
    /// Capacidade de requisições em voo no controle de sobrecarga.
    pub capacidade_requisicoes: usize,
    /// Id deste nó quando o servidor roda em modo cluster.
    pub cluster_id: Option<usize>,
    /// Endereço TCP de RPCs de consenso quando em modo cluster.
    pub cluster_peer: Option<String>,
    /// Endereços dos membros do cluster, indexados por id.
    pub cluster_membros: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            endereco: "127.0.0.1:7878".to_owned(),
            shards: 8,
            timeout: Duration::from_millis(1_000),
            data_dir: None,
            fsync: Fsync::Sempre,
            usar_mmap: false,
            perfil_wal: PerfilWal::Rapido,
            capacidade_requisicoes: 1024,
            cluster_id: None,
            cluster_peer: None,
            cluster_membros: Vec::new(),
        }
    }
}

impl Config {
    /// Interpreta `--endereco`, `--shards`, `--timeout-ms`, `--data-dir`,
    /// `--fsync` e `--mmap`.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroServidor::Configuracao`] para flag desconhecida, valor
    /// ausente, número inválido ou fora da faixa.
    pub fn parse(args: &[String]) -> Result<Self, ErroServidor> {
        let mut config = Self::default();
        let mut indice = 0;

        while indice < args.len() {
            match args[indice].as_str() {
                "--endereco" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| valor_ausente("--endereco"))?;
                    if valor.trim().is_empty() {
                        return Err(ErroServidor::Configuracao(
                            "--endereco não pode ser vazio".to_owned(),
                        ));
                    }
                    config.endereco = valor.clone();
                    indice += 2;
                }
                "--shards" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| valor_ausente("--shards"))?;
                    let numero: usize = valor.parse().map_err(|_| {
                        ErroServidor::Configuracao(format!(
                            "shards inválido: {valor:?} (use um inteiro entre 1 e {MAX_SHARDS})"
                        ))
                    })?;
                    if !(1..=MAX_SHARDS).contains(&numero) {
                        return Err(ErroServidor::Configuracao(format!(
                            "shards deve estar entre 1 e {MAX_SHARDS} (recebido {numero})"
                        )));
                    }
                    config.shards = numero;
                    indice += 2;
                }
                "--timeout-ms" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| valor_ausente("--timeout-ms"))?;
                    let milissegundos: u64 = valor.parse().map_err(|_| {
                        ErroServidor::Configuracao(format!(
                            "timeout-ms inválido: {valor:?} (use um inteiro entre 1 e 60000)"
                        ))
                    })?;
                    if !(1..=60_000).contains(&milissegundos) {
                        return Err(ErroServidor::Configuracao(format!(
                            "timeout-ms deve estar entre 1 e 60000 (recebido {milissegundos})"
                        )));
                    }
                    config.timeout = Duration::from_millis(milissegundos);
                    indice += 2;
                }
                "--data-dir" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| valor_ausente("--data-dir"))?;
                    if valor.trim().is_empty() {
                        return Err(ErroServidor::Configuracao(
                            "--data-dir não pode ser vazio".to_owned(),
                        ));
                    }
                    config.data_dir = Some(valor.clone());
                    indice += 2;
                }
                "--fsync" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| valor_ausente("--fsync"))?;
                    config.fsync = Fsync::parse(valor).ok_or_else(|| {
                        ErroServidor::Configuracao(format!(
                            "fsync inválido: {valor:?} (use sempre, lote ou nunca)"
                        ))
                    })?;
                    indice += 2;
                }
                "--mmap" => {
                    config.usar_mmap = true;
                    indice += 1;
                }
                "--perfil" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| valor_ausente("--perfil"))?;
                    config.perfil_wal = PerfilWal::parse(valor).ok_or_else(|| {
                        ErroServidor::Configuracao(format!(
                            "perfil inválido: {valor:?} (use baseline ou rapido)"
                        ))
                    })?;
                    indice += 2;
                }
                "--capacidade" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| valor_ausente("--capacidade"))?;
                    let numero: usize = valor.parse().map_err(|_| {
                        ErroServidor::Configuracao(format!(
                            "capacidade inválida: {valor:?} (use um inteiro entre 1 e 100000)"
                        ))
                    })?;
                    if !(1..=100_000).contains(&numero) {
                        return Err(ErroServidor::Configuracao(format!(
                            "capacidade deve estar entre 1 e 100000 (recebido {numero})"
                        )));
                    }
                    config.capacidade_requisicoes = numero;
                    indice += 2;
                }
                "--cluster-id" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| valor_ausente("--cluster-id"))?;
                    let id: usize = valor.parse().map_err(|_| {
                        ErroServidor::Configuracao(format!("cluster-id inválido: {valor:?}"))
                    })?;
                    config.cluster_id = Some(id);
                    indice += 2;
                }
                "--cluster-peer" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| valor_ausente("--cluster-peer"))?;
                    if valor.trim().is_empty() {
                        return Err(ErroServidor::Configuracao(
                            "--cluster-peer não pode ser vazio".to_owned(),
                        ));
                    }
                    config.cluster_peer = Some(valor.clone());
                    indice += 2;
                }
                "--cluster-membros" => {
                    let valor = args
                        .get(indice + 1)
                        .ok_or_else(|| valor_ausente("--cluster-membros"))?;
                    let membros: Vec<String> = valor
                        .split(',')
                        .map(|item| item.trim().to_owned())
                        .filter(|item| !item.is_empty())
                        .collect();
                    if membros.is_empty() {
                        return Err(ErroServidor::Configuracao(
                            "--cluster-membros não pode ser vazio".to_owned(),
                        ));
                    }
                    config.cluster_membros = membros;
                    indice += 2;
                }
                desconhecido => {
                    return Err(ErroServidor::Configuracao(format!(
                        "argumento desconhecido: {desconhecido}"
                    )));
                }
            }
        }

        let tem_cluster = config.cluster_id.is_some()
            || config.cluster_peer.is_some()
            || !config.cluster_membros.is_empty();
        if tem_cluster {
            let id = config.cluster_id.ok_or_else(|| {
                ErroServidor::Configuracao("modo cluster exige --cluster-id".to_owned())
            })?;
            if config.cluster_peer.is_none() {
                return Err(ErroServidor::Configuracao(
                    "modo cluster exige --cluster-peer".to_owned(),
                ));
            }
            if config.cluster_membros.is_empty() {
                return Err(ErroServidor::Configuracao(
                    "modo cluster exige --cluster-membros".to_owned(),
                ));
            }
            if id >= config.cluster_membros.len() {
                return Err(ErroServidor::Configuracao(format!(
                    "cluster-id {id} fora de 0..{}",
                    config.cluster_membros.len()
                )));
            }
            if config.data_dir.is_none() {
                return Err(ErroServidor::Configuracao(
                    "modo cluster exige --data-dir".to_owned(),
                ));
            }
        }
        Ok(config)
    }
}

fn valor_ausente(flag: &str) -> ErroServidor {
    ErroServidor::Configuracao(format!("valor ausente para {flag}"))
}

/// Executa o servidor com relógio real, sem callback de prontidão.
///
/// # Errors
///
/// Propaga erros de configuração do adapter, I/O e do armazém.
pub fn executar(config: Config) -> Result<MetricasSnapshot, ErroServidor> {
    executar_com(config, |_| {})
}

/// Executa o servidor e chama `ao_vincular` com o endereço efetivamente
/// vinculado antes de entrar no laço de eventos.
///
/// # Errors
///
/// Propaga erros de configuração do adapter, I/O e do armazém.
pub fn executar_com<F>(config: Config, ao_vincular: F) -> Result<MetricasSnapshot, ErroServidor>
where
    F: FnOnce(SocketAddr),
{
    executar_com_sinal(config, ao_vincular, Sinal::novo())
}

/// Como [`executar_com`], mas recebe um [`Sinal`] externo para encerrar o
/// servidor em testes ou por outro componente do processo.
///
/// # Errors
///
/// Propaga erros de configuração do adapter, I/O e do armazém.
pub fn executar_com_sinal<F>(
    config: Config,
    ao_vincular: F,
    shutdown: Sinal,
) -> Result<MetricasSnapshot, ErroServidor>
where
    F: FnOnce(SocketAddr),
{
    let mut executor = Executor::novo().map_err(ErroServidor::Io)?;
    let reator = executor.reator();
    let modo = match (&config.cluster_id, &config.cluster_peer, &config.data_dir) {
        (Some(id), Some(peer), Some(dir)) => ModoArmazenamento::Cluster(ConfigCluster {
            id: *id,
            total: config.cluster_membros.len(),
            endereco_peer: peer.clone(),
            membros: config.cluster_membros.clone(),
            data_dir: dir.clone(),
            limiar_snapshot: 64,
        }),
        (None, _, Some(dir)) => ModoArmazenamento::Arquivo(dir.clone()),
        (None, _, None) => ModoArmazenamento::Memoria,
        _ => {
            return Err(ErroServidor::Configuracao(
                "configuracao de cluster incompleta".to_owned(),
            ));
        }
    };
    let servico = Arc::new(
        Servico::abrir(ConfigServico {
            modo,
            shards: config.shards,
            capacidade_importacao: 64,
            fsync: config.fsync,
            perfil_wal: config.perfil_wal,
            usar_mmap: config.usar_mmap,
            capacidade_requisicoes: config.capacidade_requisicoes,
        })
        .map_err(|erro| ErroServidor::Armazem(ErroArmazem::FalhaInterna(erro.to_string())))?,
    );
    let listener = TcpListener::vincular(&reator, config.endereco.as_str())?;
    let endereco = listener.endereco()?;
    ao_vincular(endereco);

    let spawner = executor.spawner();
    let timeout = config.timeout;
    let resultado = executor.block_on(servir(
        listener,
        Arc::clone(&servico),
        reator,
        spawner,
        timeout,
        shutdown,
    ));
    let _ = servico.encerrar();
    resultado?;
    Ok(servico.metricas_snapshot())
}

async fn servir(
    listener: TcpListener,
    servico: Arc<Servico>,
    reator: Arc<Reactor>,
    spawner: Spawner,
    timeout: Duration,
    shutdown: Sinal,
) -> Result<(), ErroServidor> {
    loop {
        match Reactor::selecionar(listener.aceitar(), shutdown.esperar()).await {
            Ou::Primeiro(resultado) => {
                let (stream, _endereco) = resultado?;
                spawner.spawn(atender_conexao(
                    stream,
                    Arc::clone(&servico),
                    Arc::clone(&reator),
                    timeout,
                    shutdown.clone(),
                ));
            }
            Ou::Segundo(()) => return Ok(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Estado {
    AguardandoHandshake,
    Pronta { versao: u8 },
    Fechada,
}

#[derive(Debug, PartialEq, Eq)]
enum Acao {
    Responder(Quadro),
    Processar(Quadro),
    Fechar(Option<Quadro>),
}

/// Máquina de estados de uma conexão: handshake, versão e autorização de
/// opcodes. Não faz I/O.
struct Sessao {
    estado: Estado,
    suportada: (u8, u8),
}

impl Sessao {
    fn nova() -> Self {
        Self {
            estado: Estado::AguardandoHandshake,
            suportada: (versao::MINIMA, versao::MAXIMA),
        }
    }

    fn erro(&mut self, id: u32, versao: u8, codigo: u16, mensagem: &str, fecha: bool) -> Acao {
        let quadro = Quadro::novo(versao, opcode::ERRO, id, codificar_erro(codigo, mensagem));
        if fecha {
            self.estado = Estado::Fechada;
            Acao::Fechar(Some(quadro))
        } else {
            Acao::Responder(quadro)
        }
    }

    fn receber(&mut self, quadro: Quadro) -> Acao {
        match self.estado {
            Estado::Fechada => Acao::Fechar(None),

            Estado::AguardandoHandshake => {
                if quadro.opcode != opcode::HELLO || quadro.versao != versao::HANDSHAKE {
                    return self.erro(
                        quadro.id,
                        0,
                        codigo_erro::HANDSHAKE_OBRIGATORIO,
                        "envie HELLO antes de qualquer requisicao",
                        true,
                    );
                }
                let faixa = match decodificar_hello(&quadro.payload) {
                    Ok(faixa) => faixa,
                    Err(motivo) => {
                        return self.erro(
                            quadro.id,
                            0,
                            codigo_erro::PAYLOAD_INVALIDO,
                            &motivo.to_string(),
                            true,
                        );
                    }
                };
                let menor = faixa.0.max(self.suportada.0);
                let maior = faixa.1.min(self.suportada.1);
                if menor > maior {
                    return self.erro(
                        quadro.id,
                        0,
                        codigo_erro::VERSAO_NAO_SUPORTADA,
                        "servidor suporta as versoes 1 e 2",
                        true,
                    );
                }
                self.estado = Estado::Pronta { versao: maior };
                let payload = codificar_welcome(maior, MAX_QUADRO as u32);
                Acao::Responder(Quadro::novo(maior, opcode::WELCOME, quadro.id, payload))
            }

            Estado::Pronta { versao } => {
                if quadro.opcode == opcode::HELLO || quadro.versao != versao {
                    return self.erro(
                        quadro.id,
                        versao,
                        codigo_erro::PAYLOAD_INVALIDO,
                        "versao ou opcode fora do contrato da sessao",
                        true,
                    );
                }
                match quadro.opcode {
                    opcode::GET | opcode::PUT | opcode::DELETE | opcode::SCAN => {
                        Acao::Processar(quadro)
                    }
                    opcode::IMPORT
                    | opcode::HEALTH
                    | opcode::READY
                    | opcode::METRICS
                    | opcode::CAOS_INICIAR
                    | opcode::CAOS_PARAR
                        if versao >= versao::V2 =>
                    {
                        Acao::Processar(quadro)
                    }
                    _ => self.erro(
                        quadro.id,
                        versao,
                        codigo_erro::OPCODE_DESCONHECIDO,
                        "opcode nao faz parte desta versao",
                        false,
                    ),
                }
            }
        }
    }
}

fn codigo_do_erro(erro: &ErroArmazem) -> (u16, String) {
    match erro {
        ErroArmazem::NaoEncontrado(_) => (
            codigo_erro::NAO_ENCONTRADO,
            "chave nao encontrada".to_owned(),
        ),
        ErroArmazem::Chave(_) | ErroArmazem::Valor(_) => {
            (codigo_erro::PAYLOAD_INVALIDO, erro.to_string())
        }
        ErroArmazem::Sobrecarga => (codigo_erro::SOBRECARGA, erro.to_string()),
        ErroArmazem::Indisponivel(_) => (codigo_erro::INDISPONIVEL, erro.to_string()),
        ErroArmazem::SomenteLeitura => (codigo_erro::SOMENTE_LEITURA, erro.to_string()),
        ErroArmazem::Drenando | ErroArmazem::Encerrado => (codigo_erro::DRENANDO, erro.to_string()),
        _ => (codigo_erro::INTERNO, "falha interna".to_owned()),
    }
}

fn chave_do_payload(bytes: Vec<u8>) -> Result<Chave, (u16, String)> {
    let texto = String::from_utf8(bytes).map_err(|_| {
        (
            codigo_erro::PAYLOAD_INVALIDO,
            "chave deve ser UTF-8".to_owned(),
        )
    })?;
    Chave::nova(texto).map_err(|erro| (codigo_erro::PAYLOAD_INVALIDO, erro.to_string()))
}

fn quadro_texto(versao: u8, id: u32, texto: String) -> Quadro {
    Quadro::novo(versao, opcode::OK, id, texto.into_bytes())
}

fn processar_servico(servico: &Servico, quadro: &Quadro, versao: u8) -> Quadro {
    let id = quadro.id;
    let erro = |codigo: u16, mensagem: String| {
        Quadro::novo(versao, opcode::ERRO, id, codificar_erro(codigo, &mensagem))
    };
    let em_erro = |erro_armazem: ErroArmazem| {
        let (codigo, mensagem) = codigo_do_erro(&erro_armazem);
        erro(codigo, mensagem)
    };
    let (traceparent, payload) = if quadro.flags & FLAG_TRACE != 0 {
        match separar_trace(&quadro.payload) {
            Ok((trace, dados)) => (trace, dados),
            Err(e) => return erro(codigo_erro::PAYLOAD_INVALIDO, e.to_string()),
        }
    } else {
        (None, quadro.payload.as_slice())
    };
    let contexto: TraceContext = match servico.contexto(traceparent) {
        Ok(contexto) => contexto,
        Err(e) => {
            return erro(
                codigo_erro::PAYLOAD_INVALIDO,
                format!("traceparent invalido: {e:?}"),
            );
        }
    };
    let chave_do_payload = |bytes: Vec<u8>| -> Result<Chave, (u16, String)> {
        let texto = String::from_utf8(bytes).map_err(|_| {
            (
                codigo_erro::PAYLOAD_INVALIDO,
                "chave deve ser UTF-8".to_owned(),
            )
        })?;
        Chave::nova(texto).map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))
    };

    match quadro.opcode {
        opcode::HEALTH => quadro_texto(versao, id, servico.formatar_saude()),
        opcode::READY => quadro_texto(
            versao,
            id,
            format!(
                "readiness={} liveness={}",
                servico.readiness(),
                servico.liveness()
            ),
        ),
        opcode::METRICS => quadro_texto(versao, id, servico.metricas_prometheus()),
        opcode::CAOS_INICIAR => {
            servico.iniciar_caos(armazem_service::cenario_caos_padrao(), 42);
            servico.registrar_auditoria("admin", "caos_iniciar", "caos_protocolo", "ok");
            quadro_texto(versao, id, "ok: caos iniciado".to_owned())
        }
        opcode::CAOS_PARAR => match servico.finalizar_caos() {
            Ok(resultado) => {
                servico.registrar_auditoria("admin", "caos_parar", resultado.nome, "ok");
                quadro_texto(
                    versao,
                    id,
                    format!(
                        "ok: caos nome={} requisicoes={} erros={} p95_ms={} disponibilidade={:.3} burn_rate={:.2} acao={}",
                        resultado.nome,
                        resultado.requisicoes,
                        resultado.erros,
                        resultado.p95_ms,
                        resultado.disponibilidade,
                        resultado.burn_rate,
                        resultado.acao
                    ),
                )
            }
            Err(e) => erro(codigo_erro::INTERNO, e.to_string()),
        },
        opcode::IMPORT => {
            let (chave, valor) = match decodificar_put(payload)
                .map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))
                .and_then(|(chave, valor)| {
                    let chave = chave_do_payload(chave)?;
                    let valor = Valor::novo(valor)
                        .map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))?;
                    Ok((chave, valor))
                }) {
                Ok(par) => par,
                Err((codigo, mensagem)) => return erro(codigo, mensagem),
            };
            match servico.importar(chave, valor) {
                Ok(()) => Quadro::novo(versao, opcode::OK, id, Vec::new()),
                Err(e) => em_erro(e),
            }
        }
        opcode::GET => {
            let chave = match decodificar_chave(payload)
                .map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))
                .and_then(chave_do_payload)
            {
                Ok(chave) => chave,
                Err((codigo, mensagem)) => return erro(codigo, mensagem),
            };
            match servico.obter_ctx(&contexto, &chave) {
                Ok(valor) => match codificar_valor(valor.as_slice()) {
                    Ok(payload) => Quadro::novo(versao, opcode::VALOR, id, payload),
                    Err(e) => erro(codigo_erro::QUADRO_GRANDE, e.to_string()),
                },
                Err(e) => em_erro(e),
            }
        }
        opcode::PUT => {
            let (chave, valor) = match decodificar_put(payload)
                .map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))
                .and_then(|(chave, valor)| {
                    let chave = chave_do_payload(chave)?;
                    let valor = Valor::novo(valor)
                        .map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))?;
                    Ok((chave, valor))
                }) {
                Ok(par) => par,
                Err((codigo, mensagem)) => return erro(codigo, mensagem),
            };
            match servico.inserir_ctx(&contexto, chave, valor) {
                Ok(()) => Quadro::novo(versao, opcode::OK, id, Vec::new()),
                Err(e) => em_erro(e),
            }
        }
        opcode::DELETE => {
            let chave = match decodificar_chave(payload)
                .map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))
                .and_then(chave_do_payload)
            {
                Ok(chave) => chave,
                Err((codigo, mensagem)) => return erro(codigo, mensagem),
            };
            match servico.remover_ctx(&contexto, &chave) {
                Ok(_) => Quadro::novo(versao, opcode::OK, id, Vec::new()),
                Err(e) => em_erro(e),
            }
        }
        opcode::SCAN => {
            let (cursor, limite) = match decodificar_scan(payload) {
                Ok(par) => par,
                Err(e) => return erro(codigo_erro::PAYLOAD_INVALIDO, e.to_string()),
            };
            if !(1..=SCAN_LIMITE_MAX).contains(&limite) {
                return erro(
                    codigo_erro::LIMITE_INVALIDO,
                    "limite fora de 1..=64".to_owned(),
                );
            }
            let chaves = match servico.listar_ctx(&contexto, "") {
                Ok(chaves) => chaves,
                Err(e) => return em_erro(e),
            };
            let inicio = cursor as usize;
            let selecionadas: Vec<Chave> = chaves
                .into_iter()
                .skip(inicio)
                .take(limite as usize)
                .collect();
            let consumidas = selecionadas.len();
            let total = servico
                .listar_ctx(&contexto, "")
                .map(|todas| todas.len())
                .unwrap_or(0);
            let proximo = if inicio.saturating_add(consumidas) < total {
                (inicio + consumidas) as u32
            } else {
                0
            };
            let mut itens = Vec::with_capacity(consumidas);
            for chave in selecionadas {
                if let Ok(valor) = servico.obter_ctx(&contexto, &chave) {
                    itens.push((chave.as_str().as_bytes().to_vec(), valor.into_bytes()));
                }
            }
            match codificar_pagina(proximo, &itens) {
                Ok(payload) => Quadro::novo(versao, opcode::PAGINA, id, payload),
                Err(e) => erro(codigo_erro::QUADRO_GRANDE, e.to_string()),
            }
        }
        _ => erro(
            codigo_erro::OPCODE_DESCONHECIDO,
            "opcode nao faz parte desta versao".to_owned(),
        ),
    }
}

fn processar(armazem: &dyn Armazem, quadro: &Quadro, versao: u8) -> Quadro {
    let id = quadro.id;
    let erro = |codigo: u16, mensagem: String| {
        Quadro::novo(versao, opcode::ERRO, id, codificar_erro(codigo, &mensagem))
    };
    let em_erro = |erro_armazem: ErroArmazem| {
        let (codigo, mensagem) = codigo_do_erro(&erro_armazem);
        erro(codigo, mensagem)
    };

    match quadro.opcode {
        opcode::GET => {
            let chave = match decodificar_chave(&quadro.payload)
                .map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))
                .and_then(chave_do_payload)
            {
                Ok(chave) => chave,
                Err((codigo, mensagem)) => return erro(codigo, mensagem),
            };
            match armazem.obter(&chave) {
                Ok(valor) => match codificar_valor(valor.as_slice()) {
                    Ok(payload) => Quadro::novo(versao, opcode::VALOR, id, payload),
                    Err(e) => erro(codigo_erro::QUADRO_GRANDE, e.to_string()),
                },
                Err(e) => em_erro(e),
            }
        }
        opcode::PUT => {
            let (chave, valor) = match decodificar_put(&quadro.payload)
                .map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))
                .and_then(|(chave, valor)| {
                    let chave = chave_do_payload(chave)?;
                    let valor = Valor::novo(valor)
                        .map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))?;
                    Ok((chave, valor))
                }) {
                Ok(par) => par,
                Err((codigo, mensagem)) => return erro(codigo, mensagem),
            };
            match armazem.inserir(chave, valor) {
                Ok(()) => Quadro::novo(versao, opcode::OK, id, Vec::new()),
                Err(e) => em_erro(e),
            }
        }
        opcode::DELETE => {
            let chave = match decodificar_chave(&quadro.payload)
                .map_err(|e| (codigo_erro::PAYLOAD_INVALIDO, e.to_string()))
                .and_then(chave_do_payload)
            {
                Ok(chave) => chave,
                Err((codigo, mensagem)) => return erro(codigo, mensagem),
            };
            match armazem.remover(&chave) {
                Ok(_) => Quadro::novo(versao, opcode::OK, id, Vec::new()),
                Err(e) => em_erro(e),
            }
        }
        opcode::SCAN => {
            let (cursor, limite) = match decodificar_scan(&quadro.payload) {
                Ok(par) => par,
                Err(e) => return erro(codigo_erro::PAYLOAD_INVALIDO, e.to_string()),
            };
            if !(1..=SCAN_LIMITE_MAX).contains(&limite) {
                return erro(
                    codigo_erro::LIMITE_INVALIDO,
                    "limite fora de 1..=64".to_owned(),
                );
            }
            let chaves = match armazem.listar("") {
                Ok(chaves) => chaves,
                Err(e) => return em_erro(e),
            };
            let inicio = cursor as usize;
            let selecionadas: Vec<Chave> = chaves
                .into_iter()
                .skip(inicio)
                .take(limite as usize)
                .collect();
            let consumidas = selecionadas.len();
            let total = armazem.listar("").map(|todas| todas.len()).unwrap_or(0);
            let proximo = if inicio.saturating_add(consumidas) < total {
                (inicio + consumidas) as u32
            } else {
                0
            };
            let mut itens = Vec::with_capacity(consumidas);
            for chave in selecionadas {
                if let Ok(valor) = armazem.obter(&chave) {
                    itens.push((chave.as_str().as_bytes().to_vec(), valor.into_bytes()));
                }
            }
            match codificar_pagina(proximo, &itens) {
                Ok(payload) => Quadro::novo(versao, opcode::PAGINA, id, payload),
                Err(e) => erro(codigo_erro::QUADRO_GRANDE, e.to_string()),
            }
        }
        _ => erro(
            codigo_erro::OPCODE_DESCONHECIDO,
            "opcode nao faz parte da versao 1".to_owned(),
        ),
    }
}

/// Fila de bytes de resposta por conexão. Quando enche, o loop para de ler
/// requisições novas até drenar.
#[derive(Default)]
struct FilaEscrita {
    fila: VecDeque<Vec<u8>>,
    bytes: usize,
    max_bytes: usize,
}

impl FilaEscrita {
    fn nova(max_bytes: usize) -> Self {
        Self {
            fila: VecDeque::new(),
            bytes: 0,
            max_bytes,
        }
    }

    fn enfileirar(&mut self, quadro: &Quadro) -> Result<(), ErroCodec> {
        let bytes = quadro.codificar()?;
        if self.bytes + bytes.len() > self.max_bytes {
            return Err(ErroCodec::QuadroGrandeDemais(self.bytes + bytes.len()));
        }
        self.bytes += bytes.len();
        self.fila.push_back(bytes);
        Ok(())
    }

    fn pop(&mut self) -> Option<Vec<u8>> {
        let bytes = self.fila.pop_front()?;
        self.bytes -= bytes.len();
        Some(bytes)
    }

    fn esta_vazia(&self) -> bool {
        self.fila.is_empty()
    }
}

async fn drenar(
    fila: &mut FilaEscrita,
    stream: &mut TcpStream,
    reator: &Arc<Reactor>,
    timeout: Duration,
) -> bool {
    while let Some(bytes) = fila.pop() {
        match reator.timeout(timeout, stream.escrever_tudo(&bytes)).await {
            Ok(Ok(())) => {}
            _ => return false,
        }
    }
    true
}

async fn enviar_e_drenar(
    fila: &mut FilaEscrita,
    quadro: &Quadro,
    stream: &mut TcpStream,
    reator: &Arc<Reactor>,
    timeout: Duration,
) -> bool {
    if fila.enfileirar(quadro).is_err() {
        if !drenar(fila, stream, reator, timeout).await {
            return false;
        }
        if fila.enfileirar(quadro).is_err() {
            return false;
        }
    }
    drenar(fila, stream, reator, timeout).await
}

fn quadro_de_erro(versao: u8, id: u32, codigo: u16, mensagem: &str) -> Quadro {
    Quadro::novo(versao, opcode::ERRO, id, codificar_erro(codigo, mensagem))
}

async fn atender_conexao(
    mut stream: TcpStream,
    servico: Arc<Servico>,
    reator: Arc<Reactor>,
    timeout: Duration,
    shutdown: Sinal,
) {
    let mut sessao = Sessao::nova();
    let mut dec = Decodificador::novo();
    let mut fila = FilaEscrita::nova(FILA_MAX_BYTES);
    let mut buffer = [0u8; 4096];

    'conexao: loop {
        let leitura = reator.timeout(timeout, stream.ler(&mut buffer));
        let lidos = match Reactor::selecionar(leitura, shutdown.esperar()).await {
            Ou::Segundo(()) => break,
            Ou::Primeiro(Err(_tempo_esgotado)) => break,
            Ou::Primeiro(Ok(Err(_erro_io))) => break,
            Ou::Primeiro(Ok(Ok(0))) => {
                if dec.pendentes() > 0 {
                    let versao = match sessao.estado {
                        Estado::Pronta { versao } => versao,
                        _ => 0,
                    };
                    let q =
                        quadro_de_erro(versao, 0, codigo_erro::PAYLOAD_INVALIDO, "quadro truncado");
                    let _ = enviar_e_drenar(&mut fila, &q, &mut stream, &reator, timeout).await;
                }
                break;
            }
            Ou::Primeiro(Ok(Ok(lidos))) => lidos,
        };

        let quadros = match dec.alimentar(&buffer[..lidos]) {
            Ok(quadros) => quadros,
            Err(erro) => {
                let versao = match sessao.estado {
                    Estado::Pronta { versao } => versao,
                    _ => 0,
                };
                let codigo = if matches!(erro, ErroCodec::QuadroGrandeDemais(_)) {
                    codigo_erro::QUADRO_GRANDE
                } else {
                    codigo_erro::PAYLOAD_INVALIDO
                };
                let q = quadro_de_erro(versao, 0, codigo, &erro.to_string());
                let _ = enviar_e_drenar(&mut fila, &q, &mut stream, &reator, timeout).await;
                break;
            }
        };

        for quadro in quadros {
            let acao = sessao.receber(quadro);
            let resposta = match acao {
                Acao::Fechar(None) => break 'conexao,
                Acao::Fechar(Some(q)) => {
                    let _ = enviar_e_drenar(&mut fila, &q, &mut stream, &reator, timeout).await;
                    break 'conexao;
                }
                Acao::Responder(q) => q,
                Acao::Processar(q) => {
                    let versao = match sessao.estado {
                        Estado::Pronta { versao } => versao,
                        _ => 0,
                    };
                    processar_servico(servico.as_ref(), &q, versao)
                }
            };
            if !enviar_e_drenar(&mut fila, &resposta, &mut stream, &reator, timeout).await {
                break 'conexao;
            }
        }
        if !fila.esta_vazia() && !drenar(&mut fila, &mut stream, &reator, timeout).await {
            break;
        }
    }
    let _ = stream.escrever_tudo(&[]).await;
}

#[cfg(test)]
mod testes {
    use super::*;
    use armazem_store::ArmazemSharded;

    fn args(lista: &[&str]) -> Vec<String> {
        lista.iter().map(|item| (*item).to_owned()).collect()
    }

    fn hello(min: u8, max: u8) -> Quadro {
        Quadro::novo(0, opcode::HELLO, 1, codificar_hello(min, max))
    }

    fn get(versao: u8) -> Quadro {
        Quadro::novo(versao, opcode::GET, 2, codificar_chave(b"k").unwrap())
    }

    fn codigo(acao: &Acao) -> Option<u16> {
        match acao {
            Acao::Responder(q) | Acao::Fechar(Some(q)) if q.opcode == opcode::ERRO => {
                Some(decodificar_erro(&q.payload).unwrap().0)
            }
            _ => None,
        }
    }

    #[test]
    fn config_padrao_e_validacao() {
        assert_eq!(Config::parse(&[]).expect("padrão"), Config::default());
        let config = Config::parse(&args(&[
            "--endereco",
            "127.0.0.1:0",
            "--shards",
            "4",
            "--timeout-ms",
            "50",
        ]))
        .expect("válida");
        assert_eq!(config.endereco, "127.0.0.1:0");
        assert_eq!(config.shards, 4);
        assert_eq!(config.timeout, Duration::from_millis(50));
        let com_mmap = Config::parse(&args(&["--mmap"])).expect("mmap");
        assert!(com_mmap.usar_mmap);

        assert!(Config::parse(&args(&["--shards", "0"])).is_err());
        assert!(Config::parse(&args(&["--timeout-ms", "0"])).is_err());
        assert!(Config::parse(&args(&["--desconhecido"])).is_err());
    }

    #[test]
    fn sessao_exige_handshake_e_negocia_versao() {
        let mut sessao = Sessao::nova();
        let acao = sessao.receber(get(1));
        assert_eq!(codigo(&acao), Some(codigo_erro::HANDSHAKE_OBRIGATORIO));
        assert!(matches!(acao, Acao::Fechar(Some(_))));

        let mut sessao = Sessao::nova();
        let acao = sessao.receber(hello(1, 1));
        assert!(matches!(acao, Acao::Responder(ref q) if q.opcode == opcode::WELCOME));
        assert_eq!(
            codigo(&sessao.receber(hello(1, 1))),
            Some(codigo_erro::PAYLOAD_INVALIDO)
        );
    }

    #[test]
    fn sessao_recusa_faixa_sem_intersecao() {
        let mut sessao = Sessao::nova();
        let acao = sessao.receber(hello(3, 4));
        assert_eq!(codigo(&acao), Some(codigo_erro::VERSAO_NAO_SUPORTADA));
        assert!(matches!(acao, Acao::Fechar(Some(_))));
    }

    #[test]
    fn sessao_mantem_aberta_para_opcode_desconhecido() {
        let mut sessao = Sessao::nova();
        let _ = sessao.receber(hello(1, 1));
        let acao = sessao.receber(Quadro::novo(1, 0x7F, 9, vec![]));
        assert_eq!(codigo(&acao), Some(codigo_erro::OPCODE_DESCONHECIDO));
        assert!(matches!(acao, Acao::Responder(_)));
        assert!(matches!(sessao.receber(get(1)), Acao::Processar(_)));
    }

    #[test]
    fn handler_respeita_contrato_do_armazem() {
        let store = ArmazemSharded::novo(2).expect("store");
        let put = Quadro::novo(1, opcode::PUT, 1, codificar_put(b"sku-1", b"abc").unwrap());
        assert_eq!(processar(&store, &put, 1).opcode, opcode::OK);

        let get = Quadro::novo(1, opcode::GET, 2, codificar_chave(b"sku-1").unwrap());
        let resposta = processar(&store, &get, 1);
        assert_eq!(resposta.id, 2);
        assert_eq!(decodificar_valor(&resposta.payload).unwrap(), b"abc");

        let ausente = Quadro::novo(1, opcode::GET, 3, codificar_chave(b"nada").unwrap());
        assert_eq!(
            decodificar_erro(&processar(&store, &ausente, 1).payload)
                .unwrap()
                .0,
            codigo_erro::NAO_ENCONTRADO
        );

        let scan = Quadro::novo(1, opcode::SCAN, 4, codificar_scan(0, 1));
        let (proximo, itens) = decodificar_pagina(&processar(&store, &scan, 1).payload).unwrap();
        assert_eq!(proximo, 0);
        assert_eq!(itens, vec![(b"sku-1".to_vec(), b"abc".to_vec())]);
    }

    #[test]
    fn handler_rejeita_chave_nao_utf8_e_limite_invalido() {
        let store = ArmazemSharded::novo(1).expect("store");
        let ruim = Quadro::novo(1, opcode::GET, 1, codificar_chave(&[0xFF]).unwrap());
        assert_eq!(
            decodificar_erro(&processar(&store, &ruim, 1).payload)
                .unwrap()
                .0,
            codigo_erro::PAYLOAD_INVALIDO
        );
        let scan = Quadro::novo(1, opcode::SCAN, 2, codificar_scan(0, 0));
        assert_eq!(
            decodificar_erro(&processar(&store, &scan, 1).payload)
                .unwrap()
                .0,
            codigo_erro::LIMITE_INVALIDO
        );
    }

    #[test]
    fn fila_limitada_recusa_acima_do_teto() {
        let mut fila = FilaEscrita::nova(32);
        let ok = Quadro::novo(1, opcode::OK, 1, Vec::new());
        assert!(fila.enfileirar(&ok).is_ok());
        assert!(fila.enfileirar(&ok).is_ok());
        assert!(fila.enfileirar(&ok).is_err());
        assert!(fila.pop().is_some());
        assert!(fila.enfileirar(&ok).is_ok());
    }
}
