//! Composition root da CLI: configuração, adapter e comandos se encontram aqui.
//!
//! Os comandos são lidos do stdin, um por linha, para que um teste ou uma
//! demonstração reproduza a mesma sequência sem depender de rede ou banco.

mod config;

use std::io::{self, BufRead};
use std::process::ExitCode;

use armazem_core::{Armazem, Chave, ErroArmazem, Resultado, Valor};
use armazem_store::Memoria;
use config::{Config, Modo, parse};

struct Aplicacao {
    armazem: Box<dyn Armazem>,
    config: Config,
    encerrada: bool,
    operacoes: usize,
    erros: usize,
}

#[derive(Debug, PartialEq, Eq)]
enum Resposta {
    Continuar(String),
    Encerrar(String),
}

impl Aplicacao {
    fn nova(armazem: Box<dyn Armazem>, config: Config) -> Self {
        Self {
            armazem,
            config,
            encerrada: false,
            operacoes: 0,
            erros: 0,
        }
    }

    fn pronto(&self) -> bool {
        !self.encerrada
    }

    fn erro_dominio(erro: ErroArmazem) -> String {
        match erro {
            ErroArmazem::Chave(erro) => erro.to_string(),
            ErroArmazem::Valor(erro) => erro.to_string(),
            ErroArmazem::NaoEncontrado(chave) => format!("chave não encontrada: {chave}"),
            ErroArmazem::FalhaInterna(detalhe) => format!("falha interna: {detalhe}"),
            _ => "erro desconhecido do armazém".to_owned(),
        }
    }

    fn executar(&mut self, linha: &str) -> std::result::Result<Resposta, String> {
        let tokens: Vec<&str> = linha.split_whitespace().collect();
        let Some(comando) = tokens.first().copied() else {
            return Ok(Resposta::Continuar(String::new()));
        };

        if self.encerrada {
            self.erros += 1;
            return Err("serviço encerrado: nenhum comando é aceito".to_owned());
        }

        if comando == "encerrar" {
            self.encerrada = true;
            return Ok(Resposta::Encerrar(format!(
                "encerrando: {} operações, {} erros",
                self.operacoes, self.erros
            )));
        }

        self.operacoes += 1;
        let resultado = match tokens.as_slice() {
            ["saude"] => Ok(format!(
                "ok: pronto={} operações={} erros={}",
                self.pronto(),
                self.operacoes,
                self.erros
            )),
            ["inserir", chave, valor] => (|| -> Resultado<String> {
                let chave = Chave::nova(*chave)?;
                let bytes = valor.as_bytes().to_vec();
                let tamanho = bytes.len();
                self.armazem.inserir(chave.clone(), Valor::novo(bytes)?)?;
                Ok(format!("ok: inserido {chave} ({tamanho} bytes)"))
            })(),
            ["obter", chave] => (|| -> Resultado<String> {
                let chave = Chave::nova(*chave)?;
                let valor = self.armazem.obter(&chave)?;
                Ok(format!(
                    "ok: {}={}",
                    chave,
                    String::from_utf8_lossy(valor.as_slice())
                ))
            })(),
            ["remover", chave] => (|| -> Resultado<String> {
                let chave = Chave::nova(*chave)?;
                let valor = self.armazem.remover(&chave)?;
                Ok(format!("ok: removido {chave} ({} bytes)", valor.len()))
            })(),
            ["listar"] => (|| -> Resultado<String> {
                let chaves = self.armazem.listar(&self.config.prefixo_padrao)?;
                let nomes: Vec<&str> = chaves.iter().map(Chave::as_str).collect();
                Ok(format!("ok: [{}]", nomes.join(", ")))
            })(),
            ["listar", prefixo] => (|| -> Resultado<String> {
                let chaves = self.armazem.listar(prefixo)?;
                let nomes: Vec<&str> = chaves.iter().map(Chave::as_str).collect();
                Ok(format!("ok: [{}]", nomes.join(", ")))
            })(),
            _ => {
                self.erros += 1;
                return Err(
                    "uso: inserir <chave> <valor> | obter <chave> | remover <chave> | listar [prefixo] | saude | encerrar"
                        .to_owned(),
                );
            }
        };

        match resultado {
            Ok(mensagem) => Ok(Resposta::Continuar(mensagem)),
            Err(erro) => {
                self.erros += 1;
                Err(Self::erro_dominio(erro))
            }
        }
    }
}

