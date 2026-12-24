use std::collections::HashMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(default)]
struct ConfiguracaoApp {
    ambiente: String,
    porta: u16,
    pool_max: u32,
    database_url: String,
}

impl Default for ConfiguracaoApp {
    fn default() -> Self {
        Self {
            ambiente: "desenvolvimento".to_owned(),
            porta: 3000,
            pool_max: 5,
            database_url: "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned(),
        }
    }
}

fn carregar(
    arquivo_json: &str,
    env: &HashMap<&str, &str>,
) -> Result<ConfiguracaoApp, String> {
    // TODO: comece pelos defaults, aplique o arquivo e depois o ambiente.
    let _ = env;
    serde_json::from_str(arquivo_json).map_err(|erro| erro.to_string())
}

fn mostrar(rotulo: &str, resultado: Result<ConfiguracaoApp, String>) {
    match resultado {
        Ok(config) => println!(
            "{rotulo}: ambiente={} porta={} pool_max={} database_url={}",
            config.ambiente, config.porta, config.pool_max, config.database_url
        ),
        Err(erro) => println!("{rotulo}: erro: {erro}"),
    }
}

fn main() {
    let arquivo = r#"{"ambiente":"producao","porta":8080,"pool_max":20}"#;

    let mut env = HashMap::new();
    env.insert("CATALOGO__PORTA", "9090");
    env.insert("CATALOGO__POOL_MAX", "10");

    mostrar("env valido", carregar(arquivo, &env));

    let mut env_com_extra = env.clone();
    env_com_extra.insert("CATALOGO__MOEDA", "BRL");
    mostrar("campo desconhecido", carregar(arquivo, &env_com_extra));
}
