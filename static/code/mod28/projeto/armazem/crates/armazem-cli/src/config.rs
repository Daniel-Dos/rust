//! Configuração tipada da CLI do `armazem`.
//!
//! Tudo o que a CLI aceita é validado uma vez, na borda, e vira um `Config`.
//! O resto do programa não precisa saber que existe texto de linha de comando.

use std::fmt;

use armazem_import::MAX_CAPACIDADE;
use armazem_persist::PerfilWal;
use armazem_store::MAX_SHARDS;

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
    pub shards: usize,
    pub capacidade: usize,
    /// Usa leitura por `mmap` no comando `verificar`.
    pub usar_mmap: bool,
    /// Perfil de leitura do WAL: baseline ou rápido.
    pub perfil_wal: PerfilWal,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            modo: Modo::Memoria,
            prefixo_padrao: "sku-".to_owned(),
            verboso: false,
            shards: 8,
            capacidade: 64,
            usar_mmap: false,
            perfil_wal: PerfilWal::Rapido,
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
    ShardsInvalido(String),
    CapacidadeInvalida(String),
    PerfilInvalido(String),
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
                write!(
                    formatter,
                    "prefixo invalido: {prefixo:?} (use letras, digitos, - ou _)"
                )
            }
            Self::ShardsInvalido(valor) => {
                write!(
                    formatter,
                    "shards invalido: {valor:?} (use um inteiro entre 1 e {MAX_SHARDS})"
                )
            }
            Self::CapacidadeInvalida(valor) => {
                write!(
                    formatter,
                    "capacidade invalida: {valor:?} (use um inteiro entre 1 e {MAX_CAPACIDADE})"
                )
            }
            Self::PerfilInvalido(valor) => {
                write!(
                    formatter,
                    "perfil invalido: {valor:?} (use baseline ou rapido)"
                )
            }
        }
    }
}

impl std::error::Error for ErroConfig {}

fn valor<'a>(args: &'a [String], indice: usize, flag: &'static str) -> Result<&'a str, ErroConfig> {
    args.get(indice + 1)
        .map(String::as_str)
        .ok_or(ErroConfig::ValorAusente(flag))
}

fn prefixo_valido(prefixo: &str) -> bool {
    !prefixo.is_empty()
        && prefixo
            .chars()
            .all(|caractere| caractere.is_ascii_alphanumeric() || matches!(caractere, '-' | '_'))
}

fn parse_numero(
    texto: &str,
    maximo: usize,
    erro: fn(String) -> ErroConfig,
) -> Result<usize, ErroConfig> {
    let numero: usize = texto.parse().map_err(|_| erro(texto.to_owned()))?;
    if (1..=maximo).contains(&numero) {
        Ok(numero)
    } else {
        Err(erro(texto.to_owned()))
    }
}