fn construir(config: &Config) -> std::result::Result<Box<dyn Armazem>, String> {
    match &config.modo {
        Modo::Memoria => Ok(Box::new(Memoria::nova())),
        Modo::Arquivo(caminho) => Err(format!(
            "modo arquivo ainda não está disponível ({caminho}); use --modo memoria"
        )),
    }
}

fn executar_cli() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let config = match parse(&args) {
        Ok(config) => config,
        Err(erro) => {
            println!("erro de configuração: {erro}");
            return ExitCode::from(2);
        }
    };

    let armazem = match construir(&config) {
        Ok(armazem) => armazem,
        Err(erro) => {
            println!("erro de composição: {erro}");
            return ExitCode::from(2);
        }
    };

    let modo = match &config.modo {
        Modo::Memoria => "memoria".to_owned(),
        Modo::Arquivo(caminho) => format!("arquivo:{caminho}"),
    };
    let mut aplicacao = Aplicacao::nova(armazem, config);
    println!(
        "pronto=true modo={} prefixo={}",
        modo, aplicacao.config.prefixo_padrao
    );

    let mut encerrou = false;
    for linha in io::stdin().lock().lines() {
        let Ok(linha) = linha else {
            println!("erro: falha ao ler a entrada");
            aplicacao.erros += 1;
            break;
        };
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        if aplicacao.config.verboso {
            println!("log: comando={linha}");
        }
        match aplicacao.executar(linha) {
            Ok(Resposta::Continuar(mensagem)) => {
                if !mensagem.is_empty() {
                    println!("{mensagem}");
                }
            }
            Ok(Resposta::Encerrar(mensagem)) => {
                println!("{mensagem}");
                encerrou = true;
                break;
            }
            Err(erro) => println!("erro: {erro}"),
        }
    }

    if !encerrou && !aplicacao.encerrada {
        aplicacao.encerrada = true;
        println!(
            "encerrando: {} operações, {} erros",
            aplicacao.operacoes, aplicacao.erros
        );
    }
    println!(
        "shutdown: encerrado=true operações={} erros={}",
        aplicacao.operacoes, aplicacao.erros
    );

    if aplicacao.erros > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    executar_cli()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn app() -> Aplicacao {
        Aplicacao::nova(Box::new(Memoria::nova()), Config::default())
    }

    fn continuar(resposta: Resposta) -> String {
        match resposta {
            Resposta::Continuar(mensagem) => mensagem,
            Resposta::Encerrar(mensagem) => panic!("encerrou sem esperar: {mensagem}"),
        }
    }

    #[test]
    fn fluxo_completo_de_comandos() {
        let mut app = app();
        assert_eq!(
            continuar(app.executar("inserir sku-1 abc").expect("inserir")),
            "ok: inserido sku-1 (3 bytes)"
        );
        assert_eq!(
            continuar(app.executar("obter sku-1").expect("obter")),
            "ok: sku-1=abc"
        );
        assert_eq!(
            continuar(app.executar("listar").expect("listar")),
            "ok: [sku-1]"
        );
        assert_eq!(
            continuar(app.executar("remover sku-1").expect("remover")),
            "ok: removido sku-1 (3 bytes)"
        );
        assert_eq!(
            continuar(app.executar("listar").expect("listar vazio")),
            "ok: []"
        );
        assert_eq!(app.operacoes, 5);
    }

    #[test]
    fn erro_de_dominio_conta_e_nao_derruba_o_servico() {
        let mut app = app();
        let erro = app.executar("obter sku-9").expect_err("ausente");
        assert_eq!(erro, "chave não encontrada: sku-9");
        assert_eq!(app.erros, 1);
        assert!(app.pronto());
        assert_eq!(
            continuar(app.executar("saude").expect("saude")),
            "ok: pronto=true operações=2 erros=1"
        );
    }

    #[test]
    fn encerrar_bloqueia_novos_comandos() {
        let mut app = app();
        let resposta = app.executar("encerrar").expect("encerrar");
        assert_eq!(resposta, Resposta::Encerrar("encerrando: 0 operações, 0 erros".to_owned()));
        assert!(!app.pronto());
        let erro = app.executar("listar").expect_err("servico encerrado");
        assert!(erro.contains("serviço encerrado"));
        assert_eq!(app.erros, 1);
    }
}
