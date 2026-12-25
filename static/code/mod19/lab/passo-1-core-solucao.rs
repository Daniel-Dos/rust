//! Núcleo do `armazem`: tipos validados, erros e a porta de armazenamento.
//!
//! Esta crate não conhece `armazem-store` nem `armazem-cli`; quem depende dela
//! são os adapters e a borda.

use std::fmt;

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
    FalhaInterna(String),
}

impl fmt::Display for ErroArmazem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Chave(erro) => write!(formatter, "{erro}"),
            Self::Valor(erro) => write!(formatter, "{erro}"),
            Self::NaoEncontrado(chave) => write!(formatter, "chave não encontrada: {chave}"),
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

#[cfg(test)]
mod testes {
    use super::*;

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
        assert_eq!(Chave::nova(no_limite).expect("limite aceito").as_str().len(), CHAVE_MAX_BYTES);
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
}
