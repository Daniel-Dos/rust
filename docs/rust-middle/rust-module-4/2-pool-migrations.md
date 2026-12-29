---
sidebar_position: 2
sidebar_label: 2. Pool e migrations no código
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Pool, conexões e migrations no código

## Objetivo

- entender o que o pool empresta e quando uma conexão nova é aberta;
- ajustar `PgPoolOptions` para o tamanho e a latência esperados;
- aplicar migrations de Postgres pelo código com `sqlx::migrate!`, antes de
  aceitar tráfego, e evoluir o schema sem quebrar a API.

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro-negro com um diagrama de conexões e tabelas."
    caption="O pool é um contrato entre a API e o limite de conexões do Postgres."
    size="small"
    align="right"
/>

Abrir uma conexão Postgres custa caro: TCP, autenticação, negociação e, em
produção, TLS. Por isso a API não abre uma conexão por requisição. O `PgPool`
mantém um conjunto de conexões prontas e empresta uma por vez; quando o
`&pool` é passado para uma query, o `sqlx` adquire uma conexão, executa e
devolve a conexão ao pool.

O `PgPool` é `Clone` barato: cada clone aponta para o mesmo conjunto. Por
isso ele pode ir para o `AppState` do `axum` sem `Arc`.

## As opções que importam

<InteractiveCodeSnippet
    src="code/mod14/pool-migrations.rs"
    allowExecute={false}
    allowEdit={false} />

Rodando o exemplo, a saída é:

```text
max_conexoes: 10
migracoes aplicadas: 2
```

As opções mais usadas:

| Opção | Padrão | Para que serve |
| --- | --- | --- |
| `max_connections` | 10 | teto de conexões abertas pelo pool |
| `min_connections` | 0 | conexões mantidas ociosas mesmo sem tráfego |
| `acquire_timeout` | 30 s | tempo máximo esperando uma conexão livre |
| `idle_timeout` | 10 min | tempo até fechar uma conexão ociosa |
| `max_lifetime` | 30 min | tempo máximo de vida de uma conexão |
| `test_before_acquire` | `true` | valida a conexão antes de entregá-la |

Um erro comum é copiar `max_connections(100)` de um tutorial. O Postgres tem
seu próprio `max_connections` (100 por padrão) e um limite de memória por
conexão. Se você roda 4 réplicas da API com `max_connections(50)`, são 200
conexões pedidas a um banco que só aceita 100. Comece com um número modesto
(5 a 10), observe conexões ativas e tempo de espera no pool e ajuste com dado.
Não use o pool como sinônimo de mais throughput: uma transação que segura uma
conexão por causa de uma chamada HTTP externa esgota o pool mesmo com o banco
ocioso.

Para ajustar o comportamento da conexão em si, `PgConnectOptions` permite
configurar o cache de statements:

```rust showLineNumbers
use std::{str::FromStr, time::Duration};

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

let connect = PgConnectOptions::from_str(&url)?
    .statement_cache_capacity(100);

let pool = PgPoolOptions::new()
    .max_connections(10)
    .acquire_timeout(Duration::from_secs(3))
    .connect_with(connect)
    .await?;
```

O cache de statements evita reparsear a mesma query; é um ganho barato para
queries repetidas em produção.

## Migrations pelo código

O básico já mostrou a pasta `migrations`, a tabela `_sqlx_migrations` e a regra
de não editar uma migration aplicada. A diferença aqui é quem aplica as
migrations: em vez de um comando do `sqlx-cli` antes de subir a API, o próprio
binário embute os arquivos e roda o migrator na inicialização. Os arquivos são
SQL de Postgres, como os da aula 1, com `BIGINT`, `JSONB`, `TIMESTAMPTZ` e
constraints nomeadas, não uma cópia das migrations de SQLite:

```text
migrations/
├── 0001_criar_produtos.sql
└── 0002_criar_pedidos.sql
```

