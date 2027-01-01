//! Passo 3 do laboratório do Módulo 06: integração no `armazem-persist`.
//!
//! Testes de integração que usam o snapshot comprimido pela biblioteca C e a
//! verificação por `mmap` do crate `armazem-mmap`.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use armazem_core::{Armazem, Chave, Valor};
use armazem_persist::{ErroPersist, Fsync, Persistente};

static CONTADOR: AtomicU64 = AtomicU64::new(0);

fn dir_temporario(nome: &str) -> PathBuf {
    let id = CONTADOR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("armazem-m06-{}-{id}-{nome}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn chave(texto: &str) -> Chave {
    Chave::nova(texto).expect("chave")
}

fn valor(bytes: Vec<u8>) -> Valor {
    Valor::novo(bytes).expect("valor")
}

#[test]
fn snapshot_comprimido_usa_ffi_e_reabre_com_mmap() {
    let dir = dir_temporario("comprimido");
    let repetido = valor(vec![b'x'; 200]);
    {
        let p = Persistente::abrir(&dir, 2, Fsync::Sempre).expect("abrir");
        for i in 0..30 {
            p.inserir(chave(&format!("sku-{i}")), repetido.clone())
                .expect("put");
        }
        p.tirar_snapshot().expect("snapshot");
    }
    let snapshot = fs::read(dir.join("snapshot.bin")).expect("snapshot");
    assert_eq!(snapshot.get(..4), Some(b"ARMZ".as_slice()));
    let por_arquivo = Persistente::verificar(&dir).expect("verificar");
    let por_mapa = Persistente::verificar_com_mmap(&dir).expect("mmap");
    assert_eq!(por_arquivo, por_mapa);
    assert!(por_mapa.tem_snapshot);
    assert_eq!(por_mapa.ultimo_lsn.get(), 30);

    let p = Persistente::abrir(&dir, 2, Fsync::Sempre).expect("reabrir");
    assert_eq!(
        p.obter(&chave("sku-29")).expect("get").as_slice(),
        vec![b'x'; 200]
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mmap_detecta_corrupcao_no_wal() {
    let dir = dir_temporario("corrupcao");
    {
        let p = Persistente::abrir(&dir, 1, Fsync::Sempre).expect("abrir");
        p.inserir(chave("sku-1"), valor(b"abc".to_vec()))
            .expect("put");
        p.inserir(chave("sku-2"), valor(b"def".to_vec()))
            .expect("put");
    }
    let arquivo = fs::read_dir(&dir)
        .expect("dir")
        .filter_map(Result::ok)
        .map(|entrada| entrada.path())
        .find(|caminho| {
            caminho
                .file_name()
                .and_then(|nome| nome.to_str())
                .is_some_and(|nome| nome.starts_with("wal-") && nome.ends_with(".log"))
        })
        .expect("segmento");
    let mut bytes = fs::read(&arquivo).expect("ler");
    bytes[25] ^= 0x01;
    fs::write(&arquivo, bytes).expect("gravar");
    let erro = Persistente::verificar_com_mmap(&dir).expect_err("corrupção");
    assert!(matches!(erro, ErroPersist::Wal(_)), "{erro}");
    let _ = fs::remove_dir_all(&dir);
}
