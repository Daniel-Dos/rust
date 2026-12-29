---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 04

Você começou com um SQLite que abria um arquivo e terminou com o
`catalogo-api` falando com um Postgres real, com schema versionado, queries
verificadas no build e erros do banco traduzidos na borda HTTP. O banco deixou
de ser um detalhe escondido no código e virou parte explícita da arquitetura.

## O que você aprendeu

- Postgres é outro processo: `PgPool`, URL com credenciais, feature
  `postgres`, tipos (`BIGINT`, `INTEGER`, `JSONB`, `TIMESTAMPTZ`) e dialeto
  com placeholders `$1`.
- O pool é `Clone` barato, mas tem teto; `max_connections` e
  `acquire_timeout` precisam conversar com o limite do banco e o número de
  réplicas.
- As migrations são SQL próprio de Postgres e agora são aplicadas pela API:
  `sqlx::migrate!` embute os arquivos no binário e roda na inicialização, antes
  de aceitar tráfego; o Postgres usa advisory lock para evitar aplicação dupla
  entre réplicas.
- `query!`, `query_as!` e `query_scalar!` verificam colunas, tipos e
  nulabilidade contra o schema no build; `.sqlx/` permite compilar offline com
  `SQLX_OFFLINE=true` e `cargo sqlx prepare --check` valida o cache no CI.
- `sqlx` 0.9 recusa SQL dinâmico em `query()` por padrão; use `QueryBuilder`
  com allowlist e binds.
- Transações agrupam escritas, `RETURNING` evita segunda viagem, `FOR UPDATE`
  trava linhas e `SERIALIZABLE` pode abortar com `40001`, exigindo retry da
  transação inteira.
- Upsert resolve inserir-ou-atualizar; SQLSTATE e nome de constraint
  transformam erro de banco em status HTTP sem expor detalhes internos.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que `query!` falha no build mesmo com o SQL correto?</summary>

Porque a macro precisa conversar com o banco apontado por `DATABASE_URL` (ou
ler o cache `.sqlx`) para conferir colunas, tipos e nulabilidade contra o
schema real. Sem banco, sem URL e sem cache, não há como validar. Em CI, use
`SQLX_OFFLINE=true` com `.sqlx/` versionado ou suba um banco de teste antes do
build.
</details>

<details>
<summary>2. Quando o campo de uma struct deve ser <code>Option&lt;T&gt;</code> com <code>query_as!</code>?</summary>

Quando a coluna correspondente no banco pode ser `NULL` (por exemplo, de um
`LEFT JOIN` ou de uma coluna sem `NOT NULL`). A macro lê a nulabilidade do
schema e gera o tipo correspondente; tentar usar `T` onde o banco pode
devolver `NULL` é erro de compilação. Em runtime, `fetch_one` lançaria erro de
decodificação se o `NULL` chegasse em um campo não opcional.
</details>

<details>
<summary>3. O que deve ser commitado junto com uma migration nova?</summary>

A migration, as alterações de código nas queries e o `.sqlx/` regenerado com
`cargo sqlx prepare` (ou `--workspace`). Se o cache ficar para trás, o build
offline continua compilando contra o schema antigo e o CI falha em
`cargo sqlx prepare --check` ou, pior, o binário sai com metadados errados.
</details>

<details>
<summary>4. Por que não montar um <code>ORDER BY</code> dinâmico com <code>format!</code>?</summary>

Porque a coluna vem do usuário e vira texto SQL, abrindo espaço para injeção.
No `sqlx` 0.9, `query()` só aceita `&'static str`; para ordenação dinâmica use
uma allowlist (`"nome"`, `"preco"`, `"sku"`) e `QueryBuilder`, que só
interpola texto fixo e liga valores por bind.
</details>

<details>
<summary>5. Qual a diferença entre <code>tx.commit()</code> e deixar o <code>tx</code> cair no drop?</summary>

`commit()` confirma as alterações no banco. Sem commit, o `Drop` do
`Transaction` executa `ROLLBACK`, desfazendo tudo o que foi feito na
transação. Isso torna o `?` seguro: qualquer retorno antecipado desfaz o
trabalho sem precisar de código de limpeza.
</details>

<details>
<summary>6. Por que <code>REPEATABLE READ</code> e <code>SERIALIZABLE</code> podem devolver <code>40001</code>?</summary>

Porque o Postgres detecta que duas transações concorrentes produziram um
resultado que não seria possível em uma execução serial (write skew, por
exemplo). Em vez de deixar uma anomalia passar, ele aborta uma das transações
com `serialization_failure`. A correção é repetir a transação inteira, com
limite de tentativas e backoff.
</details>

<details>
<summary>7. Com <code>ON CONFLICT (sku) DO UPDATE</code>, qual a diferença entre <code>DO UPDATE</code> e <code>DO NOTHING</code>?</summary>

`DO UPDATE` altera a linha existente usando os valores de `EXCLUDED` (os que
seriam inseridos) e pode ser condicionado por um `WHERE`. `DO NOTHING` deixa a
linha existente intacta e não falha; é útil para reprocessamento idempotente,
mas não atualiza dados.
</details>

<details>
<summary>8. Como transformar uma violação de <code>CHECK</code> em 422 sem expor SQL?</summary>

Capture `sqlx::Error`, obtenha `as_database_error()`, confira
`code() == Some("23514")` e, se precisar diferenciar regras,
`constraint()` contra os nomes escolhidos nas migrations. Devolva uma
mensagem curta e fixa para o cliente e registre o erro completo apenas no log
do servidor.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e rodei os exemplos contra um Postgres local;
- [ ] sei explicar por que o pool não é um `Arc<Connection>` e como
      dimensioná-lo;
- [ ] aplico migrations de Postgres pelo código com `sqlx::migrate!` e entendo
      expand/contract;
- [ ] rodei `cargo sqlx prepare` e compilei com `SQLX_OFFLINE=true`;
- [ ] sei quando usar `query_as!` e quando usar `QueryBuilder`;
- [ ] escrevo uma transação com `begin`, rollback por drop e `RETURNING`;
- [ ] sei quando o isolamento pode gerar `40001` e como repetir;
- [ ] mapeio SQLSTATE e constraint para status HTTP sem vazar detalhes;
- [ ] completei o laboratório (opcional) com as saídas esperadas.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `error communicating with database` no build | banco fora do ar, URL errada ou cache ausente |
| `VersionMismatch` | migration aplicada foi editada; crie uma nova |
| `could not serialize access` | conflito esperado em isolamento forte; repita a transação |
| `current transaction is aborted` | trate o erro antes de continuar usando o `tx` |
| `pool timed out while waiting for an open connection` | transação longa ou `max_connections` baixo |
| `there is no unique or exclusion constraint` | alvo do `ON CONFLICT` não tem índice único |
| `55P03 lock_not_available` | `NOWAIT` encontrou linha travada; trate como indisponibilidade |

`cargo sqlx prepare --check` e um teste de integração com `#[sqlx::test]`
reproduzem a maioria dos problemas de schema em segundos, antes do deploy.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-middle-module-4"
    moduleName="Módulo 04: Persistência avançada com Postgres e sqlx"
/>

## O que vem depois

O [Módulo 05: Arquitetura e serde avançado](../rust-module-5/index.md)
reorganiza o `catalogo-api` em camadas, aprofunda `serde` (`flatten`,
renomeações e `try_from`) e leva a configuração tipada para fora do código.
Siga para o [índice do módulo](../rust-module-5/index.md), ou revise a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).

Até a próxima! 🦀
