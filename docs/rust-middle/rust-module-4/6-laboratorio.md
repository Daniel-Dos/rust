---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: migrando o `catalogo-api` para Postgres

<div className="row">
<div className="col">

**Objetivo:** levar a camada de banco do `catalogo-api` de SQLite para
Postgres, com pool configurado, migrations próprias de Postgres aplicadas pelo
código, queries verificadas em compilação, transação no pedido, upsert e erros
mapeados.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, ao lado de um servidor de banco de dados Postgres e cartões de teste."
    caption="Quatro etapas cumulativas até a camada de banco do catálogo."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Do SQLite ao Postgres](./1-sqlite-para-postgres.md): tipos, `$1`, `PgPool`;
- [Pool e migrations no código](./2-pool-migrations.md): `PgPoolOptions` e
  `sqlx::migrate!`;
- [Queries verificadas em compilação](./3-queries-compile-time.md): `query!`,
  `query_as!` e `.sqlx`;
- [Transações, isolamento e `RETURNING`](./4-transacoes-isolamento.md):
  `begin`, `commit`, `FOR UPDATE`;
- [Upserts, constraints e erros](./5-upserts-erros.md): `ON CONFLICT` e
  SQLSTATE.

Os exemplos deste laboratório **não rodam no Playground**: precisam de um
Postgres real. Suba o banco e crie uma crate de exercício:

```bash showLineNumbers
docker run --name catalogo-pg -d \
  -e POSTGRES_USER=catalogo \
  -e POSTGRES_PASSWORD=catalogo \
  -e POSTGRES_DB=catalogo \
  -p 5432:5432 postgres:17-alpine

cargo new mod14-lab
cd mod14-lab
export DATABASE_URL=postgres://catalogo:catalogo@localhost:5432/catalogo
```

No `Cargo.toml` da crate `mod14-lab`:

```toml showLineNumbers
[dependencies]
anyhow = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
sqlx = { version = "0.9", default-features = false, features = [
    "runtime-tokio", "postgres", "migrate", "macros",
] }
```

Crie no projeto a pasta `migrations/` ao lado do `Cargo.toml` com os dois
arquivos SQL próprios de Postgres da [aula 1](./1-sqlite-para-postgres.md):
`0001_criar_produtos.sql` e `0002_criar_pedidos.sql`, com `BIGINT`, `JSONB`,
`TIMESTAMPTZ` e as constraints nomeadas. Não copie as migrations de SQLite do
básico: o schema e os tipos são outros. O passo 1 abaixo aplica esses arquivos
pelo código, com `sqlx::migrate!`, na inicialização.

As abas são cumulativas: a solution de uma é o ponto de partida da próxima. Em
cada uma, copie o código de partida para `src/bin/passo-N.rs`, complete as
tarefas e rode:

```bash showLineNumbers
cargo run --bin passo-1
```

Como as etapas 2 a 4 usam macros `query_as!` e `query!`, o `DATABASE_URL`
precisa estar definido **na compilação** e o banco precisa estar migrado
(passo 1). Para compilar sem banco depois, gere o cache com
`cargo sqlx prepare` e use `SQLX_OFFLINE=true`.

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-intermediario-modulo-4" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Pool e migrations" default>

  **Tarefas:**

  1. Configure o pool com `max_connections(5)` e `acquire_timeout(3s)`.
  2. Rode `sqlx::migrate!("./migrations").run(&pool).await?` na inicialização,
     antes de usar as tabelas.
  3. Confira que a execução repetida não reaplica migrations.

  **Dica:** o caminho do `migrate!` é relativo à raiz da crate que contém a
  macro. A função `preparar` zera os pedidos e faz upsert dos três produtos
  para deixar o cenário determinístico.

  <InteractiveCodeSnippet
      src="code/mod14/lab/passo-1-pool-migrations.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  max_conexoes: 5
  migracoes: 2
  produtos: 3
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod14/lab/passo-1-pool-migrations-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-2" label="2 · Repositório verificado">

  **Tarefas:**

  1. Implemente `listar_produtos` com `query_as!` ordenando por `sku`.
  2. Implemente `buscar_por_sku` com `query_as!` e `fetch_optional`, para que
     um SKU inexistente seja `None`, não erro.
  3. Mantenha o `format!` fora do SQL: os valores entram como `$1`.

  **Dica:** com `Produto` derivando `FromRow`, os nomes dos campos precisam
  casar com as colunas do `SELECT`. Se o compilador reclamar do tipo, confira
  se `preco_centavos` é `BIGINT` (`i64`) no banco.

  <InteractiveCodeSnippet
      src="code/mod14/lab/passo-2-repositorio.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  produtos: 3 [SKU-001, SKU-002, SKU-003]
  SKU-002: Caneca (2590 centavos)
  SKU-999: nao encontrado
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod14/lab/passo-2-repositorio-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-3" label="3 · Transação do pedido">

  **Tarefas:**

  1. Abra uma transação com `pool.begin().await?` e use `&mut *tx` como
     executor.
  2. Leia o estoque com `SELECT estoque FROM produtos WHERE sku = $1 FOR UPDATE`.
  3. Se o SKU não existir ou o estoque for insuficiente, retorne erro sem
     commitar (o `tx` faz rollback no drop).
  4. Atualize o estoque, insira em `pedidos` com `RETURNING id` e faça commit.

  **Dica:** o `SELECT ... FOR UPDATE` trava a linha do produto até o commit.
  Um segundo pedido do mesmo SKU espera a primeira transação terminar, por
  isso dois pedidos concorrentes não vendem o mesmo estoque.

  <InteractiveCodeSnippet
      src="code/mod14/lab/passo-3-transacao.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  ok: pedido 1, estoque 8
  erro: estoque insuficiente para SKU-003
  pedidos criados: 1
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod14/lab/passo-3-transacao-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-4" label="4 · Upsert e erros">

  **Tarefas:**

  1. Implemente `salvar_produto` com `ON CONFLICT (sku) DO UPDATE`.
  2. Complete `mapear_erro` usando `as_database_error()`, `code()` e
     `constraint()` para distinguir 23505, 23503, 23514, 40001 e 40P01.
  3. Rode os quatro casos e confira os status e as mensagens.

  **Dica:** `produtos_pkey` é o nome padrão da chave primária quando você não
  escolhe outro. As constraints de `CHECK` e a chave estrangeira têm os nomes
  escolhidos nas migrations (`produtos_preco_positivo`,
  `produtos_estoque_nao_negativo`, `pedidos_sku_fk`).

  <InteractiveCodeSnippet
      src="code/mod14/lab/passo-4-upsert-erros.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  upsert: ok
  insert duplicado: 409 sku ja cadastrado
  preco invalido: 422 preco deve ser positivo
  pedido orfao: 422 sku inexistente
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod14/lab/passo-4-upsert-erros-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] o passo 1 roda duas vezes e imprime `migracoes: 2` nas duas;
- [ ] as saídas são **exatamente** as esperadas de cada aba, em execuções
      repetidas;
