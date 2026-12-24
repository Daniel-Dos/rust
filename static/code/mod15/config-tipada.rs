use std::fmt;
use std::time::Duration;

use config::{Config, Environment, File};
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Ambiente {
    Desenvolvimento,
    Teste,
    Producao,
}

impl Ambiente {
    fn arquivo(&self) -> &'static str {
        match self {
            Ambiente::Desenvolvimento => "config/desenvolvimento",
            Ambiente::Teste => "config/teste",
            Ambiente::Producao => "config/producao",
        }
    }
}

#[derive(Deserialize)]
#[serde(transparent)]
struct Segredo(String);

impl Segredo {
    fn revelar(&self) -> &str {
        &self.0
    }
}

// `Debug` nunca imprime o valor: evita vazar a senha em logs.
impl fmt::Debug for Segredo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Segredo(***)")
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppConfig {
    ambiente: Ambiente,
    porta: u16,
    #[serde(default = "default_pool_max")]
    pool_max: u32,
    #[serde(default = "default_pool_timeout_ms")]
    pool_timeout_ms: u64,
    database_url: Segredo,
}

fn default_pool_max() -> u32 {
    5
}

fn default_pool_timeout_ms() -> u64 {
    3000
}

fn ambiente_ativo() -> Result<Ambiente, config::ConfigError> {
    let bruto = std::env::var("CATALOGO__AMBIENTE")
        .unwrap_or_else(|_| "desenvolvimento".to_owned());
    match bruto.as_str() {
        "desenvolvimento" => Ok(Ambiente::Desenvolvimento),
        "teste" => Ok(Ambiente::Teste),
        "producao" => Ok(Ambiente::Producao),
        outro => Err(config::ConfigError::Message(format!(
            "ambiente desconhecido: {outro:?} (use desenvolvimento, teste ou producao)"
        ))),
    }
}

impl AppConfig {
    fn carregar() -> Result<Self, config::ConfigError> {
        let ambiente = ambiente_ativo()?;

        // Origens adicionadas depois sobrescrevem as anteriores:
        // defaults do código < default.toml < {ambiente}.toml < local.toml < env.
        let mut builder = Config::builder()
            .add_source(File::with_name("config/default").required(false))
            .add_source(File::with_name(ambiente.arquivo()).required(false));

        // local.toml é sobrescrita de máquina; não entra em produção.
        if ambiente != Ambiente::Producao {
            builder = builder.add_source(File::with_name("config/local").required(false));
        }

        builder
            .add_source(
                Environment::with_prefix("CATALOGO")
                    .separator("__")
                    .try_parsing(true),
            )
            .build()?
            .try_deserialize()
    }

    fn pool_timeout(&self) -> Duration {
        Duration::from_millis(self.pool_timeout_ms)
    }
}

fn main() {
    match AppConfig::carregar() {
        Ok(config) => {
            println!("ambiente: {:?}", config.ambiente);
            println!("porta: {}", config.porta);
            println!("pool_max: {}", config.pool_max);
            println!("timeout: {:?}", config.pool_timeout());
            println!(
                "database_url definido: {}",
                !config.database_url.revelar().is_empty()
            );
            // O Debug de `Segredo` mascara a URL com credenciais.
            println!("debug seguro: {config:?}");
        }
        Err(erro) => {
            eprintln!("configuração inválida: {erro}");
            std::process::exit(1);
        }
    }
}
