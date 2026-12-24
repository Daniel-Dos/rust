---
sidebar_position: 2
sidebar_label: 2. Pool, conexões e migrations
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Pool, conexões e migrations

## Objetivo

- entender o que o pool empresta e quando uma conexão nova é aberta;
- ajustar `PgPoolOptions` para o tamanho e a latência esperados;
- aplicar migrations com `sqlx::migrate!` e evoluir o schema sem quebrar a API.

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

Com as migrations já aplicadas, a saída é:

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

## Migrations: schema como código

O `sqlx` lê a pasta `migrations/`, ordena pelo nome numérico e aplica apenas
o que ainda não está registrado na tabela `_sqlx_migrations`:

```text
migrations/
├── 0001_criar_produtos.sql
└── 0002_criar_pedidos.sql
```

Cada arquivo tem um checksum. Se você editar uma migration já aplicada, o
`sqlx` recusa rodar (`VersionMismatch`): o banco já conhece outro conteúdo
para aquela versão. A regra é imutável: **migration aplicada não se edita;
cria-se a próxima**.

No código, `sqlx::migrate!("./migrations")` embute os arquivos no binário em
tempo de compilação. O caminho é relativo à raiz do crate que contém a macro.
Rode as migrations uma vez na inicialização, antes de aceitar tráfego:

```rust showLineNumbers
sqlx::migrate!("./migrations").run(&pool).await?;
```

No Postgres, o migrator usa um advisory lock (`pg_advisory_lock`), então duas
réplicas subindo ao mesmo tempo não aplicam a mesma migration duas vezes: uma
espera a outra terminar. O schema muda em transação (`BEGIN`/`COMMIT`), o que
é uma vantagem do Postgres sobre bancos que não têm DDL transacional.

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
| `pending migration` | código novo subiu sem rodar `migrate` | rode as migrations na subida da API |
| `timeout` ao adquirir conexão | pool esgotado por conexões presas ou consultas lentas | reduza transação longa e dimensione o pool |
| `too many connections` | `max_connections` do pool maior que o do banco | ajuste o teto ou use um pooler |
| migration não aparece | arquivo fora de `migrations/` ou nome sem prefixo numérico | use `NNNN_descricao.sql` |
| `migrate!` não acha a pasta | caminho relativo ao crate errado | confira o `Cargo.toml` do crate que chama a macro |

## Resumo

- O pool empresta conexões; ele mesmo é `Clone` barato e vive no `AppState`.
- Dimensione `max_connections` olhando o limite do Postgres e o número de
  réplicas, não valores copiados.
- Migrations são imutáveis depois de aplicadas e rodam na inicialização.
- Evolua schema com expand/contract para não quebrar a versão em execução.

<LessonComplete
    moduleId="rust-middle-module-4"
    lessonId="2-pool-migrations"
/>

Agora que o schema é versionado, chegou a hora de descobrir erros de SQL antes
de rodar: [Queries verificadas em compilação](./3-queries-compile-time.md).
