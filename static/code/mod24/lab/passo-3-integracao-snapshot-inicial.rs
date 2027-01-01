// TODO: escreva os testes de integração no `armazem-persist`.
//
// Tarefas:
// 1. Troque o CRC do snapshot pelo `armazem_ffi::crc32c` e comprima o corpo v1
//    com `ffi::comprimir`; use magic ARMZ só quando o resultado for menor.
// 2. Na leitura, valide o CRC antes do magic; para ARMZ, leia
//    tamanho_original e tamanho_comprimido, confira o corpo e descomprima com
//    limite antes de decodificar o corpo v1.
// 3. Adicione `ErroPersist::Ffi` e mapeie falhas de compressão/descompressão.
// 4. Implemente `Persistente::verificar_com_mmap` espelhando `verificar`:
//    ArquivoMapeado para o snapshot e SegmentoMapeado para cada segmento,
//    aceitando truncamento só no último.
// 5. Ligue `--mmap` no armazem-cli (comando verificar) e no armazem-server.
// 6. Implemente os dois testes abaixo.

#![allow(dead_code, unused_imports, unused_variables)]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use armazem_core::{Armazem, Chave, Valor};
use armazem_persist::{ErroPersist, Fsync, Persistente};

static CONTADOR: AtomicU64 = AtomicU64::new(0);

fn dir_temporario(nome: &str) -> PathBuf {
    todo!("criar um diretório temporário único por teste")
}

fn chave(texto: &str) -> Chave {
    todo!("construir Chave válida")
}

fn valor(bytes: Vec<u8>) -> Valor {
    todo!("construir Valor válido")
}

#[test]
fn snapshot_comprimido_usa_ffi_e_reabre_com_mmap() {
    todo!("gravar snapshot, conferir ARMZ, comparar verificar com verificar_com_mmap e reabrir")
}

#[test]
fn mmap_detecta_corrupcao_no_wal() {
    todo!("corromper um byte do segmento e esperar ErroPersist::Wal em verificar_com_mmap")
}
