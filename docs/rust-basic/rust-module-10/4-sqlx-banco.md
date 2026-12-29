---
sidebar_position: 4
sidebar_label: Banco com sqlx
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Banco de dados com `sqlx`

Até aqui o catálogo vive em memória. Em produção ele precisa sobreviver a
restart, aceitar múltiplas conexões e evoluir o schema sem perder dados. O
`sqlx` faz isso sem esconder SQL: você escreve as queries, mas ganha pool
assíncrono, migrations, mapeamento de linhas e verificação de tipos.

## Objetivo

Ao final desta aula, você será capaz de:

- criar um pool SQLite a partir de `DATABASE_URL`;
- versionar o schema com migrations aplicadas pelo `sqlx-cli`;
- usar `query_as`, `bind`, `fetch_optional` e `FromRow`;
- executar `INSERT`, `UPDATE` e `DELETE` com `RETURNING` e `rows_affected`;
- agrupar operações em uma transação;
- mapear `sqlx::Error` para 404, 409, 503 e 500.

## Pool e conexão

<InteractiveCodeSnippet
    src="code/mod10/sqlx-pool.rs"
    allowExecute={false}
    allowEdit={false} />

O pool mantém um conjunto de conexões abertas e as empresta por requisição. Em
SQLite, algumas opções fazem diferença:

- `create_if_missing(true)` cria o arquivo no primeiro acesso;
- `journal_mode(Wal)` permite leitores e um escritor concorrente;
- `foreign_keys(true)` ativa a checagem de chaves estrangeiras;
- `busy_timeout` evita falha imediata quando outro processo está escrevendo;
- `max_connections(5)` é um ponto de partida; SQLite tem um escritor por vez.

O `DATABASE_URL` fica em variável de ambiente, não no código:

```bash showLineNumbers
DATABASE_URL=sqlite://catalogo.db
```

Em desenvolvimento, `dotenvy::dotenv().ok()` carrega um `.env`. Em produção, a
variável vem do orquestrador. Não commite `.env` com segredo.

## Migrations com `sqlx-cli`

O schema não deve ser criado com `CREATE TABLE` espalhado no `main`. Guarde as
alterações na pasta `migrations` e aplique-as com o `sqlx-cli` antes de subir a
API.

Instale o CLI com suporte a SQLite:

```bash showLineNumbers
cargo install sqlx-cli --no-default-features --features sqlite
```

Com `DATABASE_URL` definido, crie a migration, preencha o SQL e aplique:

```bash showLineNumbers
export DATABASE_URL=sqlite://catalogo.db
sqlx migrate add criar_itens
sqlx migrate run
sqlx migrate info
```

`sqlx migrate add criar_itens` cria um arquivo com timestamp e descrição, por
exemplo `migrations/20261228120000_criar_itens.sql`:

```sql showLineNumbers
-- migrations/20261228120000_criar_itens.sql
CREATE TABLE IF NOT EXISTS itens (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    nome TEXT NOT NULL UNIQUE,
    preco_centavos INTEGER NOT NULL CHECK (preco_centavos > 0)
);
```

O SQLx ordena pelo prefixo de versão e aplica apenas o que ainda não está
registrado na tabela `_sqlx_migrations`. Essa tabela guarda a versão, a
descrição, o checksum e o tempo de execução de cada migration. O comando
`sqlx migrate info` mostra o que está `installed` ou `pending` e acusa diferença
de checksum se o conteúdo de uma migration aplicada tiver mudado.

Regras práticas:

- nunca edite uma migration já aplicada; o checksum muda e o SQLx recusa rodar
  com `VersionMismatch`;
- para corrigir, crie uma nova migration;
- mantenha o schema compatível com a versão anterior durante o deploy;
- trate as migrations como um passo separado do start da API: rode
  `sqlx migrate run` uma vez, antes de subir o processo.

## Queries em runtime

O curso usa as funções em runtime, não as macros de verificação em tempo de
compilação:

:::info[Features do `sqlx`]
Declare `sqlx` com `runtime-tokio`, `sqlite` e `macros`. Neste módulo as
migrations são aplicadas pelo `sqlx-cli`, não pelo código; por isso a API não
precisa da feature `migrate` nem da macro `sqlx::migrate!`. O `macros` gera o
`#[derive(FromRow)]`, mesmo quando você usa a API em runtime. Sem ele, o derive
não existe e o build falha.
:::

```rust showLineNumbers
let itens = sqlx::query_as::<_, ItemRow>(
    "SELECT id, nome, preco_centavos FROM itens ORDER BY id",
)
.fetch_all(&pool)
.await?;
```

`query_as` combina SQL com `FromRow`. O `FromRow` mapeia colunas para campos:

