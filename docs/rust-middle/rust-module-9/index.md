---
sidebar_position: 0
sidebar_label: Cache, Redis e resiliência
pagination_label: 'Trilha intermediária: Módulo 09'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Cache, Redis e resiliência

O `catalogo-api` já tem Postgres, domínio separado, configuração, mensageria e
uma fronteira segura. Agora a leitura de produtos precisa responder rápido sem
levar o banco junto. A solução comum é um cache, e o lugar mais comum para ele
é o Redis. O risco também é comum: quando o cache cai, a API inteira cai junto
se cada leitura depender dele.

Este módulo ensina o que guardar no cache, como usar Redis com o crate
`redis`, como invalidar de forma previsível e como tratar o cache como uma
dependência opcional. Você vai implementar cache-aside com TTL, circuit
breaker, bulkhead, fallback para o banco e testes contra um Redis real.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="rapido"
    alt="Ferris correndo ao lado de um banco de dados e de uma camada de cache, representando leituras mais rápidas sem perder a fonte de verdade."
    caption="Cache acelera a leitura; o banco continua sendo a verdade."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/intermediario/mod29`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/mod29)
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

- escolher estratégia de cache, TTL e invalidação sem transformar o cache em
  fonte de verdade;
- conectar ao Redis com `redis` assíncrono, usar comandos, pipeline e scripts
  Lua com chaves versionadas;
- aplicar cache-aside no `catalogo-api`, invalidar na escrita e evitar cache
  stampede e cache negativo perigoso;
- proteger a API com timeout, circuit breaker, bulkhead e fallback quando o
  Redis ou outra dependência falha;
- medir hits, misses e erros, testar contra Redis real com isolamento e operar
  o Redis com política de memória e limites claros.

## Aulas

1. [Fundamentos de cache](./1-cache-fundamentos.md): cache-aside, TTL,
   invalidação, hit ratio, cache negativo e stampede.
2. [Redis na prática](./2-redis-comandos.md): conexão com `redis`, comandos,
   TTL, hash, `SET NX`, pipeline e Lua.
3. [Cache distribuído no catálogo](./3-cache-distribuido.md): chaves
   versionadas, JSON, invalidar na escrita, listas e paginação.
4. [Resiliência e degradação](./4-resiliencia-falhas.md): timeout, circuit
   breaker, bulkhead, fallback e health checks.
5. [Observabilidade e testes](./5-observabilidade-testes.md): métricas,
   tracing, testes com Redis real, isolamento e operação.
6. [Laboratório](./6-laboratorio.md) (opcional): cache com degradação graciosa
   em quatro etapas cumulativas.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O fluxo é o de leitura de catálogo com escrita invalidando o cache:

1. `GET /produtos/{sku}` tenta primeiro o Redis com uma chave versionada, como
   `catalogo:v1:produto:SKU-010`.
2. Em um hit, o JSON volta do Redis e o banco não é consultado. Em um miss, o
   repositório busca no Postgres e o resultado é gravado no Redis com TTL mais
   um jitter pequeno.
3. `PUT /produtos/{sku}` grava no Postgres e, depois do commit, remove a chave
   do Redis. Se a remoção falhar, o TTL continua sendo a rede de segurança.
4. Quando o Redis fica lento ou fora do ar, a leitura do produto não falha: o
   timeout estoura, o circuit breaker abre e o fallback consulta o Postgres.
5. Métricas registram hits, misses, erros e fallbacks. Testes rodam contra um
   Redis real com prefixo próprio e apagam apenas as chaves que criaram.

## Infraestrutura local

Os exemplos com `redis`, `tokio` e `serde` **não rodam no Rust Playground**.
O laboratório precisa apenas de um Redis real rodando em container:

```bash showLineNumbers
docker run --name catalogo-redis -d -p 6379:6379 redis:8-alpine
docker exec catalogo-redis redis-cli ping
```

A saída esperada do `ping` é `PONG`. Se o container já existir, use
`docker start catalogo-redis`. Exporte a URL usada pelos exemplos:

```bash showLineNumbers
export REDIS_URL=redis://127.0.0.1:6379/
```

Os valores padrão dos exemplos já apontam para `redis://127.0.0.1:6379/`, e
nenhum deles usa senha local. Em produção, a URL e a senha vêm do gerenciador
de segredos do ambiente.

## Dependências do módulo

As versões foram validadas para o curso: `redis` 1.8 com as features
`tokio-comp` e `connection-manager`, `tokio` 1, `serde` 1 e `serde_json` 1.

```toml showLineNumbers
[package]
name = "mod9-lab"
version = "0.1.0"
edition = "2024"

[dependencies]
tokio = { version = "1", features = [
    "macros", "rt-multi-thread", "sync", "time",
] }
redis = { version = "1.8", features = [
    "tokio-comp", "connection-manager",
] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

Para os exemplos de observabilidade, adicione também `tracing` e
`tracing-subscriber`:

```toml showLineNumbers
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["fmt", "env-filter"] }
```

## Pré-requisitos

Os módulos anteriores da trilha
([01](../rust-module-1/index.md), [02](../rust-module-2/index.md),
[03](../rust-module-3/index.md), [04](../rust-module-4/index.md),
[05](../rust-module-5/index.md), [06](../rust-module-6/index.md),
[07](../rust-module-7/index.md) e
[08](../rust-module-8/index.md)) e o
[Módulo 10 do básico](../../rust-basic/rust-module-10/index.md). O módulo
reaproveita timeout e retry do Módulo 02, queries e transações do Módulo 04,
composition root do Módulo 05, shutdown do Módulo 06, logs do Módulo 07 e
medição do Módulo 08. `redis` entra pela primeira vez aqui.

## O que vem depois

O Módulo 10: Testes avançados e entrega contínua está disponível (veja o
[índice do módulo](../rust-module-10/index.md)) e fecha a trilha intermediária,
usando o cache e a resiliência deste módulo nos testes de integração e na
entrega. Depois dele vem o [projeto final opcional](../projeto-final.md), que
integra tudo em um serviço em produção e não bloqueia o certificado. Consulte
também a [ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e
o [certificado do curso intermediário](../certificado.md).
