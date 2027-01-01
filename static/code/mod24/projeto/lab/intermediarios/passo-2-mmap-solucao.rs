//! Leitura de segmentos do WAL com `mmap`, encapsulada em API segura.
//!
//! O único `unsafe` da crate é a chamada que cria o mapa somente leitura.
//! Fora dela, todo acesso é por slices com verificação de limites feita por
//! `armazem-wal`: o mapa nunca é exposto como `&mut [u8]` e não sobrevive ao
//! arquivo mapeado.
#![deny(unsafe_op_in_unsafe_fn)]

use std::fmt;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use armazem_wal::{ErroWal, Registro, SegmentoLido, ler_segmento};
use memmap2::{Mmap, MmapOptions};

/// Erros ao abrir ou validar um arquivo mapeado.
#[derive(Debug)]
pub enum ErroMapa {
    Io { caminho: PathBuf, erro: io::Error },
    Wal(ErroWal),
}

impl fmt::Display for ErroMapa {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { caminho, erro } => {
                write!(formatter, "falha de I/O em {}: {erro}", caminho.display())
            }
            Self::Wal(erro) => write!(formatter, "segmento inválido: {erro}"),
        }
    }
}

impl std::error::Error for ErroMapa {}

impl From<ErroWal> for ErroMapa {
    fn from(erro: ErroWal) -> Self {
        Self::Wal(erro)
    }
}

enum Conteudo {
    Vazio,
    Mapa(Mmap),
}

/// Arquivo aberto em memória somente leitura.
///
/// Arquivos vazios são aceitos sem chamar `mmap` (o kernel recusa mapear zero
/// bytes) e aparecem como um slice vazio.
pub struct ArquivoMapeado {
    caminho: PathBuf,
    conteudo: Conteudo,
}

impl ArquivoMapeado {
    /// Mapeia o arquivo inteiro em modo somente leitura.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroMapa::Io`] quando o arquivo não pode ser aberto ou mapeado.
    pub fn abrir(caminho: impl AsRef<Path>) -> Result<Self, ErroMapa> {
        let caminho = caminho.as_ref();
        let arquivo = File::open(caminho).map_err(|erro| ErroMapa::Io {
            caminho: caminho.to_path_buf(),
            erro,
        })?;
        let tamanho = arquivo
            .metadata()
            .map_err(|erro| ErroMapa::Io {
                caminho: caminho.to_path_buf(),
                erro,
            })?
            .len();
        let conteudo = if tamanho == 0 {
            Conteudo::Vazio
        } else {
            // SAFETY: o mapa é somente leitura e cobre o arquivo aberto nesta
            // chamada. Nenhum `&mut` é criado a partir dele; quem altera ou
            // trunca o arquivo por fora pode provocar SIGBUS, então o contrato
            // do `armazem` mantém o diretório de dados imutável durante a
            // leitura mapeada.
            let mapa = unsafe { MmapOptions::new().map(&arquivo) }.map_err(|erro| {
                ErroMapa::Io {
                    caminho: caminho.to_path_buf(),
                    erro,
                }
            })?;
            Conteudo::Mapa(mapa)
        };
        Ok(Self {
            caminho: caminho.to_path_buf(),
            conteudo,
        })
    }

    #[must_use]
    pub fn caminho(&self) -> &Path {
        &self.caminho
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        match &self.conteudo {
            Conteudo::Vazio => &[],
            Conteudo::Mapa(mapa) => mapa,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.bytes().len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bytes().is_empty()
    }
}

/// Segmento do WAL mapeado e já validado.
///
/// A validação acontece em `abrir`, antes de qualquer registro ser exposto.
/// Um segmento com CRC errado no meio ou LSN fora de ordem falha na abertura;
/// cauda truncada continua sendo representada por `cauda_truncada()`, como no
/// leitor do Módulo 05.
pub struct SegmentoMapeado {
    arquivo: ArquivoMapeado,
    lido: SegmentoLido,
}

impl SegmentoMapeado {
    /// Mapeia e valida um segmento do WAL, sem copiar o conteúdo para um `Vec`.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroMapa::Io`] ou [`ErroMapa::Wal`] quando o arquivo não pode
    /// ser lido ou o conteúdo não é um segmento válido.
    pub fn abrir(caminho: impl AsRef<Path>) -> Result<Self, ErroMapa> {
        let arquivo = ArquivoMapeado::abrir(caminho)?;
        let lido = ler_segmento(arquivo.bytes())?;
        Ok(Self { arquivo, lido })
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        self.arquivo.bytes()
    }

