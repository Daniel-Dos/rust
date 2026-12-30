---
sidebar_position: 2
sidebar_label: 2. Testes de integração com infraestrutura real
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Testes de integração com infraestrutura real

## Objetivo

- decidir o que um fake esconde e quando é preciso testar contra o serviço real;
- isolar Postgres com schema próprio e Redis com prefixo de chave;
- colocar testes de integração atrás de uma feature para que `cargo test`
  continue rodando sem serviços externos;
- limpar apenas os dados criados pelo teste, sem `FLUSHDB` nem `TRUNCATE`
  global;
- preparar esses testes para rodar em CI com containers de serviço.

<LessonFigure
    name="seguranca"
    alt="Ferris ao lado de um banco Postgres e de um Redis, cada um dentro de uma caixa isolada com etiqueta de teste."
    caption="Infraestrutura real prova o que o mock esconde; isolamento evita que o teste vire problema de outro."
    size="small"
    align="right"
/>

Na aula 1, os fakes provaram a regra de negócio. Eles não prova que a query
funciona, que a constraint rejeita duplicata, que o TTL expira ou que a
serialização do cache bate com o banco. Para isso é preciso Postgres e Redis
reais.

O preço de usar serviços reais é lidar com estado compartilhado, lentidão e
falhas de infraestrutura. A resposta não é desistir do teste real, e sim
controlar o que o teste cria: cada execução usa um espaço próprio e apaga o que
usou.

## O que um mock esconde

| Fronteira | O que o fake esconde | Exemplo de falha real |
| --- | --- | --- |
| Postgres | sintaxe, tipos, constraint, transação, `RETURNING` | `INSERT` sem coluna obrigatória; conflito de chave única |
| Redis | TTL, `SET ... EX`, serialização, reconexão | chave sem expiração; JSON inválido no cache |
| Mensageria | ack, redelivery, ordem | mensagem perdida após reconexão |
| HTTP externo | status, timeout, TLS | serviço devolve `503` após 30 s |

A regra é simples: não simule a parte cuja semântica você está testando. Use
fake para o que é apenas entrada ou saída, e serviço real para a fronteira que
contém a regra que você quer provar.

## Feature gate para não quebrar o teste local

Testes de integração precisam de serviços de pé. Se eles rodarem sempre,
`cargo test` falha em uma máquina sem Docker e um desenvolvedor novo não
consegue começar. No `catalogo-api`, os testes de integração ficam atrás de uma
feature:

```toml showLineNumbers
[features]
integration = ["dep:sqlx", "dep:redis"]

[dependencies]
sqlx = { version = "0.9.1", default-features = false, features = [
    "runtime-tokio", "postgres",
], optional = true }
redis = { version = "1.8", features = [
    "tokio-comp", "connection-manager",
], optional = true }

[[test]]
name = "integracao-infra"
path = "tests/integracao-infra.rs"
required-features = ["integration"]
```

Com `required-features`, o alvo nem é compilado quando a feature está
desligada. O fluxo fica assim:

```bash showLineNumbers
# plano padrão: rápido, sem Docker, roda em qualquer máquina
cargo test

# integração: serviços sobem e `DATABASE_URL` e `REDIS_URL` apontam para eles
cargo test --features integration --test integracao-infra
```

O cuidado com feature gate é o inverso: no CI, vocês precisam lembrar de ligar
a feature. Se o job de integração rodar só `cargo test`, ele passa sem executar
nenhum teste de banco. O pipeline da aula 4 liga `--all-features` e sobe os
serviços de suporte.

## Isolamento no Postgres

Existem três estratégias comuns, cada uma com seu trade-off:

| Estratégia | Como funciona | Vantagem | Cuidado |
| --- | --- | --- | --- |
| Transação com rollback | abre uma transação por teste e faz `ROLLBACK` no fim | rápida e simples | não cobre DDL nem código que abre outra conexão ou faz commit |
| Schema por teste | cria um schema único, cria ou referencia tabelas nele | isola DDL e dados | precisa de DDL de fixture ou migrations já aplicadas |
| Dados com prefixo | insere registros com identificador único e apaga só eles | evita criar schema | polui a tabela e depende de limpeza |

O exemplo usa **schema por teste**. O nome combina o PID do processo com um
contador de nanossegundos, então duas execuções simultâneas ou repetidas não
colidem. Todas as queries referenciam o schema pelo nome qualificado, e não por
`search_path`, porque o pool pode usar conexões diferentes.

O DDL do schema é um fixture do teste. Em um projeto real, o schema de produção
vem das migrations versionadas e o banco de teste já recebe esse schema. O que
o teste de integração precisa garantir é que ele não mexe no schema de outro
teste nem em dados reais.

:::info[Atenção ao SQL dinâmico no `sqlx` 0.9]
O `sqlx` 0.9 recusa uma `String` em `query` por padrão e pede `AssertSqlSafe`
quando a query é montada em tempo de execução. O nome do schema é gerado pelo
próprio teste e nunca vem de entrada do usuário, então o `AssertSqlSafe` ali é
auditável. Dados do usuário vêm sempre por `bind`, nunca por `format!`.
:::

