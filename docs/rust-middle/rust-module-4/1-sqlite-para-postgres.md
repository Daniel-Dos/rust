---
sidebar_position: 1
sidebar_label: 1. Do SQLite ao Postgres
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Do SQLite ao Postgres

## Objetivo

- trocar as features do `sqlx` de SQLite para Postgres;
- reconhecer as diferenças de dialeto e de tipos que quebram código migrado;
- conectar com `PgPool` e ler o `DATABASE_URL`.

<LessonFigure
    name="cargo"
    alt="Ferris carregando uma caixa de ferramentas, simbolizando a troca das ferramentas de SQLite para Postgres."
    caption="A API muda pouco; o dialeto, os tipos e a conexão mudam por baixo."
    size="small"
    align="right"
/>

O SQLite mora no mesmo processo da API: um arquivo, sem autenticação, sem
rede. O Postgres é outro processo, acessado por TCP, com usuário, senha,
banco, conexões concorrentes e um catálogo de tipos bem maior. O código do
domínio e das rotas não muda; o que muda está na configuração, no SQL e no
tratamento de erros.

## Features e conexão

No `Cargo.toml`, troque a feature `sqlite` por `postgres`. O runtime continua o
mesmo; as migrations, porém, agora são SQL específico de Postgres e passam a ser
aplicadas pela própria API, na inicialização, como você vê na aula 2:

```toml showLineNumbers
sqlx = { version = "0.9", default-features = false, features = [
    "runtime-tokio", "postgres", "migrate", "macros",
] }
```

Em SQLite a URL era um caminho de arquivo (`sqlite://catalogo.db`). Em
Postgres é uma URL com usuário, senha, host, porta e banco:

```bash showLineNumbers
DATABASE_URL=postgres://catalogo:catalogo@localhost:5432/catalogo
```

Em produção a URL vem do ambiente, nunca do código. Se a senha tiver
caracteres especiais, codifique-os na URL (por exemplo, `@` vira `%40`).

## O diálogo do `compose.yaml`

O `compose.yaml` do básico já tinha o Postgres em um profile opcional. Agora
ele passa a ser o banco padrão, com volume e healthcheck:

```yaml showLineNumbers
services:
  db:
    image: postgres:17-alpine
    environment:
      POSTGRES_DB: catalogo
      POSTGRES_USER: catalogo
      POSTGRES_PASSWORD: catalogo
    ports:
      - "5432:5432"
    volumes:
      - catalogo-pg:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U catalogo -d catalogo"]
      interval: 5s
      timeout: 3s
      retries: 10

volumes:
  catalogo-pg:
```

A API deve subir depois que o healthcheck passar (`depends_on` com
`condition: service_healthy`). Caso contrário, a primeira tentativa de conexão
falha enquanto o Postgres ainda está inicializando.

## O que muda no SQL

As diferenças que aparecem primeiro em uma migração de SQLite para Postgres:

| Assunto | SQLite | Postgres |
| --- | --- | --- |
| Placeholders | `?` | `$1`, `$2`, ... |
| Chave autoincremento | `INTEGER PRIMARY KEY AUTOINCREMENT` | `BIGINT GENERATED ALWAYS AS IDENTITY` |
| Texto | `TEXT` | `TEXT` |
| Inteiro | `INTEGER` (até 64 bits) | `INTEGER` (32 bits), `BIGINT` (64 bits) |
| Dinheiro | `INTEGER` em centavos | `BIGINT` em centavos (ou `NUMERIC` para fração) |
| Data e hora | `TEXT` ou Unix epoch | `TIMESTAMPTZ` |
| JSON | `TEXT` com `json()` | `JSONB` |
| Conflito de escrita | um escritor por vez | vários escritores com MVCC |

Use `BIGINT` para valores que podem passar de 2 bilhões (preço em centavos,
por exemplo) e `INTEGER` para contadores pequenos. O Rust acompanha:
`BIGINT` vira `i64`, `INTEGER` vira `i32`, `TEXT` vira `String`, `BOOLEAN`
vira `bool` e `JSONB` vira `serde_json::Value` (com a feature `json`) ou um
tipo próprio. `TIMESTAMPTZ` precisa de uma feature de data, como `chrono` ou
`time`.

