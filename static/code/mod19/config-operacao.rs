//! Configuracao tipada e operacao como parte da arquitetura: validar cedo,
//! expor saude e encerrar de forma deterministica.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Modo {
    Memoria,
    Arquivo { caminho: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub modo: Modo,
    pub shards: usize,
    pub capacidade_fila: usize,
    pub verboso: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            modo: Modo::Memoria,
            shards: 4,
            capacidade_fila: 64,
            verboso: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroConfig {
    ArgumentoDesconhecido(String),
    ValorAusente(&'static str),
    ShardsInvalidos(usize),
    CapacidadeInvalida(usize),
    CaminhoObrigatorio,
    ValorInesperado(String),
}

impl fmt::Display for ErroConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArgumentoDesconhecido(arg) => write!(formatter, "argumento desconhecido: {arg}"),
            Self::ValorAusente(flag) => write!(formatter, "valor ausente para {flag}"),
            Self::ShardsInvalidos(valor) => {
                write!(formatter, "shards deve estar entre 1 e 64 (recebido {valor})")
            }
            Self::CapacidadeInvalida(valor) => {
                write!(formatter, "capacidade da fila deve ser >= 1 (recebido {valor})")
            }
            Self::CaminhoObrigatorio => {
                formatter.write_str("modo arquivo exige --caminho <arquivo>")
            }
            Self::ValorInesperado(valor) => write!(formatter, "valor invalido: {valor}"),
        }
    }
}

impl std::error::Error for ErroConfig {}

pub fn config_de_args(args: &[String]) -> Result<Config, ErroConfig> {
    let mut config = Config::default();
    let mut caminho: Option<String> = None;
    let mut indice = 0;

    while indice < args.len() {
        let flag = args[indice].as_str();
        let proximo = |indice: usize| -> Result<&str, ErroConfig> {
            args.get(indice + 1)
                .map(String::as_str)
                .ok_or(ErroConfig::ValorAusente(match flag {
                    "--modo" => "--modo",
                    "--caminho" => "--caminho",
                    _ => "--shards/--capacidade",
                }))
        };

        match flag {
            "--modo" => {
                config.modo = match proximo(indice)? {
                    "memoria" => Modo::Memoria,
                    "arquivo" => Modo::Arquivo {
                        caminho: String::new(),
                    },
                    outro => return Err(ErroConfig::ValorInesperado(outro.to_owned())),
                };
                indice += 2;
            }
            "--caminho" => {
                caminho = Some(proximo(indice)?.to_owned());
                indice += 2;
            }
            "--shards" => {
                let valor = proximo(indice)?
                    .parse::<usize>()
                    .map_err(|_| ErroConfig::ValorInesperado("shards nao numerico".to_owned()))?;
                if !(1..=64).contains(&valor) {
                    return Err(ErroConfig::ShardsInvalidos(valor));
                }
                config.shards = valor;
                indice += 2;
            }
            "--capacidade" => {
                let valor = proximo(indice)?.parse::<usize>().map_err(|_| {
                    ErroConfig::ValorInesperado("capacidade nao numerica".to_owned())
                })?;
                if valor == 0 {
                    return Err(ErroConfig::CapacidadeInvalida(valor));
                }
                config.capacidade_fila = valor;
                indice += 2;
            }
            "--verboso" => {
                config.verboso = true;
                indice += 1;
            }
            outro => return Err(ErroConfig::ArgumentoDesconhecido(outro.to_owned())),
        }
    }

    if let Modo::Arquivo { caminho: ref mut destino } = config.modo {
        let obrigatorio = caminho.ok_or(ErroConfig::CaminhoObrigatorio)?;
        *destino = obrigatorio;
    } else if caminho.is_some() {
        return Err(ErroConfig::ArgumentoDesconhecido(
            "--caminho sem --modo arquivo".to_owned(),
        ));
    }

    Ok(config)
}

#[derive(Debug)]
struct Operacao {
    config: Config,
    encerrada: bool,
    requisicoes: usize,
}

impl Operacao {
    fn nova(config: Config) -> Self {
        Self {
            config,
            encerrada: false,
            requisicoes: 0,
        }
    }

    fn atender(&mut self, requisicao: &str) -> Result<&'static str, &'static str> {
        if self.encerrada {
            return Err("servico encerrado");
        }
        self.requisicoes += 1;
        if self.config.verboso {
            println!("log: requisicao={requisicao} total={}", self.requisicoes);
        }
        Ok("aceita")
    }

    fn pronto(&self) -> bool {
        !self.encerrada
    }

    fn encerrar(&mut self) {
        self.encerrada = true;
        println!(
            "shutdown: encerrado=true requisicoes={}",
            self.requisicoes
        );
    }
}

fn main() {
    let args = vec!["--shards".to_owned(), "8".to_owned(), "--verboso".to_owned()];
    let config = config_de_args(&args).expect("configuracao valida");
    println!(
        "config: modo={:?} shards={} capacidade={}",
        config.modo, config.shards, config.capacidade_fila
    );

    let mut operacao = Operacao::nova(config);
    println!("pronto={}", operacao.pronto());
    println!("requisicao: {:?}", operacao.atender("GET sku-1"));
    operacao.encerrar();
    println!("pronto apos shutdown={}", operacao.pronto());
    println!("requisicao pos-shutdown: {:?}", operacao.atender("GET sku-2"));

    let invalida = vec![
        "--shards".to_owned(),
        "100".to_owned(),
        "--verboso".to_owned(),
    ];
    println!(
        "config invalida: {}",
        config_de_args(&invalida).expect_err("100 shards e invalido")
    );
}
