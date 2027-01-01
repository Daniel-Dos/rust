//! Composition root da CLI: configuração, adapter, ator de importação e
//! comandos se encontram aqui.
//!
//! Os comandos são lidos do stdin, um por linha, para que um teste ou uma
//! demonstração reproduza a mesma sequência sem depender de rede ou banco.

mod config;

use std::io::{self, BufRead};
use std::process::ExitCode;
use std::sync::Arc;

use armazem_core::{Armazem, Chave, ErroArmazem, Metricas, Resultado, Valor};
use armazem_import::Importador;
use armazem_persist::{Fsync, Persistente};
use armazem_store::ArmazemSharded;
use config::{Config, Modo, parse};

struct Aplicacao {
    armazem: Arc<dyn Armazem>,
    metricas: Metricas,
    importador: Importador,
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
    fn nova(
        armazem: Arc<dyn Armazem>,
        metricas: Metricas,
        importador: Importador,
        config: Config,
    ) -> Self {
        Self {
            armazem,
            metricas,
            importador,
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
            ErroArmazem::Configuracao(detalhe) => format!("configuração inválida: {detalhe}"),
            ErroArmazem::Sobrecarga => "fila de importação cheia; tente novamente".to_owned(),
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
            ["metricas"] => {
                let snapshot = self.metricas.snapshot();
                Ok(format!(
                    "ok: shards={} capacidade={} insercoes={} leituras={} remocoes={} erros={} importados={}",
                    self.config.shards,
                    self.config.capacidade,
                    snapshot.insercoes,
                    snapshot.leituras,
                    snapshot.remocoes,
                    snapshot.erros,
                    snapshot.importados
                ))
            }
            ["inserir", chave, valor] => (|| -> Resultado<String> {
                let chave = Chave::nova(*chave)?;
                let bytes = valor.as_bytes().to_vec();
                let tamanho = bytes.len();
                self.armazem.inserir(chave.clone(), Valor::novo(bytes)?)?;
                Ok(format!("ok: inserido {chave} ({tamanho} bytes)"))
            })(),
            ["importar", chave, valor] => (|| -> Resultado<String> {
                let chave = Chave::nova(*chave)?;
                let bytes = valor.as_bytes().to_vec();
                let tamanho = bytes.len();
                let valor = Valor::novo(bytes)?;
                self.importador.importar(chave.clone(), valor)?;
                Ok(format!("ok: importado {chave} ({tamanho} bytes)"))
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
            ["verificar"] => match &self.config.modo {
                Modo::Memoria => Ok("ok: modo memoria nao possui WAL".to_owned()),
                Modo::Arquivo(caminho) => (|| -> Resultado<String> {
                    let relatorio = if self.config.usar_mmap {
                        Persistente::verificar_com_mmap(caminho)
                    } else {
                        Persistente::verificar(caminho)
                    }
                    .map_err(|erro| ErroArmazem::FalhaInterna(erro.to_string()))?;
                    Ok(format!(
                        "ok: lsn={} registros={} segmentos={} snapshot={} cauda_truncada={}",
                        relatorio.ultimo_lsn,
                        relatorio.registros,
                        relatorio.segmentos,
                        relatorio.tem_snapshot,
                        relatorio.cauda_truncada
                    ))
                })(),
            },
            _ => {
                self.erros += 1;
                return Err(
                    "uso: inserir <chave> <valor> | importar <chave> <valor> | obter <chave> | remover <chave> | listar [prefixo] | metricas | saude | verificar | encerrar"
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

    /// Fecha a fila de importação e espera o worker drenar o que foi enfileirado.
    fn finalizar(&mut self) {
        if let Err(erro) = self.importador.encerrar() {
            self.erros += 1;
            println!("erro: {}", Self::erro_dominio(erro));
        }
    }
}

type Componentes = (Arc<dyn Armazem>, Metricas, Importador);

fn construir(config: &Config) -> std::result::Result<Componentes, String> {
    match &config.modo {
        Modo::Memoria => {
            let store = ArmazemSharded::novo(config.shards).map_err(|erro| erro.to_string())?;
            let metricas = store.metricas();
            let armazem: Arc<dyn Armazem> = Arc::new(store);
            let importador =
                Importador::novo(Arc::clone(&armazem), config.capacidade, metricas.clone())
                    .map_err(|erro| erro.to_string())?;
            Ok((armazem, metricas, importador))
        }
        Modo::Arquivo(caminho) => {
            let persistente =
                Persistente::abrir(caminho, config.shards, Fsync::Sempre).map_err(|erro| {
                    erro.to_string()
                })?;
            let metricas = persistente.metricas();
            let armazem: Arc<dyn Armazem> = Arc::new(persistente);
            let importador =
                Importador::novo(Arc::clone(&armazem), config.capacidade, metricas.clone())
                    .map_err(|erro| erro.to_string())?;
            Ok((armazem, metricas, importador))
        }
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

    let (armazem, metricas, importador) = match construir(&config) {
        Ok(componentes) => componentes,
        Err(erro) => {
            println!("erro de composição: {erro}");
            return ExitCode::from(2);
        }
    };

    let modo = match &config.modo {
        Modo::Memoria => "memoria".to_owned(),
        Modo::Arquivo(caminho) => format!("arquivo:{caminho}"),
    };
    let mut aplicacao = Aplicacao::nova(armazem, metricas, importador, config);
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

    aplicacao.finalizar();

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

    fn app(config: Config) -> Aplicacao {
        let (armazem, metricas, importador) = construir(&config).expect("componentes");
        Aplicacao::nova(armazem, metricas, importador, config)
    }

    fn continuar(resposta: Resposta) -> String {
        match resposta {
            Resposta::Continuar(mensagem) => mensagem,
            Resposta::Encerrar(mensagem) => panic!("encerrou sem esperar: {mensagem}"),
        }
    }

    #[test]
    fn fluxo_completo_de_comandos() {
        let mut app = app(Config::default());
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
        app.finalizar();
    }

    #[test]
    fn importar_pela_fila_e_contar_metricas() {
        let mut config = Config::default();
        config.shards = 4;
        config.capacidade = 2;
        let mut app = app(config);

        assert_eq!(
            continuar(app.executar("importar sku-3 xyz").expect("importar")),
            "ok: importado sku-3 (3 bytes)"
        );
        assert_eq!(
            continuar(app.executar("obter sku-3").expect("obter")),
            "ok: sku-3=xyz"
        );
        assert_eq!(
            continuar(app.executar("metricas").expect("metricas")),
            "ok: shards=4 capacidade=2 insercoes=1 leituras=1 remocoes=0 erros=0 importados=1"
        );
        app.finalizar();
        assert_eq!(app.erros, 0);
    }

    #[test]
    fn metricas_contam_erro_do_adapter() {
        let mut app = app(Config::default());
        let erro = app.executar("obter sku-9").expect_err("ausente");
        assert_eq!(erro, "chave não encontrada: sku-9");
        assert_eq!(app.erros, 1);
        let metricas = continuar(app.executar("metricas").expect("metricas"));
        assert_eq!(
            metricas,
            "ok: shards=8 capacidade=64 insercoes=0 leituras=1 remocoes=0 erros=1 importados=0"
        );
        app.finalizar();
    }

    #[test]
    fn erro_de_dominio_conta_e_nao_derruba_o_servico() {
        let mut app = app(Config::default());
        let erro = app.executar("obter sku-9").expect_err("ausente");
        assert_eq!(erro, "chave não encontrada: sku-9");
        assert_eq!(app.erros, 1);
        assert!(app.pronto());
        assert_eq!(
            continuar(app.executar("saude").expect("saude")),
            "ok: pronto=true operações=2 erros=1"
        );
        app.finalizar();
    }

    #[test]
    fn modo_arquivo_persiste_entre_execucoes() {
        let dir = std::env::temp_dir().join(format!("armazem-cli-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let caminho = dir.to_string_lossy().to_string();
        let config = Config {
            modo: Modo::Arquivo(caminho),
            ..Config::default()
        };
        {
            let mut app = app(config.clone());
            continuar(app.executar("inserir sku-1 abc").expect("inserir"));
            app.finalizar();
        }
        {
            let mut app = app(config);
            assert_eq!(
                continuar(app.executar("obter sku-1").expect("obter")),
                "ok: sku-1=abc"
            );
            let verificado = continuar(app.executar("verificar").expect("verificar"));
            assert!(verificado.contains("registros=1"), "{verificado}");
            app.finalizar();
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn modo_arquivo_verifica_com_mmap() {
        let dir = std::env::temp_dir().join(format!("armazem-cli-mmap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let caminho = dir.to_string_lossy().to_string();
        let config = Config {
            modo: Modo::Arquivo(caminho),
            usar_mmap: true,
            ..Config::default()
        };
        {
            let mut app = app(config.clone());
            continuar(app.executar("inserir sku-1 abc").expect("inserir"));
            app.finalizar();
        }
        {
            let mut app = app(config);
            let verificado = continuar(app.executar("verificar").expect("verificar"));
            assert!(verificado.contains("registros=1"), "{verificado}");
            assert!(verificado.contains("snapshot=false"), "{verificado}");
            app.finalizar();
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn encerrar_bloqueia_novos_comandos() {
        let mut app = app(Config::default());
        let resposta = app.executar("encerrar").expect("encerrar");
        assert_eq!(
            resposta,
            Resposta::Encerrar("encerrando: 0 operações, 0 erros".to_owned())
        );
        assert!(!app.pronto());
        let erro = app.executar("listar").expect_err("servico encerrado");
        assert!(erro.contains("serviço encerrado"));
        assert_eq!(app.erros, 1);
        app.finalizar();
    }
}
