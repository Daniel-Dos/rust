//! Composition root da CLI: configuração, serviço de aplicação, observabilidade
//! e comandos se encontram aqui.
//!
//! Os comandos são lidos do stdin, um por linha, para que um teste ou uma
//! demonstração reproduza a mesma sequência sem depender de rede ou banco.

mod config;

use std::io::{self, BufRead};
use std::process::ExitCode;

use armazem_core::{Chave, ErroArmazem, Resultado, Valor};
use armazem_persist::{PerfilWal, Persistente};
use armazem_service::{ConfigServico, ModoArmazenamento, Servico};
use config::{Config, Modo, parse};

struct Aplicacao {
    servico: Servico,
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
    fn nova(servico: Servico, config: Config) -> Self {
        Self {
            servico,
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
            ErroArmazem::Indisponivel(detalhe) => format!("serviço indisponível: {detalhe}"),
            ErroArmazem::SomenteLeitura => "serviço em modo somente leitura".to_owned(),
            ErroArmazem::Drenando => "serviço em drenagem".to_owned(),
            ErroArmazem::Encerrado => "serviço encerrado".to_owned(),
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
            self.servico.drenar();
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
            ["pronto"] => Ok(self.servico.formatar_saude()),
            ["metricas"] => {
                let snapshot = self.servico.metricas_snapshot();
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
            ["prometheus"] => Ok(self.servico.metricas_prometheus()),
            ["auditar", ator, acao, recurso] => {
                self.servico.registrar_auditoria(ator, acao, recurso, "ok");
                Ok("ok: auditoria registrada".to_owned())
            }
            ["somente-leitura"] => {
                self.servico.degradar_somente_leitura();
                self.servico
                    .registrar_auditoria("cli", "degradar", "modo:somente_leitura", "ok");
                Ok("ok: modo=somente_leitura".to_owned())
            }
            ["normal"] => {
                self.servico.normalizar();
                self.servico
                    .registrar_auditoria("cli", "normalizar", "modo:normal", "ok");
                Ok("ok: modo=normal".to_owned())
            }
            ["flags"] => {
                let (ativa, origem) = self.servico.flag_decisao("cli");
                Ok(format!("ok: ativa={ativa} origem={origem}"))
            }
            ["caos", "iniciar"] => {
                self.servico
                    .iniciar_caos(armazem_service::cenario_caos_padrao(), 42);
                self.servico
                    .registrar_auditoria("cli", "caos_iniciar", "caos_protocolo", "ok");
                Ok("ok: caos iniciado".to_owned())
            }
            ["caos", "parar"] => (|| -> Resultado<String> {
                let resultado = self
                    .servico
                    .finalizar_caos()
                    .map_err(|erro| ErroArmazem::FalhaInterna(erro.to_string()))?;
                self.servico
                    .registrar_auditoria("cli", "caos_parar", resultado.nome, "ok");
                Ok(format!(
                    "ok: caos nome={} requisicoes={} erros={} p95_ms={} disponibilidade={:.3} burn_rate={:.2} acao={}",
                    resultado.nome,
                    resultado.requisicoes,
                    resultado.erros,
                    resultado.p95_ms,
                    resultado.disponibilidade,
                    resultado.burn_rate,
                    resultado.acao
                ))
            })(),
            ["inserir", chave, valor] => (|| -> Resultado<String> {
                let chave = Chave::nova(*chave)?;
                let bytes = valor.as_bytes().to_vec();
                let tamanho = bytes.len();
                self.servico.inserir(chave.clone(), Valor::novo(bytes)?)?;
                Ok(format!("ok: inserido {chave} ({tamanho} bytes)"))
            })(),
            ["importar", chave, valor] => (|| -> Resultado<String> {
                let chave = Chave::nova(*chave)?;
                let bytes = valor.as_bytes().to_vec();
                let tamanho = bytes.len();
                self.servico.importar(chave.clone(), Valor::novo(bytes)?)?;
                Ok(format!("ok: importado {chave} ({tamanho} bytes)"))
            })(),
            ["obter", chave] => (|| -> Resultado<String> {
                let chave = Chave::nova(*chave)?;
                let valor = self.servico.obter(&chave)?;
                Ok(format!(
                    "ok: {}={}",
                    chave,
                    String::from_utf8_lossy(valor.as_slice())
                ))
            })(),
            ["remover", chave] => (|| -> Resultado<String> {
                let chave = Chave::nova(*chave)?;
                let valor = self.servico.remover(&chave)?;
                Ok(format!("ok: removido {chave} ({} bytes)", valor.len()))
            })(),
            ["listar"] => (|| -> Resultado<String> {
                let chaves = self.servico.listar(&self.config.prefixo_padrao)?;
                let nomes: Vec<&str> = chaves.iter().map(Chave::as_str).collect();
                Ok(format!("ok: [{}]", nomes.join(", ")))
            })(),
            ["listar", prefixo] => (|| -> Resultado<String> {
                let chaves = self.servico.listar(prefixo)?;
                let nomes: Vec<&str> = chaves.iter().map(Chave::as_str).collect();
                Ok(format!("ok: [{}]", nomes.join(", ")))
            })(),
            ["verificar"] => match &self.config.modo {
                Modo::Memoria => Ok("ok: modo memoria nao possui WAL".to_owned()),
                Modo::Arquivo(caminho) => (|| -> Resultado<String> {
                    let relatorio = match (self.config.usar_mmap, self.config.perfil_wal) {
                        (true, PerfilWal::Baseline) => Persistente::verificar_com_mmap(caminho),
                        (true, PerfilWal::Rapido) => {
                            Persistente::verificar_com_mmap_com_perfil(caminho, PerfilWal::Rapido)
                        }
                        (false, perfil) => Persistente::verificar_com_perfil(caminho, perfil),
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
                    "uso: inserir <chave> <valor> | importar <chave> <valor> | obter <chave> | remover <chave> | listar [prefixo] | metricas | prometheus | saude | pronto | auditar <ator> <acao> <recurso> | somente-leitura | normal | flags | caos iniciar | caos parar | verificar | encerrar"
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

    /// Fecha a fila de importação, drena o serviço e registra o encerramento.
    fn finalizar(&mut self) {
        if let Err(erro) = self.servico.encerrar() {
            self.erros += 1;
            println!("erro: {}", Self::erro_dominio(erro));
        }
    }
}

fn construir(config: &Config) -> std::result::Result<Servico, String> {
    let modo = match &config.modo {
        Modo::Memoria => ModoArmazenamento::Memoria,
        Modo::Arquivo(caminho) => ModoArmazenamento::Arquivo(caminho.clone()),
    };
    let config_servico = ConfigServico {
        modo,
        shards: config.shards,
        capacidade_importacao: config.capacidade,
        fsync: armazem_persist::Fsync::Sempre,
        perfil_wal: config.perfil_wal,
        usar_mmap: config.usar_mmap,
        capacidade_requisicoes: 1024,
    };
    Servico::abrir(config_servico).map_err(|erro| erro.to_string())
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

    let servico = match construir(&config) {
        Ok(servico) => servico,
        Err(erro) => {
            println!("erro de composição: {erro}");
            return ExitCode::from(2);
        }
    };

    let modo = match &config.modo {
        Modo::Memoria => "memoria".to_owned(),
        Modo::Arquivo(caminho) => format!("arquivo:{caminho}"),
    };
    let mut aplicacao = Aplicacao::nova(servico, config);
    println!(
        "pronto=true modo={} prefixo={} perfil={}",
        modo,
        aplicacao.config.prefixo_padrao,
        aplicacao.config.perfil_wal.nome()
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
        let servico = construir(&config).expect("serviço");
        Aplicacao::nova(servico, config)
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
        let config = Config {
            shards: 4,
            capacidade: 2,
            ..Config::default()
        };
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
    fn observabilidade_e_comandos_administrativos() {
        let mut app = app(Config::default());
        continuar(app.executar("inserir sku-1 abc").expect("inserir"));
        let prometheus = continuar(app.executar("prometheus").expect("prometheus"));
        assert!(prometheus.contains("http_requisicoes_total 1"));
        let pronto = continuar(app.executar("pronto").expect("pronto"));
        assert!(pronto.contains("readiness=true"));
        assert!(
            continuar(app.executar("somente-leitura").expect("modo")).contains("somente_leitura")
        );
        let erro = app
            .executar("inserir sku-2 xyz")
            .expect_err("somente leitura");
        assert!(erro.contains("somente leitura"));
        continuar(app.executar("normal").expect("normal"));
        continuar(app.executar("auditar cli teste recurso").expect("auditar"));
        assert!(!app.servico.auditoria().is_empty());
        assert!(!app.servico.logs().is_empty());
        assert!(!app.servico.spans().is_empty());
        app.finalizar();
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
