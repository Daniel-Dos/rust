---
sidebar_position: 0
sidebar_label: Postgres e sqlx
pagination_label: 'Trilha intermediária: Módulo 04'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Postgres e `sqlx`

No Módulo 10 do básico você criou o `catalogo-api` com SQLite, guardou o
schema em migrations aplicadas pelo `sqlx-cli` e usou `query_as` em runtime.
Este módulo troca o arquivo SQLite por um servidor Postgres de verdade e ensina
o que muda quando o banco é outro processo, com concorrência real, tipos
próprios e verificação de SQL em tempo de compilação. As migrations agora são
SQL específico de Postgres e aplicadas pela própria API.

O fio condutor continua o `catalogo-api`: o mesmo workspace, agora com
`DATABASE_URL` apontando para Postgres, migrations versionadas, queries
conferidas no build e erros do banco traduzidos na borda HTTP.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="owner"
    alt="Ferris segurando uma chave, símbolo de quem cuida dos dados; ao lado de um banco de dados Postgres."
    caption="Trocar de banco muda tipos, erros e o jeito de validar o SQL."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/intermediario/mod14`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/mod14)

Os exemplos de `lets-rust-codigo` deste módulo são isolados e não alteram o
workspace do Módulo 10; a evolução do `catalogo-api` é feita no seu projeto
seguindo a seção **Aplicando no `catalogo-api`** do laboratório. A implementação
integrada de referência está em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario).

O estado final enxuto dessa evolução, no domínio `catalogo`, está no
workspace acumulado
[`lets-rust-codigo/intermediario/catalogo-api`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/catalogo-api)
([evolução por módulo](https://github.com/Daniel-Dos/lets-rust-codigo/blob/main/intermediario/catalogo-api/docs/evolucao.md)).

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- migrar o código de SQLite para Postgres, ajustando dialeto, tipos e pool;
- dimensionar um `PgPool` e aplicar migrations de Postgres pelo código, com
  `sqlx::migrate!`, advisory lock e expand/contract;
- usar `query!` e `query_as!` para verificar SQL em tempo de compilação;
- gerar e versionar o cache offline (`.sqlx`) para compilar sem banco;
- escrever transações com `RETURNING`, `FOR UPDATE` e nível de isolamento
  adequado;
- fazer upsert com `ON CONFLICT` e mapear constraints e SQLSTATEs para status
  HTTP sem vazar detalhes do banco.

## Aulas

1. [Do SQLite ao Postgres](./1-sqlite-para-postgres.md): dialeto, tipos,
   `PgPool` e o compose.
2. [Pool e migrations no código](./2-pool-migrations.md): opções do pool,
   `sqlx::migrate!`, advisory lock e evolução de schema.
3. [Queries verificadas em compilação](./3-queries-compile-time.md): `query!`,
   `query_as!`, cache `.sqlx` e queries dinâmicas.
4. [Transações, isolamento e `RETURNING`](./4-transacoes-isolamento.md):
   commit, rollback, `FOR UPDATE`, níveis de isolamento e retry.
5. [Upserts, constraints e erros](./5-upserts-erros.md): `ON CONFLICT`, SQLSTATE
   e mapeamento na borda HTTP.
6. [Laboratório](./6-laboratorio.md) (opcional): migração do `catalogo-api`
   para Postgres em quatro etapas.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## Como executar os exemplos

Os exemplos usam `sqlx` 0.9 com um Postgres real, então **não rodam no Rust
Playground** e aparecem sem o botão Executar. Suba o banco do laboratório:

```bash showLineNumbers
docker run --name catalogo-pg -d \
  -e POSTGRES_USER=catalogo \
  -e POSTGRES_PASSWORD=catalogo \
  -e POSTGRES_DB=catalogo \
  -p 5432:5432 postgres:17-alpine

export DATABASE_URL=postgres://catalogo:catalogo@localhost:5432/catalogo
```

No `catalogo-api`, as dependências ficam:

```toml showLineNumbers
sqlx = { version = "0.9", default-features = false, features = [
    "runtime-tokio", "postgres", "migrate", "macros",
] }
```

## Pré-requisitos

Os módulos anteriores desta trilha
([01](../rust-module-1/index.md), [02](../rust-module-2/index.md) e
[03](../rust-module-3/index.md)), além do
[Módulo 10 do básico](../../rust-basic/rust-module-10/index.md), onde o
`axum`, o `sqlx` e o SQLite apareceram pela primeira vez. Você não precisa de
Docker para ler as aulas, mas vai precisar dele para rodar os exemplos e o
laboratório.

## O que vem depois

O [Módulo 05: Arquitetura e serde avançado](../rust-module-5/index.md)
reorganiza o `catalogo-api` em camadas, aprofunda o `serde` e leva a
configuração para fora do código. O banco em Postgres montado aqui é o ponto
de partida.
