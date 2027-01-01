//! Integração do consenso Raft ao serviço: transporte TCP entre processos,
//! diário em WAL, snapshot, lease e fencing de `armazem-dist`.

use std::collections::VecDeque;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use armazem_cluster::distribuido::{
    EfeitoAplicacao, MensagemRaft, NoDistribuido, Resultado, codificar_comando, codificar_mensagem,
    codificar_snapshot, decodificar_comando, decodificar_mensagem, decodificar_snapshot,
};
use armazem_cluster::log::{Comando, Entrada, Log};
use armazem_cluster::raft::{Estado, NoRaft};
use armazem_cluster::snapshot::Snapshot;
use armazem_core::{Armazem, Chave, ErroArmazem, Resultado as ResultadoArmazem, Valor};
use armazem_dist::lease::{EmissorLease, ErroLease};
use armazem_wal::{Lsn, Registro, codificar as codificar_wal, ler_tudo};

/// Configuração de um nó do cluster.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigCluster {
    pub id: usize,
    pub total: usize,
    /// Endereço TCP de escuta de RPCs do consenso.
    pub endereco_peer: String,
    /// Endereço de cada membro, indexado pelo id do nó.
    pub membros: Vec<String>,
    pub data_dir: String,
    pub limiar_snapshot: usize,
}

impl ConfigCluster {
    pub fn validar(&self) -> Result<(), String> {
        if self.total == 0 {
            return Err("total de nos deve ser maior que zero".to_owned());
        }
        if self.id >= self.total {
            return Err(format!("id {} fora de 0..{}", self.id, self.total));
        }
        if self.membros.len() != self.total {
            return Err(format!(
                "membros deve ter {} enderecos (recebido {})",
                self.total,
                self.membros.len()
            ));
        }
        if self.endereco_peer.trim().is_empty() {
            return Err("endereco_peer nao pode ser vazio".to_owned());
        }
        if self.data_dir.trim().is_empty() {
            return Err("data_dir do cluster nao pode ser vazio".to_owned());
        }
        Ok(())
    }
}

/// Diário do Raft: entradas no WAL e metadados/snapshot em arquivos atômicos.
pub struct JournalRaft {
    dir: PathBuf,
}

impl JournalRaft {
    #[must_use]
    pub fn novo(dir: impl AsRef<Path>) -> Self {
        Self {
            dir: dir.as_ref().to_path_buf(),
        }
    }

    fn caminho_wal(&self) -> PathBuf {
        self.dir.join("raft.wal")
    }

    fn caminho_meta(&self) -> PathBuf {
        self.dir.join("raft.meta")
    }

    fn caminho_snapshot(&self) -> PathBuf {
        self.dir.join("raft.snapshot")
    }

    /// Carrega log, metadados e snapshot do disco.
    ///
    /// # Errors
    ///
    /// Devolve erro para leitura ou formato inválido.
    pub fn carregar(&self) -> Result<(NoDistribuido, Option<Snapshot>), String> {
        let mut no = NoDistribuido::novo(0, 3);
        let _ = fs::create_dir_all(&self.dir);
        let snapshot = if self.caminho_snapshot().exists() {
            let bytes = fs::read(self.caminho_snapshot()).map_err(|e| e.to_string())?;
            let snap = decodificar_snapshot(&bytes)?;
            no.no.estado_maquina = snap.estado.clone();
            no.snapshot = Some(snap.clone());
            Some(snap)
        } else {
            None
        };
        let mut entradas = Vec::new();
        if self.caminho_wal().exists() {
            let bytes = fs::read(self.caminho_wal()).map_err(|e| e.to_string())?;
            if !bytes.is_empty() {
                let registros = ler_tudo(&bytes).map_err(|e| e.to_string())?;
                for registro in registros {
                    if let Registro::Put { lsn, chave, valor } = registro {
                        if chave.len() != 16 {
                            return Err("chave de diario invalida".to_owned());
                        }
                        let indice = u64::from_be_bytes(chave[0..8].try_into().unwrap());
                        let termo = u64::from_be_bytes(chave[8..16].try_into().unwrap());
                        let comando = decodificar_comando(&valor)?;
                        if indice == lsn.get() {
                            entradas.push(Entrada {
                                indice,
                                termo,
                                comando,
                            });
                        }
                    }
                }
            }
        }
        let mut log = Log::default();
        if let Some(snap) = &snapshot {
            log.primeiro_indice = snap.ultimo_indice + 1;
            entradas.retain(|e| e.indice > snap.ultimo_indice);
        }
        entradas.sort_by_key(|e| e.indice);
        log.entradas = entradas;
        no.no.log = log;
        if self.caminho_meta().exists() {
            let texto = fs::read_to_string(self.caminho_meta()).map_err(|e| e.to_string())?;
            let partes: Vec<&str> = texto.trim().split(';').collect();
            if partes.len() >= 4 {
                no.no.termo = partes[0].parse().map_err(|_| "termo invalido")?;
                no.no.votou_para = if partes[1] == "-" {
                    None
                } else {
                    Some(partes[1].parse().map_err(|_| "voto invalido")?)
                };
                no.no.log.commit_index = partes[2].parse().map_err(|_| "commit invalido")?;
                let aplicado = if let Some(snap) = &snapshot {
                    snap.ultimo_indice
                } else {
                    0
                };
                no.no.log.applied_index = no
                    .no
                    .log
                    .commit_index
                    .min(no.no.log.ultimo_indice())
                    .max(aplicado);
                let commit = no.no.log.commit_index;
                no.no.log.aplicar_ate(commit, &mut no.no.estado_maquina);
            }
        }
        Ok((no, snapshot))
    }

