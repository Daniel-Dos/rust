---
sidebar_position: 5
sidebar_label: 5. Operação e arquitetura
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Operação como requisito de arquitetura

## Objetivo

- tratar configuração validada, saúde e encerramento como partes do desenho;
- separar erro de configuração, erro de uso e erro de domínio na borda;
- explicar a diferença entre liveness, readiness e estado de encerramento;
- planejar sinais e observabilidade antes de precisar depurar produção;
- registrar decisões arquiteturais em ADRs pequenas e verificáveis.

<LessonFigure
    name="lab"
    alt="Ferris de jaleco ao lado de um painel com indicadores de pronto, encerrando e operações, representando operação observável."
    caption="Um sistema que não diz se está pronto, nem encerra limpo, ainda não está pronto para operar."
    size="small"
    align="right"
/>

Em código de exemplo é comum ler variáveis de ambiente espalhadas ou chamar
`expect` em qualquer lugar. Em produção, cada uma dessas escolhas vira um
incidente: configuração inválida só aparece no primeiro pedido, shutdown no
meio de uma escrita deixa estado inconsistente, e o log diz apenas “erro”
quando deveria dizer qual operação falhou. Operação é requisito de arquitetura:
ela define o que a composição precisa expor e o que cada camada precisa
garantir.

## Configuração validada uma vez

A CLI do `armazem` aceita `--modo memoria`, `--modo arquivo --caminho
<arquivo>`, `--prefixo <texto>` e `--verboso`. Em vez de espalhar `env::args()`
pelas camadas, o `main` converte argumentos em `Config` e só depois constrói o
adapter:

```rust showLineNumbers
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
```

Configuração inválida vira `ErroConfig` com mensagem acionável, antes de
qualquer efeito colateral. O modo `arquivo` existe no tipo desde já, mas a
composição devolve um erro explícito (“chega no Módulo 05”) em vez de fingir
que persistência existe. Esse é um exemplo de **fronteira honesta**: o contrato
mostra o caminho futuro, o comportamento atual não mente.

## Saúde, prontidão e shutdown

Três sinais respondem a perguntas diferentes e não devem ser confundidos:

| Sinal | Pergunta que responde | No `armazem` |
| --- | --- | --- |
| liveness | o processo está vivo ou travado? | enquanto o processo responde; não depende de dependência externa |
| readiness | pode receber tráfego agora? | `pronto=true` antes do encerramento; `false` durante drenagem |
| shutdown | está encerrando e liberando recursos? | após `encerrar`, rejeita comandos, imprime contadores e sai com código adequado |

```mermaid
stateDiagram-v2
    accTitle: Ciclo de vida de operação do armazem-cli
    accDescr: O serviço inicia, valida configuração e fica pronto; durante o processamento aceita comandos; ao receber encerrar ou fim de entrada entra em drenagem, recusa novos comandos, informa contadores e termina.
    [*] --> Iniciando
    Iniciando --> Pronto: config e adapter validos
    Iniciando --> FalhaConfig: argumento ou composicao invalida
    Pronto --> Processando: comando recebido
    Processando --> Pronto: resposta emitida
    Pronto --> Drenando: encerrar ou EOF
    Drenando --> Encerrado: contadores e shutdown
    FalhaConfig --> [*]
    Encerrado --> [*]
```

O `armazem-cli` de referência lê comandos do stdin, o que permite reproduzir o
ciclo inteiro sem servidor: `inserir`, `obter`, `remover`, `listar`, `saude` e
`encerrar`. Em um serviço HTTP, os mesmos estados viram `/health/live`,
`/health/ready` e o tratamento de `SIGTERM`/`SIGINT` com timeout para drenar
conexões; o Módulo 10 do básico e os módulos de observabilidade mostram a
ligação.

## Erros por tipo e códigos de saída

Uma borda saudável distingue:

- **erro de configuração/composição:** o processo não deveria iniciar; sai
  com código 2 e mensagem sem stack trace;
- **erro de uso:** comando desconhecido ou argumento faltando; a CLI explica a
  sintaxe, conta o erro e continua (ou encerra, conforme política);
