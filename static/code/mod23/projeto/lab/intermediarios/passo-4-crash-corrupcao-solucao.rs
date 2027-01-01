//! Passo 4 do laboratório do Módulo 05: queda entre `write` e `fsync`,
//! corrupção no meio do WAL e verificação do diretório.
//!
//! O disco simulado separa o cache do processo do que já foi confirmado no
//! dispositivo. Só o `fsync` copia o cache para o disco; ao reiniciar, o
//! leitor enxerga apenas o que foi persistido. Rode a partir desta pasta com
//! `rustc --edition 2024 --test passo-4-crash-corrupcao-solucao.rs`.

#![allow(dead_code)]

#[path = "passo-3-snapshot-solucao.rs"]
mod base3;

use std::fs;
use std::io;
use std::path::Path;

use base3::base::wal::{self, ErroWal, Lsn, Registro};

pub struct DiscoSimulado {
    cache: Vec<u8>,
    persistido: Vec<u8>,
    escritas: usize,
    fsyncs: usize,
    falhar_apos_write: Option<usize>,
    falhar_apos_fsync: Option<usize>,
}

impl DiscoSimulado {
    pub fn novo() -> Self {
        Self {
            cache: Vec::new(),
            persistido: Vec::new(),
            escritas: 0,
            fsyncs: 0,
            falhar_apos_write: None,
            falhar_apos_fsync: None,
        }
    }

    pub fn falhar_apos_write(mut self, n: usize) -> Self {
        self.falhar_apos_write = Some(n);
        self
    }

    pub fn falhar_apos_fsync(mut self, n: usize) -> Self {
        self.falhar_apos_fsync = Some(n);
        self
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        self.cache.extend_from_slice(bytes);
        self.escritas += 1;
        if self.falhar_apos_write == Some(self.escritas) {
            return Err("queda depois do write, antes do fsync");
        }
        Ok(())
    }

    pub fn fsync(&mut self) -> Result<(), &'static str> {
        self.persistido = self.cache.clone();
        self.fsyncs += 1;
        if self.falhar_apos_fsync == Some(self.fsyncs) {
            return Err("queda depois do fsync");
        }
        Ok(())
    }

    /// O que um processo novo enxerga ao reabrir o log.
    pub fn registros_apos_reinicio(&self) -> Result<Vec<Registro>, ErroWal> {
        wal::ler_tudo(&self.persistido)
    }
}