    /// Salva log, snapshot e metadados de forma atômica.
    ///
    /// # Errors
    ///
    /// Devolve erro de I/O.
    pub fn salvar(&self, no: &NoDistribuido) -> Result<(), String> {
        fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        for entrada in &no.no.log.entradas {
            let mut chave = Vec::with_capacity(16);
            chave.extend_from_slice(&entrada.indice.to_be_bytes());
            chave.extend_from_slice(&entrada.termo.to_be_bytes());
            let registro = Registro::Put {
                lsn: Lsn::novo(entrada.indice),
                chave,
                valor: codificar_comando(&entrada.comando),
            };
            bytes.extend_from_slice(&codificar_wal(&registro));
        }
        let tmp_wal = self.dir.join("raft.wal.tmp");
        {
            let mut arquivo = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&tmp_wal)
                .map_err(|e| e.to_string())?;
            arquivo.write_all(&bytes).map_err(|e| e.to_string())?;
            arquivo.sync_all().map_err(|e| e.to_string())?;
        }
        fs::rename(&tmp_wal, self.caminho_wal()).map_err(|e| e.to_string())?;
        if let Some(snap) = &no.snapshot {
            let tmp_snap = self.dir.join("raft.snapshot.tmp");
            {
                let mut arquivo = OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(true)
                    .open(&tmp_snap)
                    .map_err(|e| e.to_string())?;
                arquivo
                    .write_all(&codificar_snapshot(snap))
                    .map_err(|e| e.to_string())?;
                arquivo.sync_all().map_err(|e| e.to_string())?;
            }
            fs::rename(&tmp_snap, self.caminho_snapshot()).map_err(|e| e.to_string())?;
        }
        let meta = format!(
            "{};{};{}\n",
            no.no.termo,
            no.no
                .votou_para
                .map(|id| id.to_string())
                .unwrap_or_else(|| "-".to_owned()),
            no.no.log.commit_index
        );
        let tmp_meta = self.dir.join("raft.meta.tmp");
        {
            let mut arquivo = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&tmp_meta)
                .map_err(|e| e.to_string())?;
            arquivo
                .write_all(meta.as_bytes())
                .map_err(|e| e.to_string())?;
            arquivo.sync_all().map_err(|e| e.to_string())?;
        }
        fs::rename(&tmp_meta, self.caminho_meta()).map_err(|e| e.to_string())?;
        Ok(())
    }
}

struct EstadoCluster {
    no: NoDistribuido,
    lease: EmissorLease,
    ultimo_token: u64,
}

/// Runtime de um nó de cluster: RPC TCP, eleição, heartbeat e aplicação no
/// armazenamento local.
pub struct ClusterRuntime {
    id: usize,
    membros: Vec<String>,
    local: Arc<dyn Armazem>,
    journal: JournalRaft,
    estado: Mutex<EstadoCluster>,
    inicio: Instant,
    parar_tx: Mutex<Option<mpsc::Sender<()>>>,
    threads: Mutex<Vec<std::thread::JoinHandle<()>>>,
    parado: AtomicBool,
}

impl fmt::Debug for ClusterRuntime {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ClusterRuntime")
            .field("id", &self.id)
            .field("membros", &self.membros)
            .finish_non_exhaustive()
    }
}