- **erro de domínio:** chave inválida, chave não encontrada, valor grande
  demais; vira mensagem objetiva, sem detalhes internos de lock ou caminho;
- **falha interna:** lock envenenado, I/O; registra contexto no log e devolve
  erro genérico na borda.

O exemplo abaixo valida configuração, atende requisições, verifica prontidão e
encerra. Rode com:

<InteractiveCodeSnippet
    src="code/mod19/config-operacao.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
config: modo=Memoria shards=8 capacidade=64
pronto=true
log: requisicao=GET sku-1 total=1
requisicao: Ok("aceita")
shutdown: encerrado=true requisicoes=1
pronto apos shutdown=false
requisicao pos-shutdown: Err("servico encerrado")
config invalida: shards deve estar entre 1 e 64 (recebido 100)
```

## Observabilidade nasce do contrato

Antes de adicionar OpenTelemetry ou Prometheus, o código precisa oferecer
pontos de observação estáveis:

- contadores de requisições, erros e bytes por operação, atualizados sem
  segurar lock durante log;
- logs estruturados com operação, chave (com cuidado com PII) e resultado; nunca
  com segredo ou valor inteiro de um registro sensível;
- estado de saúde e prontidão consultável;
- `tracing`/spans nas fronteiras (CLI, HTTP, worker) com um identificador de
  requisição propagado.

No Módulo 01, `--verboso` e `saude` são a versão mínima disso. Os módulos de
sistemas distribuídos e observabilidade trocam a impressão por exportadores e
correlação de contexto sem mudar a arquitetura das camadas.

## ADRs: decisão registrada, não documentação decorativa

Architecture Decision Record (ADR) é um arquivo curto que guarda contexto,
decisão e consequência. Exemplo para este módulo:

```text showLineNumbers
ADR 0001: domínio e porta em armazem-core; adapter em armazem-store
Contexto: o armazém precisará trocar memória por WAL/mmap sem alterar CLI e casos de uso.
Decisão: armazem-core define Chave, Valor, ErroArmazem e trait Armazem: Send + Sync;
armazem-store implementa a porta; armazem-cli é o composition root.
Consequências: domínio testável sem I/O; mais uma crate na compilação;
adapters futuros precisam cumprir o contrato e os testes de armazem-store.
```

Uma boa ADR responde “o que nos obrigou a decidir agora?” e “o que fica mais
difícil depois?”. Ela não repete o código; aponta para o código e para os
testes que sustentam a decisão.

## Erros comuns

| Erro | Sintoma em produção | Correção |
| --- | --- | --- |
| ler env/args dentro de funções de domínio | testes precisam mexer em ambiente global | parse e validação na borda; domínio recebe valores |
| `expect` em handler ou no loop principal | um caso inválido derruba o processo | devolva `Result` e defina política de saída |
| aceitar comandos depois de iniciar shutdown | escritas concorrentes com drenagem | estado `encerrada` atômico/bloqueado e recusa explícita |
| logar segredo ou payload completo | vazamento de dados e ruído | campos estruturados, redação e amostragem |
| health check que consulta banco em toda liveness | falha externa marca processo saudável como morto | liveness local; readiness verifica dependências |
| ADR gigante e desatualizada | ninguém lê | contexto curto, decisão, consequências e data; atualize por nova ADR |

## Resumo

- Configuração é validada na borda e vira tipo; camadas internas não leem
  ambiente.
- Liveness, readiness e shutdown são estados distintos e observáveis.
- Erros de configuração, uso, domínio e falha interna têm tratamentos e códigos
  diferentes.
- Contadores, logs estruturados e saúde preparam a observabilidade completa.
- ADRs registram o porquê das fronteiras e facilitam evolução sem arqueologia.

<LessonComplete
    moduleId="rust-advanced-module-1"
    lessonId="5-operacao-arquitetura"
/>

Agora você tem o desenho completo. No
[laboratório](./6-laboratorio.md), ele vira o workspace `armazem` em quatro
etapas cumulativas.
