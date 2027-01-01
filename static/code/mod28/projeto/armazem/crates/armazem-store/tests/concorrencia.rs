//! Teste de estresse do armazém sharded com invariantes verificadas ao final.

use std::sync::{Arc, Barrier};
use std::thread;

use armazem_core::{Armazem, Chave, Valor};
use armazem_store::ArmazemSharded;

const THREADS: usize = 8;
const POR_THREAD: usize = 200;

#[test]
fn insercoes_concorrentes_preservam_todas_as_chaves() {
    let armazem = Arc::new(ArmazemSharded::novo(4).expect("4 shards"));
    let metricas = armazem.metricas();
    let barreira = Arc::new(Barrier::new(THREADS));
    let mut handles = Vec::with_capacity(THREADS);

    for thread in 0..THREADS {
        let armazem = Arc::clone(&armazem);
        let barreira = Arc::clone(&barreira);
        handles.push(thread::spawn(move || {
            barreira.wait();
            for indice in 0..POR_THREAD {
                let chave = Chave::nova(format!("th-{thread}-k-{indice}")).expect("chave");
                let valor =
                    Valor::novo(format!("v-{thread}-{indice}").into_bytes()).expect("valor");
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
fn leitores_e_escritor_nao_corrompem_o_valor() {
    let armazem = Arc::new(ArmazemSharded::novo(2).expect("2 shards"));
    armazem
        .inserir(
            Chave::nova("sku-hot").expect("chave"),
            Valor::novo(b"inicial".to_vec()).expect("valor"),
        )
        .expect("insercao inicial");

    let barreira = Arc::new(Barrier::new(4));
    let mut handles = Vec::new();

    let escritor = Arc::clone(&armazem);
    let barreira_escritor = Arc::clone(&barreira);
    handles.push(thread::spawn(move || {
        barreira_escritor.wait();
        for _ in 0..200 {
            escritor
                .inserir(
                    Chave::nova("sku-hot").expect("chave"),
                    Valor::novo(b"atualizado".to_vec()).expect("valor"),
                )
                .expect("escrita");
        }
    }));

    for _ in 0..3 {
        let leitor = Arc::clone(&armazem);
        let barreira_leitor = Arc::clone(&barreira);
        handles.push(thread::spawn(move || {
            barreira_leitor.wait();
            for _ in 0..200 {
                let valor = leitor
                    .obter(&Chave::nova("sku-hot").expect("chave"))
                    .expect("leitura");
                assert!(
                    valor.as_slice() == b"inicial" || valor.as_slice() == b"atualizado",
                    "valor corrompido: {:?}",
                    valor.as_slice()
                );
            }
        }));
    }

    for handle in handles {
        handle.join().expect("thread sem panic");
    }
    let final_ = armazem
        .obter(&Chave::nova("sku-hot").expect("chave"))
        .expect("leitura final");
    assert_eq!(final_.as_slice(), b"atualizado");
}