impl ClusterRuntime {
    /// Abre o nó, carrega o diário e inicia os threads de RPC e heartbeat.
    ///
    /// # Errors
    ///
    /// Devolve erro de configuração, diário ou bind do endereço de peer.
    pub fn abrir(config: ConfigCluster, local: Arc<dyn Armazem>) -> Result<Arc<Self>, String> {
        config.validar()?;
        fs::create_dir_all(&config.data_dir).map_err(|e| e.to_string())?;
        let journal = JournalRaft::novo(&config.data_dir);
        let (mut no, _snapshot) = journal.carregar()?;
        no.id = config.id;
        no.total = config.total;
        no.limiar_snapshot = config.limiar_snapshot.max(1);
        no.proximo_indice = vec![1; config.total];
        no.match_index = vec![0; config.total];
        no.particionados = vec![false; config.total];
        no.no.estado = Estado::Seguidor;
        no.lider = None;
        no.ultimo_contato_ms = 0;
        // Timeout escalonado por id para reduzir disputa na primeira eleição.
        no.eleicao_timeout_ms = 300 + (config.id as u64) * 100;
        let runtime = Arc::new(Self {
            id: config.id,
            membros: config.membros.clone(),
            local,
            journal,
            estado: Mutex::new(EstadoCluster {
                no,
                lease: EmissorLease::novo(),
                ultimo_token: 0,
            }),
            inicio: Instant::now(),
            parar_tx: Mutex::new(None),
            threads: Mutex::new(Vec::new()),
            parado: AtomicBool::new(false),
        });
        let listener = TcpListener::bind(&config.endereco_peer).map_err(|e| e.to_string())?;
        let (shutdown_tx, shutdown_rx) = mpsc::channel::<()>();
        *runtime.parar_tx.lock().expect("canal") = Some(shutdown_tx);
        let runtime_rpc = Arc::clone(&runtime);
        let rpc = std::thread::spawn(move || runtime_rpc.loop_rpc(listener));
        let runtime_tick = Arc::clone(&runtime);
        let tick = std::thread::spawn(move || runtime_tick.loop_tick(shutdown_rx));
        runtime.threads.lock().expect("threads").extend([rpc, tick]);
        Ok(runtime)
    }

    #[must_use]
    pub fn id(&self) -> usize {
        self.id
    }

    #[must_use]
    pub fn lider(&self) -> Option<usize> {
        self.estado.lock().expect("cluster").no.lider_id()
    }

    #[must_use]
    pub fn termo(&self) -> u64 {
        self.estado.lock().expect("cluster").no.termo()
    }

    fn agora_ms(&self) -> u64 {
        self.inicio.elapsed().as_millis() as u64
    }

    /// Interrompe os threads do nó.
    pub fn parar(&self) {
        self.parado.store(true, Ordering::SeqCst);
        if let Some(tx) = self.parar_tx.lock().expect("canal").take() {
            let _ = tx.send(());
        }
        let handles: Vec<_> = self.threads.lock().expect("threads").drain(..).collect();
        for handle in handles {
            let _ = handle.join();
        }
    }

    fn aplicar_efeitos(&self, efeitos: Vec<EfeitoAplicacao>) {
        for efeito in efeitos {
            match efeito {
                EfeitoAplicacao::Aplicar(entrada) => {
                    let _ = match entrada.comando {
                        Comando::Inserir { chave, valor } => match Chave::nova(chave) {
                            Ok(chave) => match Valor::novo(valor.into_bytes()) {
                                Ok(valor) => self.local.inserir(chave, valor),
                                Err(e) => Err(ErroArmazem::FalhaInterna(e.to_string())),
                            },
                            Err(e) => Err(ErroArmazem::FalhaInterna(e.to_string())),
                        },
                        Comando::Remover { chave } => match Chave::nova(chave) {
                            Ok(chave) => match self.local.remover(&chave) {
                                Ok(_) | Err(ErroArmazem::NaoEncontrado(_)) => Ok(()),
                                Err(e) => Err(e),
                            },
                            Err(e) => Err(ErroArmazem::FalhaInterna(e.to_string())),
                        },
                    };
                }
                EfeitoAplicacao::InstalarSnapshot(snapshot) => {
                    if let Ok(chaves) = self.local.listar("") {
                        for chave in chaves {
                            let _ = self.local.remover(&chave);
                        }
                    }
                    for (chave, valor) in snapshot.estado {
                        if let (Ok(chave), Ok(valor)) =
                            (Chave::nova(chave), Valor::novo(valor.into_bytes()))
                        {
                            let _ = self.local.inserir(chave, valor);
                        }
                    }
                }
            }
        }
    }

    fn persistir(&self) {
        let estado = self.estado.lock().expect("cluster");
        if let Err(erro) = self.journal.salvar(&estado.no) {
            eprintln!("erro ao salvar diario do cluster: {erro}");
        }
    }

