//! Teste de integração do cluster real: três nós em processos lógicos
//! separados, RPC TCP, eleição, replicação, leitura nos seguidores e parada.

use std::net::TcpListener;
use std::time::{Duration, Instant};

use armazem_core::{Chave, ErroArmazem, Valor};
use armazem_service::{ConfigCluster, ConfigServico, ModoArmazenamento, Servico};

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

fn abrir_no(id: usize, portas: &[u16], dirs: &[String]) -> Servico {
    let membros: Vec<String> = portas
        .iter()
        .map(|porta| format!("127.0.0.1:{porta}"))
        .collect();
    let config = ConfigServico {
        modo: ModoArmazenamento::Cluster(ConfigCluster {
            id,
            total: portas.len(),
            endereco_peer: membros[id].clone(),
            membros,
            data_dir: dirs[id].clone(),
            limiar_snapshot: 64,
        }),
        shards: 2,
        capacidade_importacao: 8,
        fsync: armazem_persist::Fsync::Nunca,
        perfil_wal: armazem_persist::PerfilWal::Rapido,
        usar_mmap: false,
        capacidade_requisicoes: 1024,
    };
    Servico::abrir(config).expect("serviço cluster")
}

#[test]
fn tres_nos_tcp_elegem_lider_e_replicam() {
    let portas = portas_livres(3);
    let base = std::env::temp_dir().join(format!("armazem-cluster-tcp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let dirs: Vec<String> = (0..3)
        .map(|id| base.join(format!("no-{id}")).to_string_lossy().to_string())
        .collect();
    let servicos: Vec<Servico> = (0..3).map(|id| abrir_no(id, &portas, &dirs)).collect();

    let inicio = Instant::now();
    let mut lider = None;
    while inicio.elapsed() < Duration::from_secs(5) && lider.is_none() {
        for servico in &servicos {
            if let Some(runtime) = servico.cluster()
                && runtime.lider() == Some(runtime.id())
            {
                lider = Some(runtime.id());
                break;
            }
        }
        std::thread::yield_now();
    }
    let lider = lider.expect("algum nó deve ser líder");
    let servico_lider = &servicos[lider];

    let chave = Chave::nova("sku-1").unwrap();
    let valor = Valor::novo(b"abc".to_vec()).unwrap();
    servico_lider
        .inserir(chave.clone(), valor)
        .expect("escrita no líder");

    let inicio_lei = Instant::now();
    while inicio_lei.elapsed() < Duration::from_secs(2) {
        let todos = servicos.iter().all(|servico| {
            servico
                .obter(&chave)
                .map(|v| v.as_slice() == b"abc")
                .unwrap_or(false)
        });
        if todos {
            break;
        }
        std::thread::yield_now();
    }
    for (id, servico) in servicos.iter().enumerate() {
        assert_eq!(
            servico.obter(&chave).expect("leitura").as_slice(),
            b"abc",
            "nó {id} sem o valor replicado"
        );
    }

    // Escrita em seguidor é recusada com Indisponivel.
    if let Some(seguidor) = servicos
        .iter()
        .enumerate()
        .find(|(id, _)| *id != lider)
        .map(|(_, s)| s)
    {
        assert!(matches!(
            seguidor.inserir(
                Chave::nova("sku-2").unwrap(),
                Valor::novo(b"x".to_vec()).unwrap()
            ),
            Err(ErroArmazem::Indisponivel(_))
        ));
    }

    servico_lider.remover(&chave).expect("remoção no líder");
    let inicio_rem = Instant::now();
    while inicio_rem.elapsed() < Duration::from_secs(2) {
        let sumiu = servicos
            .iter()
            .all(|servico| matches!(servico.obter(&chave), Err(ErroArmazem::NaoEncontrado(_))));
        if sumiu {
            break;
        }
        std::thread::yield_now();
    }
    for servico in &servicos {
        assert!(matches!(
            servico.obter(&chave),
            Err(ErroArmazem::NaoEncontrado(_))
        ));
    }

    // O health do protocolo mostra o líder e o termo.
    let health = servico_lider.formatar_saude();
    assert!(health.contains(&format!("cluster_id={lider}")), "{health}");

    for servico in &servicos {
        let _ = servico.encerrar();
    }
    let _ = std::fs::remove_dir_all(&base);
}
