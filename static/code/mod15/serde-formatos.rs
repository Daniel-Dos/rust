use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
struct ConfigServico {
    database_url: String,
    pool_max: u32,
    porta: u16,
}

fn main() {
    let config = ConfigServico {
        database_url: "postgres://catalogo:catalogo@localhost:5432/catalogo".to_owned(),
        pool_max: 5,
        porta: 8080,
    };

    let json = serde_json::to_string_pretty(&config).expect("serializar JSON");
    println!("json:\n{json}");

    let toml = toml::to_string(&config).expect("serializar TOML");
    println!("toml:\n{toml}");

    let lido: ConfigServico =
        toml::from_str("database_url = \"postgres://db/catalogo\"\npool_max = 10\nporta = 3000\n")
            .expect("ler TOML");
    println!("lido: {lido:?}");
}