pub fn gravar_confirmado(
    disco: &mut DiscoSimulado,
    lsn: u64,
    chave: &[u8],
    valor: &[u8],
) -> Result<(), &'static str> {
    let registro = Registro::Put {
        lsn: Lsn(lsn),
        chave: chave.to_vec(),
        valor: valor.to_vec(),
    };
    let bytes = wal::codificar(&registro);
    disco.write(&bytes)?;
    disco.fsync()
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErroVerificacao {
    Io(String),
    Corrupcao(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Relatorio {
    pub ultimo_lsn: Lsn,
    pub registros: usize,
    pub segmentos: usize,
    pub tem_snapshot: bool,
    pub cauda_truncada: bool,
}

/// Verifica snapshot e segmentos sem alterar o diretório.
pub fn verificar(dir: &Path) -> Result<Relatorio, ErroVerificacao> {
    let erro_io = |erro: io::Error| ErroVerificacao::Io(erro.to_string());
    let mut ultimo_lsn = Lsn(0);
    let mut tem_snapshot = false;
    let caminho_snapshot = dir.join("snapshot.bin");
    if caminho_snapshot.exists() {
        let bytes = fs::read(&caminho_snapshot).map_err(erro_io)?;
        let (lsn, _) = base3::decodificar_snapshot(&bytes)
            .map_err(|erro| ErroVerificacao::Corrupcao(format!("{erro:?}")))?;
        ultimo_lsn = lsn;
        tem_snapshot = true;
    }
    let segmentos = base3::listar_segmentos(dir).map_err(erro_io)?;
    let mut registros = 0usize;
    let mut cauda_truncada = false;
    for (indice, (_, caminho)) in segmentos.iter().enumerate() {
        let bytes = fs::read(caminho).map_err(erro_io)?;
        let lido = wal::ler_segmento(&bytes)
            .map_err(|erro| ErroVerificacao::Corrupcao(format!("{erro:?}")))?;
        if lido.cauda_truncada {
            if indice + 1 != segmentos.len() {
                return Err(ErroVerificacao::Corrupcao(format!(
                    "segmento {} truncado antes do ultimo",
                    caminho.display()
                )));
            }
            cauda_truncada = true;
        }
        for registro in lido.registros {
            registros += 1;
            ultimo_lsn = ultimo_lsn.max(registro.lsn());
        }
    }
    Ok(Relatorio {
        ultimo_lsn,
        registros,
        segmentos: segmentos.len(),
        tem_snapshot,
        cauda_truncada,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static CONTADOR: AtomicU64 = AtomicU64::new(0);

    fn dir_temporario(nome: &str) -> std::path::PathBuf {
        let id = CONTADOR.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "armazem-lab4-{}-{id}-{nome}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn queda_antes_do_fsync_perde_ultimo_registro() {
        let mut disco = DiscoSimulado::novo().falhar_apos_write(2);
        gravar_confirmado(&mut disco, 1, b"sku-1", b"abc").expect("primeiro");
        let erro = gravar_confirmado(&mut disco, 2, b"sku-2", b"def").unwrap_err();
        assert!(erro.contains("antes do fsync"));
        let registros = disco.registros_apos_reinicio().expect("log valido");
        assert_eq!(registros.len(), 1);
        assert_eq!(registros[0].lsn(), Lsn(1));
    }

    #[test]
    fn queda_depois_do_fsync_preserva_registro() {
        let mut disco = DiscoSimulado::novo().falhar_apos_fsync(2);
        gravar_confirmado(&mut disco, 1, b"sku-1", b"abc").expect("primeiro");
        let erro = gravar_confirmado(&mut disco, 2, b"sku-2", b"def").unwrap_err();
        assert!(erro.contains("depois do fsync"));
        let registros = disco.registros_apos_reinicio().expect("log valido");
        assert_eq!(registros.len(), 2);
    }

    #[test]
    fn corrupcao_no_meio_do_log_e_rejeitada() {
        let dir = dir_temporario("corrupcao");
        fs::create_dir_all(&dir).unwrap();
        let mut bytes = wal::codificar(&Registro::Put {
            lsn: Lsn(1),
            chave: b"sku-1".to_vec(),
            valor: b"abc".to_vec(),
        });
        let inicio = bytes.len();
        bytes.extend(wal::codificar(&Registro::Put {
            lsn: Lsn(2),
            chave: b"sku-2".to_vec(),
            valor: b"def".to_vec(),
        }));
        bytes[inicio + wal::TAM_CABECALHO + 1] ^= 0x01;
        fs::write(dir.join("wal-000000000001.log"), bytes).unwrap();

        let erro = verificar(&dir).unwrap_err();
        assert!(matches!(erro, ErroVerificacao::Corrupcao(_)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn verificar_aceita_cauda_truncada_apenas_no_ultimo() {
        let dir = dir_temporario("cauda");
        fs::create_dir_all(&dir).unwrap();
        let mut bytes = wal::codificar(&Registro::Put {
            lsn: Lsn(1),
            chave: b"sku-1".to_vec(),
            valor: b"abc".to_vec(),
        });
        bytes.extend(wal::codificar(&Registro::Put {
            lsn: Lsn(2),
            chave: b"sku-2".to_vec(),
            valor: b"def".to_vec(),
        }));
        bytes.truncate(bytes.len() - 3);
        fs::write(dir.join("wal-000000000001.log"), bytes).unwrap();

        let relatorio = verificar(&dir).expect("cauda truncada na ultima posicao");
        assert!(relatorio.cauda_truncada);
        assert_eq!(relatorio.registros, 1);
        assert_eq!(relatorio.ultimo_lsn, Lsn(1));
        let _ = fs::remove_dir_all(&dir);
    }
}
