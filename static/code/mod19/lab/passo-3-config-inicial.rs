// TODO: implemente a configuracao tipada da CLI.
//
// Tarefas:
// 1. Aceite `--modo memoria|arquivo`, `--caminho <arquivo>`,
//    `--prefixo <texto>` e `--verboso`.
// 2. Rejeite argumento desconhecido, valor ausente e modo invalido.
// 3. `--modo arquivo` exige `--caminho`; `--caminho` sem esse modo e erro.
// 4. O prefixo padrao e `sku-` e so aceita letras, digitos, `-` e `_`.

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

impl std::error::Error for ErroConfig {}

pub fn parse(_args: &[String]) -> Result<Config, ErroConfig> {
    todo!("interpretar as flags e validar a configuracao")
}