    fn enviar_peer(&self, destino: usize, mensagem: &MensagemRaft) -> Option<MensagemRaft> {
        if destino == self.id {
            return None;
        }
        let endereco = self.membros.get(destino)?;
        let mut stream =
            TcpStream::connect_timeout(&endereco.parse().ok()?, Duration::from_millis(200)).ok()?;
        let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
        let payload = codificar_mensagem(mensagem);
        let mut cabecalho = Vec::with_capacity(8);
        cabecalho.extend_from_slice(&(self.id as u32).to_be_bytes());
        cabecalho.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        stream.write_all(&cabecalho).ok()?;
        stream.write_all(&payload).ok()?;
        let mut tam = [0u8; 4];
        stream.read_exact(&mut tam).ok()?;
        let tamanho = u32::from_be_bytes(tam) as usize;
        if tamanho > 16 * 1024 * 1024 {
            return None;
        }
        let mut resposta = vec![0u8; tamanho];
        stream.read_exact(&mut resposta).ok()?;
        decodificar_mensagem(&resposta).ok()
    }

    fn despachar_resultado(&self, mut resultado: Resultado, permitir_rede: bool) {
        self.aplicar_efeitos(std::mem::take(&mut resultado.efeitos));
        if !permitir_rede {
            return;
        }
        let mut fila: VecDeque<(usize, MensagemRaft)> = resultado.enviar.into_iter().collect();
        let mut iteracoes = 0;
        while let Some((destino, mensagem)) = fila.pop_front() {
            iteracoes += 1;
            if iteracoes > 512 {
                break;
            }
            let Some(resposta) = self.enviar_peer(destino, &mensagem) else {
                continue;
            };
            let agora = self.agora_ms();
            let mut estado = self.estado.lock().expect("cluster");
            let processado = estado.no.receber(destino, resposta, agora);
            drop(estado);
            self.aplicar_efeitos(processado.efeitos.clone());
            self.persistir();
            for msg in processado.enviar {
                fila.push_back(msg);
            }
        }
    }

    /// Propõe um comando no líder atual, confirmando com quórum.
    ///
    /// # Errors
    ///
    /// Devolve `Indisponivel` se este nó não for líder, se o lease expirou ou
    /// se não houver quórum.
    pub fn propor(&self, comando: Comando) -> ResultadoArmazem<u64> {
        let agora = self.agora_ms();
        let resultado = {
            let mut guarda = self.estado.lock().expect("cluster");
            if guarda.no.no.estado != Estado::Lider {
                return Err(ErroArmazem::Indisponivel(format!(
                    "no {} nao e lider (lider={:?})",
                    self.id,
                    guarda.no.lider_id()
                )));
            }
            let token_valido = guarda
                .lease
                .atual()
                .filter(|lease| lease.valido(agora))
                .map(|lease| lease.token);
            let token = if let Some(token) = token_valido {
                token
            } else {
                match guarda
                    .lease
                    .conceder(&format!("no-{}", self.id), agora, 1_500)
                {
                    Ok(lease) => lease.token,
                    Err(ErroLease::LeaseAtiva { token, .. }) => token,
                    Err(_) => {
                        return Err(ErroArmazem::Indisponivel(
                            "nao foi possivel obter lease".to_owned(),
                        ));
                    }
                }
            };
            if token < guarda.ultimo_token {
                return Err(ErroArmazem::FalhaInterna(
                    "fencing token obsoleto".to_owned(),
                ));
            }
            guarda.ultimo_token = token;
            let (indice, resultado) = guarda
                .no
                .propor(comando, agora)
                .map_err(|_| ErroArmazem::Indisponivel("nao e lider".to_owned()))?;
            (indice, resultado)
        };
        let (indice, resultado) = resultado;
        self.persistir();
        self.despachar_resultado(resultado, true);
        self.persistir();
        let confirmado = {
            let guarda = self.estado.lock().expect("cluster");
            guarda.no.no.log.commit_index >= indice && guarda.no.no.log.applied_index >= indice
        };
        if confirmado {
            Ok(indice)
        } else {
            Err(ErroArmazem::Indisponivel(
                "sem quorum para confirmar escrita".to_owned(),
            ))
        }
    }

