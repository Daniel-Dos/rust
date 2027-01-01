//! Mapeamento de arquivo somente leitura com `memmap2`, encapsulado em uma API
//! que valida limites e não expõe `unsafe` para quem chama.

use std::error::Error;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

use memmap2::{Mmap, MmapOptions};

/// Arquivo mapeado em memória somente leitura.
///
/// O mapa vive enquanto `ArquivoMapeado` viver. Todo acesso passa por slices
/// validados; não existe método que devolva `&mut [u8]` para o arquivo.
pub struct ArquivoMapeado {
    mapa: Mmap,
}

impl ArquivoMapeado {
    /// Abre um arquivo e mapeia todo o conteúdo em modo somente leitura.
    ///
    /// # Errors
    ///
    /// Retorna erro de I/O quando o arquivo não existe ou não pode ser mapeado.
    pub fn abrir(caminho: &Path) -> std::io::Result<Self> {
        let arquivo = File::open(caminho)?;
        // SAFETY: o mapa é somente leitura, o arquivo fica aberto durante a
        // chamada e não há código que escreva ou trunque o arquivo por este
        // handle. Quem alterar o arquivo por fora pode causar SIGBUS ao ler
        // páginas além do novo tamanho; por isso o arquivo de dados é imutável
        // enquanto o mapa está em uso.
        let mapa = unsafe { MmapOptions::new().map(&arquivo)? };
        Ok(Self { mapa })
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.mapa
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.mapa.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.mapa.is_empty()
    }
}

/// Lê um cabeçalho hipotético de 10 bytes: `versao: u16` e `lsn: u64`.
/// Devolve `None` se o arquivo mapeado for curto demais.
#[must_use]
pub fn ler_cabecalho(bytes: &[u8]) -> Option<(u16, u64)> {
    let versao = u16::from_le_bytes(bytes.get(0..2)?.try_into().ok()?);
    let lsn = u64::from_le_bytes(bytes.get(2..10)?.try_into().ok()?);
    Some((versao, lsn))
}

fn main() -> Result<(), Box<dyn Error>> {
    let caminho = std::env::temp_dir().join(format!("armazem-mmap-{}.bin", std::process::id()));
    {
        let mut arquivo = File::create(&caminho)?;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&42u64.to_le_bytes());
        bytes.extend_from_slice(b"resto do registro");
        arquivo.write_all(&bytes)?;
        arquivo.sync_all()?;
    }

    let mapeado = ArquivoMapeado::abrir(&caminho)?;
    println!("tamanho mapeado: {}", mapeado.len());
    println!("cabeçalho: {:?}", ler_cabecalho(mapeado.bytes()));
    println!("arquivo curto: {:?}", ler_cabecalho(&mapeado.bytes()[..4]));

    drop(mapeado);
    fs::remove_file(&caminho)?;
    Ok(())
}