No `Cargo.toml`, isso exige as features `migrate` e `macros` do `sqlx`. A macro
`sqlx::migrate!("./migrations")` lê os arquivos em tempo de compilação e os
embute no binário, então a pasta nem precisa existir na imagem de produção. O
caminho é relativo à raiz do crate (a pasta do `Cargo.toml`), não ao arquivo
Rust que chama a macro:

```rust showLineNumbers
sqlx::migrate!("./migrations").run(&pool).await?;
```

Chame `run` na inicialização, depois de criar o pool e antes de aceitar
tráfego:

```rust showLineNumbers
let pool = PgPoolOptions::new()
    .max_connections(10)
    .acquire_timeout(Duration::from_secs(3))
    .connect(&url)
    .await?;

sqlx::migrate!("./migrations").run(&pool).await?;

let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
axum::serve(listener, app).await?;
```

Se uma migration pendente falhar, o processo nem sobe; isso evita atender
requisições com o schema antigo. E se o arquivo de uma migration já aplicada for
editado, o checksum embutido no binário não bate com o registrado em
`_sqlx_migrations`, e `run` devolve `VersionMismatch(versão)` logo na subida.

Ao contrário do CLI, o migrator embutido pode rodar em cada réplica: no
Postgres, o `sqlx` adquire um advisory lock por banco (`pg_advisory_lock`) antes
de aplicar. Duas réplicas subindo ao mesmo tempo não aplicam a mesma migration
duas vezes; uma espera a outra terminar. Cada arquivo roda em uma transação com
o registro em `_sqlx_migrations`, o que é uma vantagem do DDL transacional do
Postgres sobre bancos que não o têm.

## Migrações sem downtime

Trocar um nome de coluna com `ALTER TABLE ... RENAME COLUMN` em um sistema no
ar derruba o deploy atual: a versão antiga da API ainda está consultando o
nome velho. O padrão **expand/contract** resolve em três passos, em deploys
separados:

1. **Expand:** adicione a coluna nova, nullable, e relaxe constraints que vão
   mudar. O código antigo continua igual.
2. **Migração de dados e código:** copie os dados em lotes e passe a API a
   ler e escrever na coluna nova. O código antigo convive com a nova coluna.
3. **Contract:** quando nenhuma instância usa mais a coluna antiga, remova-a
   em outra migration.

Mudanças destrutivas (`DROP COLUMN`, `DROP TABLE`, `ALTER ... NOT NULL` em
coluna com dados) ficam para o último passo, sempre depois do deploy que
deixou de usá-las.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `VersionMismatch` | migration já aplicada foi editada | reverta a edição e crie uma nova migration |
| `pending migration` | código novo subiu sem rodar `migrate` | rode `sqlx::migrate!` na subida da API |
| `timeout` ao adquirir conexão | pool esgotado por conexões presas ou consultas lentas | reduza transação longa e dimensione o pool |
| `too many connections` | `max_connections` do pool maior que o do banco | ajuste o teto ou use um pooler |
| migration não aparece | arquivo fora de `migrations/` ou nome sem prefixo numérico | use `NNNN_descricao.sql` |
| `migrate!` não acha a pasta | caminho relativo ao crate errado | confira o `Cargo.toml` do crate que chama a macro |

## Resumo

- O pool empresta conexões; ele mesmo é `Clone` barato e vive no `AppState`.
- Dimensione `max_connections` olhando o limite do Postgres e o número de
  réplicas, não valores copiados.
- `sqlx::migrate!` embute as migrations no binário e as aplica na inicialização,
  antes de aceitar tráfego.
- No Postgres, o migrator usa advisory lock, então cada réplica pode rodar
  `run` com segurança.
- Evolua schema com expand/contract para não quebrar a versão em execução.

<LessonComplete
    moduleId="rust-middle-module-4"
    lessonId="2-pool-migrations"
/>

Agora que o schema é versionado, chegou a hora de descobrir erros de SQL antes
de rodar: [Queries verificadas em compilação](./3-queries-compile-time.md).