`RETURNING` e `ON CONFLICT` existem nos dois bancos, mas detalhes como
`ON CONFLICT (coluna) DO UPDATE`, `EXCLUDED` e `FOR UPDATE` são do Postgres e
aparecem nas aulas 4 e 5.

## O schema do catálogo

O primeiro migration do `catalogo-api` em Postgres cria os produtos com os
tipos certos:

```sql showLineNumbers
-- migrations/0001_criar_produtos.sql
CREATE TABLE produtos (
    sku TEXT PRIMARY KEY,
    nome TEXT NOT NULL,
    preco_centavos BIGINT NOT NULL
        CONSTRAINT produtos_preco_positivo CHECK (preco_centavos > 0),
    estoque INTEGER NOT NULL DEFAULT 0
        CONSTRAINT produtos_estoque_nao_negativo CHECK (estoque >= 0),
    tags JSONB NOT NULL DEFAULT '[]'::jsonb,
    criado_em TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

E o segundo cria os pedidos, com chave estrangeira nomeada:

```sql showLineNumbers
-- migrations/0002_criar_pedidos.sql
CREATE TABLE pedidos (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    sku TEXT NOT NULL
        CONSTRAINT pedidos_sku_fk REFERENCES produtos(sku) ON DELETE RESTRICT,
    quantidade INTEGER NOT NULL
        CONSTRAINT pedidos_quantidade_positiva CHECK (quantidade > 0),
    criado_em TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX pedidos_sku_idx ON pedidos (sku);
```

Nomear as constraints (`CONSTRAINT nome ...`) não é preciosismo: na aula 5
você vai usar esse nome para distinguir um SKU duplicado de uma referência
inválida.

Para acompanhar os exemplos, carregue três produtos de exemplo depois das
migrations:

```sql showLineNumbers
INSERT INTO produtos (sku, nome, preco_centavos, estoque, tags) VALUES
    ('SKU-001', 'Camiseta', 4990, 10, '["verao"]'),
    ('SKU-002', 'Caneca', 2590, 5, '["presente"]'),
    ('SKU-003', 'Caderno', 1890, 0, '[]');
```

## Consultando com `PgPool`

O tipo do pool passa de `SqlitePool` para `PgPool`. O resto da consulta em
runtime é quase igual ao que você já escreveu:

<InteractiveCodeSnippet
    src="code/mod14/postgres-pool.rs"
    allowExecute={false}
    allowEdit={false} />

Com o banco migrado e os dados de exemplo, a saída é:

```text
SKU-001 | Camiseta | 4990 centavos
SKU-002 | Caneca | 2590 centavos
SKU-003 | Caderno | 1890 centavos
```

Sobre os placeholders: `$1` é posicional, e o `sqlx` casa cada parâmetro pela
ordem em que os `.bind(...)` são chamados (ou pela ordem dos parâmetros nas
macros da aula 3).

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| `no pg_hba.conf entry` | host ou usuário errado na URL | confira usuário, banco e host |
| `connection refused` | Postgres não está no ar | suba o container e espere o healthcheck |
| `column "..." does not exist` | migration não aplicada | suba a API (aula 2) para aplicar o schema antes de consultar |
| `error deserializing` | tipo Rust não casa com a coluna | `BIGINT` com `i64`, `INTEGER` com `i32` |
| `the trait bound ... is not satisfied` | feature errada no `Cargo.toml` | troque `sqlite` por `postgres` |
| `type "jsonb" does not exist` | banco não é Postgres | confira a `DATABASE_URL` ativa |

## Resumo

- Postgres é processo separado: URL com usuário e senha, feature `postgres`;
- placeholders `$1`, `BIGINT` para valores grandes, `JSONB` e `TIMESTAMPTZ`
  para dados ricos;
- `PgPool` substitui `SqlitePool` mantendo a mesma API de consulta em runtime;
- constraints nomeadas desde a primeira migration facilitam o mapeamento de
  erros mais adiante.

<LessonComplete
    moduleId="rust-middle-module-4"
    lessonId="1-sqlite-para-postgres"
/>

A seguir você configura o pool com cuidado e aplica as migrations pelo código
sem sustos: [Pool e migrations no código](./2-pool-migrations.md).
