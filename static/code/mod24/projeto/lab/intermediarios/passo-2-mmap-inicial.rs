// TODO: implemente a leitura de segmentos do WAL com mmap.
//
// Tarefas:
// 1. Crie `ArquivoMapeado` com Conteudo::Vazio ou Conteudo::Mapa(Mmap); em
//    `abrir`, consulte metadata().len() e não chame map para arquivo vazio.
// 2. Exponha apenas bytes(&self) -> &[u8], len, is_empty e caminho. Deixe o
//    unsafe restrito à chamada MmapOptions::new().map(&arquivo), com SAFETY.
// 3. Crie `ErroMapa::{Io, Wal}` convertendo ErroWal e implementando
//    Display/Error.
// 4. Em `SegmentoMapeado::abrir`, mapeie o arquivo e valide com
//    armazem_wal::ler_segmento antes de guardar; exponha registros, bytes,
//    bytes_validos, cauda_truncada e caminho.
// 5. Teste segmento válido, corte na cauda, corrupção no meio, arquivo vazio e
//    arquivo inexistente.

#![deny(unsafe_op_in_unsafe_fn)]
#![allow(dead_code, unused_variables)]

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
        todo!("formatar ErroMapa::Io e ErroMapa::Wal")
    }
}

impl std::error::Error for ErroMapa {}

impl From<ErroWal> for ErroMapa {
    fn from(erro: ErroWal) -> Self {
        todo!("converter ErroWal em ErroMapa::Wal")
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
        todo!("abrir o arquivo, consultar tamanho e mapear somente leitura se não vazio")
    }

    #[must_use]
    pub fn caminho(&self) -> &Path {
        todo!("devolver o caminho guardado")
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        todo!("devolver &[] para Vazio ou o slice do Mmap")
    }

    #[must_use]
    pub fn len(&self) -> usize {
        todo!("delegar para bytes().len()")
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        todo!("delegar para bytes().is_empty()")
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
        todo!("abrir o ArquivoMapeado e validar com ler_segmento")
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        todo!("devolver os bytes do arquivo mapeado")
    }

    #[must_use]
    pub fn registros(&self) -> &[Registro] {
        todo!("devolver os registros validados")
    }

    #[must_use]
    pub fn bytes_validos(&self) -> usize {
        todo!("devolver o total de bytes válidos")
    }

    #[must_use]
    pub fn cauda_truncada(&self) -> bool {
        todo!("informar se a cauda está truncada")
    }

    #[must_use]
    pub fn caminho(&self) -> &Path {
        todo!("devolver o caminho do arquivo")
    }
}
