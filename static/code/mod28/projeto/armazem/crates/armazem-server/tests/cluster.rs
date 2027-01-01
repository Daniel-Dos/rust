//! Teste de integração do servidor em modo cluster: três processos lógicos,
//! protocolo binário v2, eleição, escrita no líder e leitura nos seguidores.

use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use armazem_client::{Cliente, ErroCliente};
use armazem_proto::codigo_erro;
use armazem_runtime::sinal::Sinal;
use armazem_server::{Config, executar_com_sinal};

fn portas_livres(quantidade: usize) -> Vec<u16> {
    let mut listeners = Vec::new();
    let mut portas = Vec::new();
    for _ in 0..quantidade {
        let listener = TcpListener::bind("127.0.0.1:0").expect("porta");
        portas.push(listener.local_addr().unwrap().port());
        listeners.push(listener);
    }
    drop(listeners);
    portas
}

struct No {
    endereco: String,
    sinal: Sinal,
    thread: thread::JoinHandle<()>,
}

fn iniciar_no(id: usize, portas_peer: &[u16], clientes_porta: u16) -> No {
    let base = std::env::temp_dir().join(format!(
        "armazem-server-cluster-{}-{id}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&base);
    let membros: Vec<String> = portas_peer
        .iter()
        .map(|porta| format!("127.0.0.1:{porta}"))
        .collect();
    let config = Config {
        endereco: format!("127.0.0.1:{clientes_porta}"),
        shards: 2,
        timeout: Duration::from_secs(5),
        data_dir: Some(base.to_string_lossy().to_string()),
        fsync: armazem_persist::Fsync::Nunca,
        usar_mmap: false,
        perfil_wal: armazem_persist::PerfilWal::Rapido,
        capacidade_requisicoes: 1024,
        cluster_id: Some(id),
        cluster_peer: Some(membros[id].clone()),
        cluster_membros: membros,
    };
    let (envia, recebe) = mpsc::channel();
    let sinal = Sinal::novo();
    let sinal_servidor = sinal.clone();
    let thread = thread::spawn(move || {
        executar_com_sinal(
            config,
            move |endereco| {
                let _ = envia.send(endereco.to_string());
            },
            sinal_servidor,
        )
        .expect("servidor cluster");
    });
    let endereco = recebe
        .recv_timeout(Duration::from_secs(2))
        .expect("servidor vinculou");
    No {
        endereco,
        sinal,
        thread,
    }
}

#[test]
fn servidores_em_cluster_elegem_lider_e_replicam_pelo_protocolo() {
    let portas = portas_livres(6);
    let peers = &portas[0..3];
    let clientes = &portas[3..6];
    let nos: Vec<No> = (0..3)
        .map(|id| iniciar_no(id, peers, clientes[id]))
        .collect();
    let mut clientes_bin: Vec<Cliente> = nos
        .iter()
        .map(|no| {
            let mut cliente = Cliente::conectar(no.endereco.as_str()).expect("cliente");
            assert_eq!(cliente.handshake(1, 2).expect("handshake"), 2);
            cliente
        })
        .collect();

    let inicio = Instant::now();
    let mut lider = None;
    while inicio.elapsed() < Duration::from_secs(5) && lider.is_none() {
        for (id, cliente) in clientes_bin.iter_mut().enumerate() {
            if cliente
                .health()
                .map(|texto| texto.contains(&format!("lider=Some({id})")))
                .unwrap_or(false)
            {
                lider = Some(id);
                break;
            }
        }
        std::thread::yield_now();
    }
    let lider = lider.expect("um servidor deve ser líder");

    clientes_bin[lider]
        .inserir(b"sku-1", b"abc")
        .expect("escrita no líder");
    for (id, cliente) in clientes_bin.iter_mut().enumerate() {
        if id == lider {
            continue;
        }
        assert!(matches!(
            cliente.inserir(b"sku-2", b"x"),
            Err(ErroCliente::Servidor { codigo, .. }) if codigo == codigo_erro::INDISPONIVEL
        ));
    }

    let inicio_lei = Instant::now();
    while inicio_lei.elapsed() < Duration::from_secs(2) {
        let todos = clientes_bin
            .iter_mut()
            .all(|cliente| cliente.obter(b"sku-1").ok().flatten().as_deref() == Some(b"abc"));
        if todos {
            break;
        }
        std::thread::yield_now();
    }
    for (id, cliente) in clientes_bin.iter_mut().enumerate() {
        assert_eq!(
            cliente.obter(b"sku-1").expect("leitura"),
            Some(b"abc".to_vec()),
            "nó {id} sem valor replicado"
        );
    }
    let metricas = clientes_bin[lider].metrics().expect("metrics");
    assert!(metricas.contains("http_requisicoes_total"), "{metricas}");

    for no in nos {
        no.sinal.disparar();
        no.thread.join().expect("servidor encerrou");
    }
    for id in 0..3 {
        let base = std::env::temp_dir().join(format!(
            "armazem-server-cluster-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(base);
    }
}