    fn loop_tick(&self, shutdown_rx: mpsc::Receiver<()>) {
        loop {
            if self.parado.load(Ordering::SeqCst) {
                break;
            }
            match shutdown_rx.recv_timeout(Duration::from_millis(50)) {
                Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {}
            }
            let agora = self.agora_ms();
            let resultado = {
                let mut guarda = self.estado.lock().expect("cluster");
                let era_lider = guarda.no.no.estado == Estado::Lider;
                let resultado = guarda.no.tick(agora);
                if era_lider && guarda.no.no.estado != Estado::Lider {
                    guarda.lease = EmissorLease::novo();
                }
                resultado
            };
            self.persistir();
            self.despachar_resultado(resultado, true);
            self.persistir();
        }
    }

    fn loop_rpc(&self, listener: TcpListener) {
        let _ = listener.set_nonblocking(true);
        while !self.parado.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let runtime = self;
                    runtime.tratar_rpc(stream);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    let (tx, rx) = mpsc::channel();
                    let _ = tx.send(());
                    let _ = rx.recv_timeout(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    }

    fn tratar_rpc(&self, mut stream: TcpStream) {
        let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
        let mut cabecalho = [0u8; 8];
        if stream.read_exact(&mut cabecalho).is_err() {
            return;
        }
        let origem = u32::from_be_bytes(cabecalho[0..4].try_into().unwrap()) as usize;
        let tamanho = u32::from_be_bytes(cabecalho[4..8].try_into().unwrap()) as usize;
        if tamanho > 16 * 1024 * 1024 {
            return;
        }
        let mut bytes = vec![0u8; tamanho];
        if stream.read_exact(&mut bytes).is_err() {
            return;
        }
        let Ok(mensagem) = decodificar_mensagem(&bytes) else {
            return;
        };
        let agora = self.agora_ms();
        let processado = {
            let mut guarda = self.estado.lock().expect("cluster");
            guarda.no.receber(origem, mensagem, agora)
        };
        self.aplicar_efeitos(processado.efeitos.clone());
        self.persistir();
        if let Some((_, resposta)) = processado
            .enviar
            .iter()
            .find(|(destino, _)| *destino == origem)
        {
            let payload = codificar_mensagem(resposta);
            let tam = (payload.len() as u32).to_be_bytes();
            let _ = stream.write_all(&tam);
            let _ = stream.write_all(&payload);
        }
    }

    /// Aguarda um líder ser eleito, sem usar sleep.
    #[must_use]
    pub fn aguardar_lider(&self, timeout: Duration) -> Option<usize> {
        let limite = Instant::now() + timeout;
        while Instant::now() < limite {
            if let Some(id) = self.lider() {
                return Some(id);
            }
            std::thread::yield_now();
        }
        None
    }
}

/// Armazém replicado: escritas passam pelo consenso e leituras usam o estado
/// local já aplicado.
pub struct ArmazemReplicado {
    runtime: Arc<ClusterRuntime>,
}

impl ArmazemReplicado {
    #[must_use]
    pub fn novo(runtime: Arc<ClusterRuntime>) -> Self {
        Self { runtime }
    }

    #[must_use]
    pub fn runtime(&self) -> Arc<ClusterRuntime> {
        Arc::clone(&self.runtime)
    }
}

impl Armazem for ArmazemReplicado {
    fn inserir(&self, chave: Chave, valor: Valor) -> ResultadoArmazem<()> {
        self.runtime
            .propor(Comando::Inserir {
                chave: chave.as_str().to_owned(),
                valor: String::from_utf8_lossy(valor.as_slice()).into_owned(),
            })
            .map(|_| ())
    }

    fn obter(&self, chave: &Chave) -> ResultadoArmazem<Valor> {
        // Leituras usam o armazenamento local, que recebe as entradas
        // confirmadas pelo consenso.
        let runtime = &self.runtime;
        // O armazenamento local foi encapsulado no runtime; a leitura é feita
        // pela mesma instância que aplicou os efeitos.
        runtime.ler_local(chave)
    }

    fn remover(&self, chave: &Chave) -> ResultadoArmazem<Valor> {
        self.runtime
            .propor(Comando::Remover {
                chave: chave.as_str().to_owned(),
            })
            .map(|_| Valor::novo(Vec::new()).expect("valor vazio"))
    }

    fn listar(&self, prefixo: &str) -> ResultadoArmazem<Vec<Chave>> {
        self.runtime.listar_local(prefixo)
    }
}

impl ClusterRuntime {
    fn ler_local(&self, chave: &Chave) -> ResultadoArmazem<Valor> {
        self.local.obter(chave)
    }

    fn listar_local(&self, prefixo: &str) -> ResultadoArmazem<Vec<Chave>> {
        self.local.listar(prefixo)
    }
}

/// Helpers de persistência de log para testes e integração.
pub fn entradas_do_log(no: &NoRaft) -> Vec<Entrada> {
    no.log.entradas.clone()
}
