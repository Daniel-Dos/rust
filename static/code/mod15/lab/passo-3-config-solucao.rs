use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct Segredo(String);

impl Segredo {
    fn revelar(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Segredo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Segredo(***)")
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ConfiguracaoApp {
    ambiente: String,
    porta: u16,
    pool_max: u32,
    database_url: Segredo,
}

impl Default for ConfiguracaoApp {
    fn default() -> Self {
        Self {
            ambiente: "desenvolvimento".to_owned(),
            porta: 3000,
            pool_max: 5,
            database_url: Segredo(
                "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned(),
            ),
        }
    }
}

fn carregar(
    arquivo_json: &str,
    env: &HashMap<&str, &str>,
) -> Result<ConfiguracaoApp, String> {
    // Defaults primeiro; cada camada sobrescreve as chaves que define.
    let mut mapa = match serde_json::to_value(ConfiguracaoApp::default())
        .map_err(|erro| erro.to_string())?
    {
        Value::Object(mapa) => mapa,
        _ => return Err("defaults não viraram objeto JSON".to_owned()),
    };

    let arquivo: Map<String, Value> =
        serde_json::from_str(arquivo_json).map_err(|erro| erro.to_string())?;
    for (chave, valor) in arquivo {
        mapa.insert(chave, valor);
    }

    for (chave, valor) in env {
        let Some(campo) = chave.strip_prefix("CATALOGO__") else {
            continue;
        };
        let campo = campo.to_ascii_lowercase();
        // Números e booleanos viram valor tipado; o resto fica como string.
        let valor = serde_json::from_str::<Value>(valor)
            .unwrap_or_else(|_| Value::String((*valor).to_owned()));
        mapa.insert(campo, valor);
    }

    serde_json::from_value(Value::Object(mapa)).map_err(|erro| erro.to_string())
}

fn mostrar(rotulo: &str, resultado: Result<ConfiguracaoApp, String>) {
    match resultado {
        Ok(config) => {
            println!(
                "{rotulo}: ambiente={:?} porta={} pool_max={} database_url={:?}",
                config.ambiente, config.porta, config.pool_max, config.database_url
            );
            println!(
                "segredo carregado: {}",
                !config.database_url.revelar().is_empty()
            );
        }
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
