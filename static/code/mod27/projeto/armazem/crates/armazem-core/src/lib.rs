//! Núcleo do `armazem`: tipos validados, erros, métricas e a porta de
//! armazenamento.
//!
//! Esta crate não conhece `armazem-store`, `armazem-import` nem `armazem-cli`;
//! quem depende dela são os adapters e a borda.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Tamanho máximo de uma chave, em bytes.
pub const CHAVE_MAX_BYTES: usize = 32;

/// Tamanho máximo de um valor, em bytes.
pub const VALOR_MAX_BYTES: usize = 4096;

/// Chave validada: não existe `Chave` vazia nem maior que o limite.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chave(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroChave {
    Vazia,
    MuitoLonga { max: usize, recebido: usize },
}

impl fmt::Display for ErroChave {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vazia => write!(formatter, "chave não pode ser vazia"),
            Self::MuitoLonga { max, recebido } => {
                write!(formatter, "chave tem {recebido} bytes; limite de {max}")
            }
        }
    }
}

impl std::error::Error for ErroChave {}

impl Chave {
    /// Valida e cria uma chave.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroChave`] quando o texto é vazio (ou só tem espaços) ou
    /// quando passa de [`CHAVE_MAX_BYTES`].
    pub fn nova(texto: impl Into<String>) -> Result<Self, ErroChave> {
        let texto = texto.into();
        if texto.trim().is_empty() {
            return Err(ErroChave::Vazia);
        }
        if texto.len() > CHAVE_MAX_BYTES {
            return Err(ErroChave::MuitoLonga {
                max: CHAVE_MAX_BYTES,
                recebido: texto.len(),
            });
        }
        Ok(Self(texto))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Chave {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Valor binário validado contra o limite de tamanho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Valor(Vec<u8>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroValor {
    MuitoGrande { max: usize, recebido: usize },
}

impl fmt::Display for ErroValor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MuitoGrande { max, recebido } => {
                write!(formatter, "valor tem {recebido} bytes; limite de {max}")
            }
        }
    }
}

impl std::error::Error for ErroValor {}

impl Valor {
    /// Cria um valor de até [`VALOR_MAX_BYTES`] bytes; o valor vazio é aceito.
    ///
    /// # Errors
    ///
    /// Retorna [`ErroValor`] quando o conteúdo passa do limite.
    pub fn novo(bytes: impl Into<Vec<u8>>) -> Result<Self, ErroValor> {
        let bytes = bytes.into();
        if bytes.len() > VALOR_MAX_BYTES {
            return Err(ErroValor::MuitoGrande {
                max: VALOR_MAX_BYTES,
                recebido: bytes.len(),
            });
        }
        Ok(Self(bytes))
    }

    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

/// Erros que a borda precisa distinguir. `#[non_exhaustive]` permite acrescentar
/// variantes sem quebrar os adapters que já existem no workspace.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroArmazem {
    Chave(ErroChave),
    Valor(ErroValor),
    NaoEncontrado(Chave),
    Configuracao(String),
    Sobrecarga,
    Indisponivel(String),
    SomenteLeitura,
    Drenando,
    Encerrado,
    FalhaInterna(String),
}

impl fmt::Display for ErroArmazem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Chave(erro) => write!(formatter, "{erro}"),
            Self::Valor(erro) => write!(formatter, "{erro}"),
            Self::NaoEncontrado(chave) => write!(formatter, "chave não encontrada: {chave}"),
            Self::Configuracao(detalhe) => write!(formatter, "configuração inválida: {detalhe}"),
            Self::Sobrecarga => write!(formatter, "fila de importação cheia; tente novamente"),
            Self::Indisponivel(detalhe) => write!(formatter, "serviço indisponível: {detalhe}"),
            Self::SomenteLeitura => formatter.write_str("serviço em modo somente leitura"),
            Self::Drenando => formatter.write_str("serviço em drenagem"),
            Self::Encerrado => formatter.write_str("serviço encerrado"),
            Self::FalhaInterna(detalhe) => write!(formatter, "falha interna do armazém: {detalhe}"),
        }
    }
}

impl std::error::Error for ErroArmazem {}

impl From<ErroChave> for ErroArmazem {
    fn from(erro: ErroChave) -> Self {
        Self::Chave(erro)
    }
}

impl From<ErroValor> for ErroArmazem {
    fn from(erro: ErroValor) -> Self {
        Self::Valor(erro)
    }
}

pub type Resultado<T> = Result<T, ErroArmazem>;

