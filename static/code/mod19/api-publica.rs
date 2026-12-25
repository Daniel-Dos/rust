//! API publica pequena: tipo validado no construtor, erro extensivel e
//! mensagens que nao vazam detalhes internos.

use std::fmt;

/// Newtype com invariante: nunca existe `Chave` vazia ou longa demais.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chave(String);

pub const CHAVE_MAX_BYTES: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroChave {
    Vazia,
    MuitoLonga { max: usize, recebido: usize },
}

impl fmt::Display for ErroChave {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vazia => write!(formatter, "chave nao pode ser vazia"),
            Self::MuitoLonga { max, recebido } => {
                write!(formatter, "chave tem {recebido} bytes; limite de {max}")
            }
        }
    }
}

impl std::error::Error for ErroChave {}

impl Chave {
    #[must_use = "uma chave invalida descartada esconde o erro de validacao"]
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

/// Enum de erro publico e `#[non_exhaustive]`: novos casos podem entrar em uma
/// versao minor sem quebrar quem ja faz `match` com um braco curinga.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroArmazem {
    NaoEncontrado(Chave),
    LimiteExcedido { limite: usize },
    FalhaInterna,
}

impl fmt::Display for ErroArmazem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NaoEncontrado(chave) => write!(formatter, "chave nao encontrada: {chave}"),
            Self::LimiteExcedido { limite } => {
                write!(formatter, "limite de {limite} bytes excedido")
            }
            Self::FalhaInterna => formatter.write_str("falha interna ao acessar o armazem"),
        }
    }
}

impl std::error::Error for ErroArmazem {}

fn mensagem_publica(erro: &ErroArmazem) -> &'static str {
    match erro {
        ErroArmazem::NaoEncontrado(_) => "recurso nao encontrado",
        ErroArmazem::LimiteExcedido { .. } => "valor grande demais",
        ErroArmazem::FalhaInterna => "erro interno; tente novamente",
        // Em outra crate, `#[non_exhaustive]` obrigaria um braco `_` aqui.
        // Dentro da propria crate o compilador cobra todos os casos.
    }
}

fn main() {
    let chave = Chave::nova("sku-42").expect("chave valida");
    println!("chave: {chave}");

    match Chave::nova("   ") {
        Ok(_) => println!("inesperado: chave vazia aceita"),
        Err(erro) => println!("vazia rejeitada: {erro}"),
    }

    match Chave::nova("a".repeat(CHAVE_MAX_BYTES + 1)) {
        Ok(_) => println!("inesperado: chave longa aceita"),
        Err(erro) => println!("longa rejeitada: {erro}"),
    }

    let erro = ErroArmazem::NaoEncontrado(chave);
    println!("erro publico: {erro}");
    println!("mensagem bruta: {}", mensagem_publica(&erro));
}