```rust showLineNumbers
#[derive(Debug, FromRow)]
struct ItemRow {
    id: i64,
    nome: String,
    #[sqlx(rename = "preco_centavos")]
    preco: i64,
}
```

Para uma linha opcional, use `fetch_optional`; para exatamente uma, `fetch_one`;
para várias, `fetch_all`. `execute` devolve `SqliteQueryResult` com
`rows_affected()`.

As macros `query!` e `query_as!` verificam a query contra o banco em tempo de
compilação. Elas são excelentes, mas exigem `DATABASE_URL` e schema disponíveis
no build. Se quiser usá-las depois, o modo offline grava os metadados com
`cargo sqlx prepare` e versiona a pasta `.sqlx`.

## Transações e `RETURNING`

<InteractiveCodeSnippet
    src="code/mod10/sqlx-repo.rs"
    allowExecute={false}
    allowEdit={false} />

`pool.begin()` abre uma transação. Toda query recebe `&mut *tx`, porque o
executor precisa de acesso mutável à transação. `commit()` confirma; se a
transação for descartada sem commit, o `Drop` faz rollback.

`RETURNING` devolve as colunas do registro inserido ou atualizado em uma única
ida ao banco. SQLite suporta `RETURNING` a partir da versão 3.35, e o SQLite
embutido pelo `sqlx` já atende.

## Mapeando erros

```rust showLineNumbers
fn mapear_erro(erro: sqlx::Error) -> ApiError {
    match erro {
        sqlx::Error::RowNotFound => ApiError::NotFound,
        sqlx::Error::PoolTimedOut => ApiError::ServiceUnavailable,
        sqlx::Error::Database(db) if db.is_unique_violation() => ApiError::Conflict,
        outro => {
            tracing::error!(error = %outro, "falha no banco");
            ApiError::Internal
        }
    }
}
```

`DatabaseError` também oferece `code()` e `constraint()` quando você precisa
distinguir restrições específicas. O importante é não devolver o erro cru para o
cliente: ele pode conter nome de tabela, SQL e detalhes de infraestrutura.

## SQLite agora, Postgres depois

SQLite é ótimo para o laboratório: um arquivo, sem serviço externo, fácil de
testar. Postgres entra quando você precisa de concorrência de escrita, tipos
mais ricos e operação gerenciada.

As diferenças aparecem no SQL:

- placeholders: `?` no SQLite, `$1` no Postgres;
- auto incremento: `INTEGER PRIMARY KEY AUTOINCREMENT` versus `GENERATED ...
  AS IDENTITY`;
- tipos: `TEXT` e `INTEGER` versus `TEXT`, `BIGINT`, `TIMESTAMPTZ`;
- concorrência: SQLite serializa escritas; Postgres usa MVCC.

O `compose.yaml` do laboratório deixa o Postgres em um profile opcional. O
código da API continua em SQLite por padrão para você acompanhar sem Docker.

## Erros comuns

| Erro | Causa | Correção |
| --- | --- | --- |
| `query!` falha no build | sem `DATABASE_URL` ou schema | use runtime API ou `cargo sqlx prepare` |
| `ColumnNotFound` no `FromRow` | nome da coluna diferente do campo | ajuste o `SELECT` ou `#[sqlx(rename)]` |
| `RowNotFound` inesperado | usou `fetch_one` para algo opcional | use `fetch_optional` |
| `database is locked` | escrita concorrente no SQLite | WAL, `busy_timeout`, menos conexões |
| banco vazio em `sqlite::memory:` | cada conexão tem seu próprio banco | `max_connections(1)` ou cache compartilhado |
| SQL injection | interpolação de string | use `.bind()` |
| `VersionMismatch` | migration já aplicada foi editada | reverta a edição e crie uma nova migration |
| migration aplicada duas vezes | `sqlx migrate run` rodou em mais de uma instância | rode o CLI como passo único, antes de subir a API |

## Resumo

- O pool reutiliza conexões e deve ser criado uma vez por processo.
- `DATABASE_URL` configura o banco; `sqlx migrate run` aplica as migrations e
  `_sqlx_migrations` registra o que já rodou.
- `query_as` + `FromRow` mapeiam linhas; `bind` evita injection.
- Transações garantem tudo ou nada; `RETURNING` evita uma segunda query.
- `sqlx::Error` deve ser traduzido para status HTTP sem expor detalhes.
- SQLite atende o laboratório; Postgres é o caminho de produção.

<LessonComplete
    moduleId="rust-basic-module-10"
    lessonId="4-sqlx-banco"
/>

Na próxima aula você enxerga o que a API está fazendo em produção:
[Observabilidade](./5-observabilidade.md).
