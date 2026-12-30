---
sidebar_position: 0
sidebar_label: Testes avançados e entrega contínua
pagination_label: 'Trilha intermediária: Módulo 10'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Testes avançados e entrega contínua

O `catalogo-api` já passou por Postgres, mensageria, segurança, profiling e
cache. A pergunta agora é diferente: como provar que ele continua correto
quando o ambiente muda, e como colocar uma nova versão em produção sem depender
de passos manuais?

Testes que dependem de hora real, dados compartilhados ou serviços instáveis
falham por motivo errado. Pipelines que só rodam `cargo test` deixam passar
formatação, lints, regressões de dependência e imagens que não sobem. Este
módulo fecha essas duas lacunas: primeiro confiabilidade de testes, depois
qualidade e entrega contínua.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro com uma lista de verificações de testes e etapas de entrega, revisando o caminho até produção."
    caption="Teste confiável é determinístico, isolado e repetível em CI."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/intermediario/mod30`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/mod30)
>
> **Estado final acumulado do `catalogo-api`:** [`lets-rust-codigo/intermediario/catalogo-api`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/catalogo-api) ([evolução por módulo](https://github.com/Daniel-Dos/lets-rust-codigo/blob/main/intermediario/catalogo-api/docs/evolucao.md))

Os exemplos de `lets-rust-codigo` deste módulo são isolados e não alteram o
workspace do Módulo 10 do básico. A evolução do `catalogo-api` é feita no seu
projeto seguindo a seção **Aplicando no `catalogo-api`** do laboratório; o
workspace acumulado em `lets-rust-codigo/intermediario/catalogo-api` mostra o
estado final enxuto dessa evolução, e a implementação integrada de referência
está em
[`desafio-final-rust/intermediario`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario).

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- escolher o nível certo de teste e torná-lo determinístico com relógio
  injetado, dados isolados e dependências falsas;
- testar integração contra Postgres e Redis reais com schema, prefixo e
  limpeza próprios, sem depender de ordem de execução;
- escrever property-based tests com `proptest`, validar contratos de `serde` e
  testar timeout e retry com tempo pausado no Tokio;
- montar um pipeline de qualidade com `fmt`, `clippy`, matriz de versões,
  cobertura com `cargo llvm-cov` e auditoria de dependências;
- entregar com imagem versionada, segredos por ambiente e OIDC, smoke test,
  rollback seguro e migração operacional com `sqlx migrate`.

## Aulas

1. [Estratégia, isolamento e determinismo](./1-estrategia-testes.md): níveis
   de teste, relógio injetado, fakes, dados únicos e execução paralela.
2. [Testes de integração com infraestrutura real](./2-integracao-infra.md):
   Postgres e Redis reais, feature gate, schema e prefixo isolados, limpeza.
3. [Propriedades, contratos e tempo pausado](./3-propriedades-tempo.md):
   `proptest`, roundtrip de `serde`, `start_paused`, timeout, retry e bordas.
4. [Qualidade e cobertura em CI](./4-qualidade-ci.md): `fmt`, `clippy`, matriz,
   cache, `cargo llvm-cov`, `cargo audit`/`cargo deny` e serviços no workflow.
5. [Entrega contínua e operação](./5-entrega-operacao.md): release, imagem
   multi-stage, GHCR, environments, OIDC, smoke test, rollback e `sqlx migrate`.
6. [Laboratório](./6-laboratorio.md) (opcional): testes confiáveis em quatro
   etapas cumulativas.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O fio condutor é uma mudança pequena no `catalogo-api`: um desconto promocional
no preço de um produto. O que muda é como o caminho é validado e entregue.

1. O preço depende de um relógio e de um repositório. Nos testes unitários, o
   relógio é fixo e o repositório é um fake com contador de consultas.
2. A leitura do produto no Postgres e o cache no Redis são testados contra
   serviços reais, com schema e prefixo próprios, apagados no fim.
3. Propriedades verificam invariantes como desconto que nunca aumenta o preço e
   normalização idempotente. O retry com backoff é testado com o relógio do
   Tokio pausado, sem `sleep` real.
4. O pipeline roda formatação, lints, testes, cobertura e auditoria. Testes de
   integração ficam atrás de uma feature e só rodam quando os serviços existem.
5. A tag dispara build da imagem, push para o GHCR, migração compatível, deploy
   em ambiente protegido, smoke test e rollback automático se a saúde falhar.

## Infraestrutura local

Os exemplos com `tokio`, `proptest`, `sqlx` e `redis` **não rodam no Rust
Playground**. Os testes unitários, de propriedades e de tempo pausado rodam sem
serviços externos. A integração e o laboratório pedem Postgres e Redis reais:

```bash showLineNumbers
docker run --name curso-pg -d \
  -e POSTGRES_USER=catalogo \
  -e POSTGRES_PASSWORD=catalogo \
  -e POSTGRES_DB=catalogo \
  -p 5432:5432 postgres:17-alpine

docker run --name curso-redis -d -p 6379:6379 redis:8-alpine
```

Confira os serviços e exporte as URLs:

```bash showLineNumbers
docker exec curso-pg pg_isready -U catalogo -d catalogo
docker exec curso-redis redis-cli ping

export DATABASE_URL=postgres://catalogo:catalogo@127.0.0.1:5432/catalogo
export REDIS_URL=redis://127.0.0.1:6379/
```

Se os containers já existirem, use `docker start curso-pg curso-redis`. Os
valores padrão dos exemplos apontam para essas URLs. Em CI, os mesmos serviços
sobem como containers do job com credenciais de teste.

## Dependências do módulo

As versões foram validadas para o curso: `tokio` 1 com a feature `test-util`,
`proptest` 1, `serde` 1, `serde_json` 1, `sqlx` 0.9.1 e `redis` 1.8. `sqlx` e
`redis` ficam opcionais, atrás da feature `integration`, para que
`cargo test` rode sem banco nem cache.

```toml showLineNumbers
[package]
name = "mod10-lab"
version = "0.1.0"
edition = "2024"

[features]
integration = ["dep:sqlx", "dep:redis"]

[dependencies]
proptest = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["full", "test-util"] }
sqlx = { version = "0.9.1", default-features = false, features = [
    "runtime-tokio", "postgres",
], optional = true }
redis = { version = "1.8", features = [
    "tokio-comp", "connection-manager",
], optional = true }
```

## Pré-requisitos

Os módulos anteriores da trilha
([01](../rust-module-1/index.md), [02](../rust-module-2/index.md),
[03](../rust-module-3/index.md), [04](../rust-module-4/index.md),
[05](../rust-module-5/index.md), [06](../rust-module-6/index.md),
[07](../rust-module-7/index.md), [08](../rust-module-8/index.md) e
[09](../rust-module-9/index.md)) e o
[Módulo 10 do básico](../../rust-basic/rust-module-10/index.md). O módulo
reaproveita timeouts e retry do Módulo 02, queries e transações do Módulo 04,
configuração e segredos do Módulo 05 e 07, medição do Módulo 08 e o Redis do
Módulo 09. `proptest` e `sqlx-cli` entram pela primeira vez aqui.

## O que vem depois

Com este módulo, a trilha intermediária está completa: **10 módulos** e 40
horas estimadas. Ela fecha o serviço do Módulo 10 do básico com testes
confiáveis, qualidade automatizada e uma entrega repetível. Depois dele vem o
[projeto final opcional](../projeto-final.md), que integra tudo em um serviço
em produção e não bloqueia o certificado. Consulte também a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).
