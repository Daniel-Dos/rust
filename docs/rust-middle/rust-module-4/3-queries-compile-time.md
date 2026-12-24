---
sidebar_position: 3
sidebar_label: 3. Queries verificadas em compilação
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Queries verificadas em compilação

## Objetivo

- usar `query!`, `query_as!` e `query_scalar!` para checar SQL no build;
- gerar e versionar o cache offline (`.sqlx`) para compilar sem banco;
- reconhecer quando cair para query dinâmica com `QueryBuilder`.

<LessonFigure
    name="rapido"
    alt="Ferris correndo em alta velocidade, representando a verificação do SQL antes de o binário rodar."
    caption="O erro de SQL aparece no build, não na primeira requisição."
    size="small"
    align="right"
/>

As funções `sqlx::query` e `sqlx::query_as` conferem sintaxe, colunas e tipos
quando a query executa. Isso significa que uma coluna renomeada só é
descoberta em produção, na primeira requisição. As macros `query!`,
`query_as!` e `query_scalar!` fazem a mesma conferência **durante a
compilação**, conversando com o banco apontado por `DATABASE_URL`.

## A macro pergunta ao banco

<InteractiveCodeSnippet
    src="code/mod14/queries-compile-time.rs"
    allowExecute={false}
    allowEdit={false} />

Com os três produtos de exemplo, a saída é:

```text
SKU-001: Camiseta, 4990 centavos (estoque 10)
SKU-002: Caneca, 2590 centavos (estoque 5)
total: 3
sem estoque: 1
```

Quando o compilador encontra `query_as!`, o `sqlx` abre uma conexão com o
Postgres, prepara a query e lê os metadados das colunas. O tipo gerado para
`preco_centavos` é `i64` porque a coluna é `BIGINT`; `estoque` é `i32` porque
é `INTEGER`. Se a coluna fosse `NULL`, o campo viraria `Option<T>`. Não há
`unwrap` escondido: o tipo diz se o banco pode devolver `NULL`.

As três macros principais:

| Macro | Devolve | Quando usar |
| --- | --- | --- |
| `query!` | struct anônima com campos nomeados pelas colunas | consulta pontual, sem struct própria |
| `query_as!` | uma struct sua que implementa `FromRow` | queries do domínio |
| `query_scalar!` | um único valor | `COUNT`, `EXISTS`, `RETURNING id` |

O `FromRow` da struct precisa casar com as colunas do `SELECT`. Se você
seleciona `preco_centavos` e a struct tem `preco`, o erro de compilação aponta
a diferença; renomeie no `SELECT` (`preco_centavos AS preco`) ou na struct.

## Cache offline: compilar sem banco

A macro precisa do schema no momento do build. Em uma máquina de CI, o banco
pode não estar acessível. A solução é gravar os metadados das queries em
`.sqlx/` e versionar essa pasta:

```bash showLineNumbers
# 1. Com o banco migrado e DATABASE_URL definido, gere o cache:
cargo sqlx prepare

# Em um workspace com vários crates que usam macros:
cargo sqlx prepare --workspace

# 2. Compile sem banco nem DATABASE_URL:
SQLX_OFFLINE=true cargo build
```

Os arquivos em `.sqlx/` são um retrato do schema e das queries. O fluxo de
manutenção fica:

1. altere o schema em uma migration nova e aplique no banco de
   desenvolvimento;
2. altere as queries nas macros;
3. rode `cargo sqlx prepare`;
4. commite a migration, o código e `.sqlx/` juntos.

No CI, `cargo sqlx prepare --check` falha se o cache estiver desatualizado em
relação ao código. Para gerar o cache localmente, o `sqlx-cli` precisa estar
instalado com o recurso de Postgres:

```bash showLineNumbers
cargo install sqlx-cli --version 0.9.1 --no-default-features --features postgres,rustls
```

Sem `DATABASE_URL` e sem `.sqlx/`, a macro não tem como validar nada e o
build falha com a orientação para definir a URL ou rodar `cargo sqlx prepare`.

## Quando a query é dinâmica

Nem toda query nasce de um literal. Um filtro com `ORDER BY` escolhido por
query string, por exemplo, não pode virar `format!` com entrada do usuário. No
`sqlx` 0.9, as funções de query aceitam apenas `&'static str` (o trait
`SqlSafeStr`); uma `String` montada dinamicamente não compila por padrão, o
que é uma trava contra injeção por descuido.

Para montar SQL dinâmico com segurança, use `QueryBuilder`, que só insere
texto fixo e valores ligados por bind:

<InteractiveCodeSnippet
    src="code/mod14/filtro-dinamico.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
SKU-002 | Caneca | 2590
SKU-001 | Camiseta | 4990
```

A ordenação passa por uma allowlist (`"nome"`, `"preco"` ou `"sku"`) e vira
texto fixo no `push`; os valores nunca entram na string SQL. `AssertSqlSafe`
existe para casos raros em que a string já foi auditada, mas não deve ser a
primeira ferramenta do dia a dia.

## Rust × Go × Java × Python

| Necessidade | Rust (`sqlx`) | Go (`sqlc`) | Java (`jOOQ`) | Python (`SQLAlchemy`) |
| --- | --- | --- | --- | --- |
| SQL checado contra o schema | no build, com `query!` | na geração de código | na geração de código | em runtime |
| Parâmetros | `$1` com bind | placeholders do driver | binds nomeados | binds com `:param` |
| Mapeamento para struct | `FromRow` + macro | structs geradas | records / POJOs gerados | ORM ou `Row` |
| Query dinâmica | `QueryBuilder` | `database/sql` com cuidado | `DSLContext` | `select()` dinâmico |
| Artefato para CI | `.sqlx/` | arquivos `.go` gerados | fontes geradas | nenhum (valida ao rodar) |

Nenhuma das quatro está errada: `sqlc` e `jOOQ` geram código que você vê e
versiona; `sqlx` verifica a query contra o banco e guarda só metadados no
cache; `SQLAlchemy` deixa a checagem para o runtime. O ponto em comum é não
montar SQL com interpolação de texto vindo do usuário.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `error communicating with database` no build | banco fora do ar ou `DATABASE_URL` errada | suba o Postgres e confira a URL |
| `set DATABASE_URL to use query macros online` | sem URL e sem `.sqlx/` | defina a URL ou rode `cargo sqlx prepare` |
| `expected i64, found Option<i64>` | coluna nullable | use `Option<T>` no campo |
| `no column found for name` | schema do banco está atrás das migrations | aplique as migrations e recompile |
| cache velho após mudar migration | `.sqlx/` não foi regenerado | rode `cargo sqlx prepare` de novo |
| `dynamic SQL string` em `query()` | `String` montada em runtime | use bind ou `QueryBuilder` |

## Resumo

- `query!`, `query_as!` e `query_scalar!` verificam SQL contra o schema no
  build, incluindo nulabilidade e tipos.
- `.sqlx/` versionado permite compilar no CI com `SQLX_OFFLINE=true` e é
  validado com `cargo sqlx prepare --check`.
- Query dinâmica usa `QueryBuilder` e allowlist de colunas; o `sqlx` 0.9
  recusa `String` dinâmica nas funções de query por padrão.

<LessonComplete
    moduleId="rust-middle-module-4"
    lessonId="3-queries-compile-time"
/>

Agora que as queries são verificadas, falta garantir que operações múltiplas
sejam atômicas: [Transações, isolamento e `RETURNING`](./4-transacoes-isolamento.md).