- [ ] nenhum dos passos precisa de `DATABASE_URL` em runtime além do pool;
- [ ] `cargo sqlx prepare` foi rodado depois da última alteração nas queries;
- [ ] `SQLX_OFFLINE=true cargo build` funciona sem banco;
- [ ] o pedido de estoque insuficiente não deixa linha em `pedidos`;
- [ ] o handler devolve 409/422 sem incluir mensagem crua do Postgres.

## Erros comuns

| Sintoma | Causa provável | Correção |
| --- | --- | --- |
| `migrations/` não encontrada | pasta fora da raiz da crate | crie ao lado do `Cargo.toml` |
| `relation "produtos" does not exist` | passo 1 não rodou ou banco errado | rode o passo 1 e confira a URL |
| `no column found for name` | campo da struct diferente da coluna | ajuste `SELECT` ou a struct |
| `set DATABASE_URL ...` no build | variável ausente ao compilar macros | exporte a URL ou gere `.sqlx` |
| pedido grave com estoque errado | esqueceu `FOR UPDATE` ou a transação | leia e escreva dentro do mesmo `tx` |
| `preco invalido` retorna 500 | constraint não tratada em `mapear_erro` | confira nome e SQLSTATE |
| `current transaction is aborted` | erro SQL ignorado dentro do `tx` | retorne o erro e deixe o rollback acontecer |

## Aplicando no `catalogo-api`

No workspace do serviço, a troca real acontece em três pontos:

1. `crates/catalogo-api/src/db.rs`: troca `SqlitePool` por `PgPool`, configura
   `PgPoolOptions` e roda `sqlx::migrate!("./migrations")` na subida.
2. `crates/catalogo-api/src/repo.rs`: usa `query_as!`/`query!` nas queries e
   devolve `Result<T, ErroRepositorio>`, com `mapear_erro` perto do repositório.
3. `compose.yaml`: o serviço `db` vira dependência com healthcheck, e a API
   recebe `DATABASE_URL=postgres://catalogo:catalogo@db:5432/catalogo`.

O handler continua fino: recebe o JSON, chama o repositório e converte erros
em resposta HTTP. As regras de estoque, duplicidade e faixa de preço moram no
repositório e nas constraints do banco, não no handler.

```rust showLineNumbers
use axum::{http::StatusCode, response::IntoResponse, Json};

async fn criar_pedido(
    state: AppState,
    Json(pedido): Json<NovoPedido>,
) -> impl IntoResponse {
    match state.repo.criar_pedido(pedido).await {
        Ok(pedido) => (StatusCode::CREATED, Json(pedido)).into_response(),
        Err(erro) => {
            let (status, mensagem) = mapear_erro(erro);
            let status = StatusCode::from_u16(status)
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            (status, mensagem).into_response()
        }
    }
}
```

No CI, adicione um passo com `cargo sqlx prepare --workspace --check` antes do
`cargo build`, ou compile com `SQLX_OFFLINE=true` usando o `.sqlx/`
versionado.

## Desafio extra (opcional)

1. Troque o toggle manual do seed por `#[sqlx::test]`, que cria um banco
   temporário por teste a partir das migrations. Compare a velocidade com o
   banco fixo do laboratório.
2. Implemente um retry de até 3 tentativas para `40001`/`40P01` na criação do
   pedido, usando `SERIALIZABLE`, e force dois pedidos concorrentes no mesmo
   SKU para observar o abort e a repetição.
3. Meça o tempo de `pg_dump`/restore de um catálogo com 100 mil produtos e
   decida se `COPY` vale mais que `INSERT` em lote para a importação.

<LessonComplete
    moduleId="rust-middle-module-4"
    lessonId="6-laboratorio"
/>

Siga para a [conclusão](./7-conclusao.md), faça o quiz e gere seu certificado.