pub fn parse(args: &[String]) -> Result<Config, ErroConfig> {
    let mut config = Config::default();
    let mut caminho: Option<String> = None;
    let mut arquivo = false;
    let mut indice = 0;

    while indice < args.len() {
        match args[indice].as_str() {
            "--modo" => {
                let valor = valor(args, indice, "--modo")?;
                match valor {
                    "memoria" => {
                        config.modo = Modo::Memoria;
                        arquivo = false;
                    }
                    "arquivo" => {
                        config.modo = Modo::Arquivo(String::new());
                        arquivo = true;
                    }
                    outro => return Err(ErroConfig::ModoInvalido(outro.to_owned())),
                }
                indice += 2;
            }
            "--caminho" => {
                caminho = Some(valor(args, indice, "--caminho")?.to_owned());
                indice += 2;
            }
            "--prefixo" => {
                let prefixo = valor(args, indice, "--prefixo")?;
                if !prefixo_valido(prefixo) {
                    return Err(ErroConfig::PrefixoInvalido(prefixo.to_owned()));
                }
                config.prefixo_padrao = prefixo.to_owned();
                indice += 2;
            }
            "--shards" => {
                let texto = valor(args, indice, "--shards")?;
                config.shards = parse_numero(texto, MAX_SHARDS, ErroConfig::ShardsInvalido)?;
                indice += 2;
            }
            "--capacidade" => {
                let texto = valor(args, indice, "--capacidade")?;
                config.capacidade =
                    parse_numero(texto, MAX_CAPACIDADE, ErroConfig::CapacidadeInvalida)?;
                indice += 2;
            }
            "--verboso" => {
                config.verboso = true;
                indice += 1;
            }
            "--mmap" => {
                config.usar_mmap = true;
                indice += 1;
            }
            "--perfil" => {
                let texto = valor(args, indice, "--perfil")?;
                config.perfil_wal = PerfilWal::parse(texto)
                    .ok_or_else(|| ErroConfig::PerfilInvalido(texto.to_owned()))?;
                indice += 2;
            }
            desconhecido => {
                return Err(ErroConfig::ArgumentoDesconhecido(desconhecido.to_owned()));
            }
        }
    }

    if arquivo {
        let caminho = caminho.ok_or(ErroConfig::CaminhoObrigatorio)?;
        if caminho.trim().is_empty() {
            return Err(ErroConfig::ValorAusente("--caminho"));
        }
        config.modo = Modo::Arquivo(caminho);
    } else if caminho.is_some() {
        return Err(ErroConfig::CaminhoSemModo);
    }

    Ok(config)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn args(lista: &[&str]) -> Vec<String> {
        lista.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn padrao_e_memoria() {
        assert_eq!(parse(&[]).expect("padrao"), Config::default());
        assert_eq!(Config::default().shards, 8);
        assert_eq!(Config::default().capacidade, 64);
        assert!(!Config::default().usar_mmap);
    }

    #[test]
    fn aceita_flag_mmap() {
        let config = parse(&args(&["--mmap"])).expect("mmap");
        assert!(config.usar_mmap);
        assert_eq!(config.modo, Modo::Memoria);
    }

    #[test]
    fn aceita_arquivo_com_caminho_e_prefixo() {
        let config = parse(&args(&[
            "--modo",
            "arquivo",
            "--caminho",
            "/tmp/armazem.wal",
            "--prefixo",
            "prod_",
            "--shards",
            "4",
            "--capacidade",
            "16",
            "--verboso",
        ]))
        .expect("config valida");
        assert_eq!(config.modo, Modo::Arquivo("/tmp/armazem.wal".to_owned()));
        assert_eq!(config.prefixo_padrao, "prod_");
        assert!(config.verboso);
        assert_eq!(config.shards, 4);
        assert_eq!(config.capacidade, 16);
    }

    #[test]
    fn rejeita_combinacoes_invalidas() {
        assert_eq!(
            parse(&args(&["--modo", "arquivo"])),
            Err(ErroConfig::CaminhoObrigatorio)
        );
        assert_eq!(
            parse(&args(&["--caminho", "/tmp/x"])),
            Err(ErroConfig::CaminhoSemModo)
        );
        assert_eq!(
            parse(&args(&["--prefixo", "com espaco"])),
            Err(ErroConfig::PrefixoInvalido("com espaco".to_owned()))
        );
        assert_eq!(
            parse(&args(&["--workers", "4"])),
            Err(ErroConfig::ArgumentoDesconhecido("--workers".to_owned()))
        );
    }

    #[test]
    fn rejeita_shards_e_capacidade_invalidos() {
        assert_eq!(
            parse(&args(&["--shards", "0"])),
            Err(ErroConfig::ShardsInvalido("0".to_owned()))
        );
        assert_eq!(
            parse(&args(&["--shards", "65"])),
            Err(ErroConfig::ShardsInvalido("65".to_owned()))
        );
        assert_eq!(
            parse(&args(&["--shards", "muitos"])),
            Err(ErroConfig::ShardsInvalido("muitos".to_owned()))
        );
        assert_eq!(
            parse(&args(&["--capacidade", "0"])),
            Err(ErroConfig::CapacidadeInvalida("0".to_owned()))
        );
        assert_eq!(
            parse(&args(&["--capacidade", "1025"])),
            Err(ErroConfig::CapacidadeInvalida("1025".to_owned()))
        );
        assert_eq!(
            parse(&args(&["--capacidade", "muitos"])),
            Err(ErroConfig::CapacidadeInvalida("muitos".to_owned()))
        );
    }
}
