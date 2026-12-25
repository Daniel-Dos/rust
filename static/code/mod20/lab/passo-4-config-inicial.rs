// TODO: amplie a configuração tipada do Módulo 01 com os parâmetros de
// concorrência.
//
// Tarefas:
// 1. Acrescente `shards: usize` e `capacidade: usize` a `Config`.
// 2. Use os padrões `shards = 8` e `capacidade = 64`.
// 3. Aceite `--shards <N>` (1..=64) e `--capacidade <N>` (1..=1024).
// 4. Rejeite texto não numérico e números fora da faixa com
//    `ErroConfig::ShardsInvalido` e `ErroConfig::CapacidadeInvalida`.
// 5. Reutilize `armazem_store::MAX_SHARDS` e `armazem_import::MAX_CAPACIDADE`
//    nas mensagens de erro e na validação.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Modo {
    Memoria,
    Arquivo(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub modo: Modo,
    pub prefixo_padrao: String,
    pub verboso: bool,
    // TODO: shards e capacidade
}

impl Default for Config {
    fn default() -> Self {
        Self {
            modo: Modo::Memoria,
            prefixo_padrao: "sku-".to_owned(),
            verboso: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroConfig {
    ArgumentoDesconhecido(String),
    ValorAusente(&'static str),
    ModoInvalido(String),
    CaminhoObrigatorio,
    CaminhoSemModo,
    PrefixoInvalido(String),
    // TODO: ShardsInvalido(String), CapacidadeInvalida(String)
}

impl fmt::Display for ErroConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArgumentoDesconhecido(argumento) => {
                write!(formatter, "argumento desconhecido: {argumento}")
            }
            Self::ValorAusente(flag) => write!(formatter, "valor ausente para {flag}"),
            Self::ModoInvalido(valor) => {
                write!(formatter, "modo invalido: {valor} (use memoria ou arquivo)")
            }
            Self::CaminhoObrigatorio => {
                formatter.write_str("--modo arquivo exige --caminho <arquivo>")
            }
            Self::CaminhoSemModo => {
                formatter.write_str("--caminho so pode ser usado com --modo arquivo")
            }
            Self::PrefixoInvalido(prefixo) => {
                write!(formatter, "prefixo invalido: {prefixo:?} (use letras, digitos, - ou _)")
            }
        }
    }
}

pub fn parse(_args: &[String]) -> Result<Config, ErroConfig> {
    todo!("interpretar --shards e --capacidade além das flags existentes")
}