/// Porta de armazenamento: a borda e os casos de uso dependem só deste contrato.
pub trait Armazem: Send + Sync {
    fn inserir(&self, chave: Chave, valor: Valor) -> Resultado<()>;
    fn obter(&self, chave: &Chave) -> Resultado<Valor>;
    fn remover(&self, chave: &Chave) -> Resultado<Valor>;
    fn listar(&self, prefixo: &str) -> Resultado<Vec<Chave>>;
}

#[derive(Debug, Default)]
struct Contadores {
    insercoes: AtomicU64,
    leituras: AtomicU64,
    remocoes: AtomicU64,
    erros: AtomicU64,
    importados: AtomicU64,
}

/// Handle clonável de métricas do `armazem`.
///
/// Cada contador é independente e usa `Ordering::Relaxed`: o valor final de
/// um contador está correto, mas um snapshot pode observar combinações de
/// contadores de instantes diferentes. Para um retrato atômico entre campos,
/// seria necessário um lock ou um esquema de geração.
#[derive(Debug, Clone, Default)]
pub struct Metricas {
    contadores: Arc<Contadores>,
}

/// Retrato imutável das métricas no momento da leitura.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MetricasSnapshot {
    pub insercoes: u64,
    pub leituras: u64,
    pub remocoes: u64,
    pub erros: u64,
    pub importados: u64,
}

impl Metricas {
    #[must_use]
    pub fn nova() -> Self {
        Self::default()
    }

    pub fn registrar_insercao(&self) {
        self.contadores.insercoes.fetch_add(1, Ordering::Relaxed);
    }

    pub fn registrar_leitura(&self) {
        self.contadores.leituras.fetch_add(1, Ordering::Relaxed);
    }

    pub fn registrar_remocao(&self) {
        self.contadores.remocoes.fetch_add(1, Ordering::Relaxed);
    }

    pub fn registrar_erro(&self) {
        self.contadores.erros.fetch_add(1, Ordering::Relaxed);
    }

    pub fn registrar_importado(&self) {
        self.contadores.importados.fetch_add(1, Ordering::Relaxed);
    }

    #[must_use]
    pub fn snapshot(&self) -> MetricasSnapshot {
        MetricasSnapshot {
            insercoes: self.contadores.insercoes.load(Ordering::Relaxed),
            leituras: self.contadores.leituras.load(Ordering::Relaxed),
            remocoes: self.contadores.remocoes.load(Ordering::Relaxed),
            erros: self.contadores.erros.load(Ordering::Relaxed),
            importados: self.contadores.importados.load(Ordering::Relaxed),
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::thread;

    #[test]
    fn chave_rejeita_vazia_e_espacos() {
        assert_eq!(Chave::nova(""), Err(ErroChave::Vazia));
        assert_eq!(Chave::nova("   "), Err(ErroChave::Vazia));
    }

    #[test]
    fn chave_rejeita_acima_do_limite() {
        let longa = "a".repeat(CHAVE_MAX_BYTES + 1);
        assert_eq!(
            Chave::nova(longa),
            Err(ErroChave::MuitoLonga {
                max: CHAVE_MAX_BYTES,
                recebido: CHAVE_MAX_BYTES + 1,
            })
        );
    }

    #[test]
    fn chave_aceita_no_limite() {
        let no_limite = "a".repeat(CHAVE_MAX_BYTES);
        assert_eq!(
            Chave::nova(no_limite)
                .expect("limite aceito")
                .as_str()
                .len(),
            CHAVE_MAX_BYTES
        );
    }

    #[test]
    fn valor_aceita_vazio_e_rejeita_grande() {
        assert!(Valor::novo(Vec::new()).expect("vazio aceito").is_empty());
        let grande = vec![0_u8; VALOR_MAX_BYTES + 1];
        assert_eq!(
            Valor::novo(grande),
            Err(ErroValor::MuitoGrande {
                max: VALOR_MAX_BYTES,
                recebido: VALOR_MAX_BYTES + 1,
            })
        );
    }

    #[test]
    fn metricas_comecam_zeradas() {
        assert_eq!(Metricas::nova().snapshot(), MetricasSnapshot::default());
    }

    #[test]
    fn metricas_contam_em_threads() {
        let metricas = Metricas::nova();
        let mut handles = Vec::new();
        for _ in 0..4 {
            let metricas = metricas.clone();
            handles.push(thread::spawn(move || {
                for _ in 0..1_000 {
                    metricas.registrar_insercao();
                }
            }));
        }
        for handle in handles {
            handle.join().expect("thread sem panic");
        }
        assert_eq!(metricas.snapshot().insercoes, 4_000);
    }
}