## Isolamento no Redis

No Redis, o equivalente ao schema é um prefixo de chave. O teste usa um sufixo
único, grava com TTL curto e remove apenas a chave que criou:

- não use `FLUSHDB` nem `FLUSHALL`, porque o mesmo Redis pode servir outros
  testes ou dados de desenvolvimento;
- não use `KEYS *` para procurar chaves: além de apagar demais, `KEYS` bloqueia
  o servidor;
- se um teste grava várias chaves, mantenha a lista do que criou e apague uma a
  uma;
- para testar TTL de verdade, use um TTL curto e aguarde um pouco mais que ele,
  ou aceite que o teste de expiração pontual pertence a uma suíte mais lenta.

## O teste de integração

O exemplo abaixo cobre as duas fronteiras. Ele lê `DATABASE_URL` e `REDIS_URL`
do ambiente, usa os padrões locais e falha com panic se os serviços não
estiverem de pé. Não use a URL de produção ou de homologação: estas variáveis
devem apontar para o banco de teste.

<InteractiveCodeSnippet
    src="code/mod30/integracao-infra.rs"
    allowExecute={false}
    allowEdit={false} />

Subindo os serviços com o comando da seção de infraestrutura do módulo, rode:

```bash showLineNumbers
cargo test --features integration --test integracao-infra
```

Saída esperada:

```text
running 2 tests
test chave_de_teste_removida_sem_flush ... ok
test produto_isolado_em_schema_proprio ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
```

O tempo exato varia, mas a ordem dos testes não importa. Rode duas vezes
seguidas: os sufixos mudam, então a segunda execução não encontra dados da
primeira.

## Limpeza quando o teste falha

O código de limpeza no fim do teste só roda se as asserções anteriores não
fizerem panic. Se o teste falhar no meio, o schema ou a chave podem ficar para
trás. Existem três defesas práticas:

1. **Nomes únicos por execução:** mesmo com sobra, o próximo teste não colide.
2. **Container efêmero no CI:** o serviço sobe para o job e é destruído no fim,
   então sobra de teste não sobrevive ao runner.
3. **Limpeza periódica no ambiente local:** um comando explícito ou um script
   que apaga schemas `teste_%` e chaves `teste:*` antigos, fora do caminho do
   teste.

Em Rust, um guard com `Drop` não consegue executar `DROP SCHEMA` assíncrono.
Por isso a estratégia de nome único é mais importante do que tentar um cleanup
perfeito. Se você precisar de garantia forte de remoção mesmo em falha, considere
um banco temporário por teste, como o `#[sqlx::test]`, que cria um banco novo a
partir das migrations existentes e o remove ao final. Neste curso, o schema
próprio mantém o exemplo pequeno e explícito.

## Testes de integração em CI

No workflow da aula 4, o job de integração sobe os serviços com `services` do
GitHub Actions e health checks. Três detalhes evitam surpresa:

- use credenciais de teste, nunca segredo de produção;
- espere o healthcheck passar antes de rodar `cargo test`;
- aponte `DATABASE_URL` e `REDIS_URL` para `127.0.0.1` e para as portas
  mapeadas pelo runner.

Também vale limitar o tempo total do job. Um teste de integração que trava de
verdade deve falhar rápido, não consumir o limite do workflow.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `cargo test` local falha em máquina sem Docker | teste de integração sem feature gate | coloque atrás de `integration` com `required-features` |
| CI passa sem rodar teste de banco | job não ativou a feature | rode com `--all-features` ou `--features integration` |
| testes colidem entre si | schema ou chave com nome fixo | use PID e nano, ou UUID, no sufixo |
| dado de outro teste aparece | banco compartilhado sem isolamento | schema por teste ou prefixo e limpeza pontual |
| `AssertSqlSafe` usado em SQL com entrada do usuário | query montada com `format!` | use `bind`; reserve SQL dinâmico para identificadores auditados |
| Redis perde dados locais | teste usou `FLUSHDB` | remova só as chaves criadas com `DEL` |
| teste falha em CI por serviço ainda subindo | falta health check | configure `health-cmd` e `options` no serviço |
| teste demora minutos | espera por timeout longo | use timeout curto para o caminho de erro |

## Resumo

- Teste integração para a fronteira cuja semântica importa: query, constraint,
  TTL, serialização.
- Feature `integration` com `required-features` mantém o `cargo test` rápido e
  independente de Docker.
- No Postgres, schema por teste (ou transação com rollback) isola; no Redis,
  prefixo de chave e `DEL` seletivo.
- SQL dinâmico passa por `AssertSqlSafe` só quando o valor é interno e
  auditado; dado do usuário vai sempre em `bind`.
- Nome único por execução é a defesa que continua funcionando quando o teste
  falha antes da limpeza.

Agora que a infraestrutura real está coberta, vamos gerar casos que você não
pensou em escrever: [Propriedades, contratos e tempo pausado](./3-propriedades-tempo.md).

<LessonComplete
    moduleId="rust-middle-module-10"
    lessonId="2-integracao-infra"
/>
