//! Tipos de domínio e validação do catálogo.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Item já persistido, com identificador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: i64,
    pub nome: String,
    pub preco_centavos: i64,
}

/// Corpo aceito na criação e na atualização de um item.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NovoItem {
    pub nome: String,
    pub preco_centavos: i64,
}

/// Regras de validação de `NovoItem`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErroValidacao {
    #[error("nome não pode ser vazio")]
    NomeVazio,
    #[error("nome deve ter no máximo 120 caracteres")]
    NomeLongo,
    #[error("preço deve ser maior que zero")]
    PrecoInvalido,
}

impl NovoItem {
    /// Valida todos os campos e devolve a lista completa de erros.
    pub fn validar(&self) -> Result<(), Vec<ErroValidacao>> {
        let mut erros = Vec::new();
        let nome = self.nome.trim();

        if nome.is_empty() {
            erros.push(ErroValidacao::NomeVazio);
        }
        if nome.chars().count() > 120 {
            erros.push(ErroValidacao::NomeLongo);
        }
        if self.preco_centavos <= 0 {
            erros.push(ErroValidacao::PrecoInvalido);
        }

        if erros.is_empty() { Ok(()) } else { Err(erros) }
    }

    /// Remove espaços nas pontas antes de persistir.
    pub fn nome_normalizado(&self) -> String {
        self.nome.trim().to_owned()
    }
}