    #[must_use]
    pub fn registros(&self) -> &[Registro] {
        &self.lido.registros
    }

    #[must_use]
    pub fn bytes_validos(&self) -> usize {
        self.lido.bytes_validos
    }

    #[must_use]
    pub fn cauda_truncada(&self) -> bool {
        self.lido.cauda_truncada
    }

    #[must_use]
    pub fn caminho(&self) -> &Path {
        self.arquivo.caminho()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use armazem_wal::{Lsn, codificar};

    static CONTADOR: AtomicU64 = AtomicU64::new(0);

    fn arquivo_temporario(nome: &str, bytes: &[u8]) -> PathBuf {
        let id = CONTADOR.fetch_add(1, Ordering::Relaxed);
        let caminho = std::env::temp_dir().join(format!(
            "armazem-mmap-{}-{id}-{nome}",
            std::process::id()
        ));
        fs::write(&caminho, bytes).expect("grava temporário");
        caminho
    }

    fn dois_registros() -> Vec<u8> {
        let mut bytes = codificar(&Registro::Put {
            lsn: Lsn::novo(1),
            chave: b"sku-1".to_vec(),
            valor: b"abc".to_vec(),
        });
        bytes.extend_from_slice(&codificar(&Registro::Delete {
            lsn: Lsn::novo(2),
            chave: b"sku-1".to_vec(),
        }));
        bytes
    }

    #[test]
    fn segmento_valido_e_lido_sem_copia() {
        let bytes = dois_registros();
        let caminho = arquivo_temporario("valido.log", &bytes);
        let segmento = SegmentoMapeado::abrir(&caminho).expect("abre");
        assert_eq!(segmento.bytes(), bytes.as_slice());
        assert_eq!(segmento.registros().len(), 2);
        assert_eq!(segmento.registros()[0].lsn(), Lsn::novo(1));
        assert!(!segmento.cauda_truncada());
        assert_eq!(segmento.bytes_validos(), bytes.len());
        let _ = fs::remove_file(caminho);
    }

    #[test]
    fn cauda_truncada_e_aceita_no_ultimo_registro() {
        let mut bytes = dois_registros();
        bytes.truncate(bytes.len() - 4);
        let caminho = arquivo_temporario("truncado.log", &bytes);
        let segmento = SegmentoMapeado::abrir(&caminho).expect("abre");
        assert!(segmento.cauda_truncada());
        assert_eq!(segmento.registros().len(), 1);
        assert!(segmento.bytes_validos() < bytes.len());
        let _ = fs::remove_file(caminho);
    }

    #[test]
    fn corrupcao_no_meio_falha_na_abertura() {
        let mut bytes = dois_registros();
        bytes[25] ^= 0x01;
        let caminho = arquivo_temporario("corrompido.log", &bytes);
        let erro = SegmentoMapeado::abrir(&caminho)
            .err()
            .expect("deveria falhar");
        assert!(matches!(erro, ErroMapa::Wal(ErroWal::Corrupcao { .. })), "{erro}");
        let _ = fs::remove_file(caminho);
    }

    #[test]
    fn arquivo_vazio_nao_chama_mmap() {
        let caminho = arquivo_temporario("vazio.log", &[]);
        let arquivo = ArquivoMapeado::abrir(&caminho).expect("abre");
        assert!(arquivo.is_empty());
        assert_eq!(arquivo.bytes(), &[]);
        let segmento = SegmentoMapeado::abrir(&caminho).expect("abre segmento");
        assert!(segmento.registros().is_empty());
        let _ = fs::remove_file(caminho);
    }

    #[test]
    fn arquivo_inexistente_devolve_io() {
        let caminho = std::env::temp_dir().join("armazem-mmap-nao-existe-xyz.log");
        let _ = fs::remove_file(&caminho);
        let erro = ArquivoMapeado::abrir(&caminho).err().expect("erro");
        assert!(matches!(erro, ErroMapa::Io { .. }), "{erro}");
    }
}
