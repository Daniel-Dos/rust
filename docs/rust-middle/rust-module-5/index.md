---
sidebar_position: 0
sidebar_label: Arquitetura e serde avançado
pagination_label: 'Trilha intermediária: Módulo 05'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Arquitetura e `serde` avançado

Até aqui o `catalogo-api` cresceu: ganhou Postgres, pool, migrations, queries
verificadas e transações. O próximo risco não é falta de recurso, é falta de
fronteira. Quando handler, validação, SQL e configuração moram no mesmo lugar,
cada mudança espalha efeito colateral e cada teste precisa de banco.

Este módulo separa o domínio da infraestrutura, transforma a configuração em
um tipo validado na subida e usa o `serde` para controlar o contrato JSON sem
contaminar as regras de negócio.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="quadro-negro"
    alt="Ferris desenhando camadas de uma arquitetura em um quadro-negro, com setas apontando para o núcleo de domínio."
    caption="Dependências apontam para dentro; detalhes ficam na borda."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/intermediario/mod15`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/mod15)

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

- separar domínio, aplicação, infraestrutura e apresentação no `catalogo-api`;
- definir portas com traits e montar o grafo de dependências em um composition
  root explícito;
- dominar atributos avançados de `serde`: renomes, aliases, `flatten`,
  `try_from`/`into` e comportamento por formato;
- carregar configuração tipada por arquivo e ambiente, sem segredos no código;
- mapear erros de cada camada para respostas HTTP sem vazar detalhes internos;
- responder no formato Problem Details (RFC 9457).

## Aulas

1. [Camadas e domínio puro](./1-camadas-dominio.md): o que pertence ao núcleo,
   o que é detalhe e como o DTO se converte em tipo validado.
2. [Composition root](./2-composition-root.md): portas, adaptadores e injeção
   de dependência explícita no `main`.
3. [`serde` avançado](./3-serde-avancado.md): `flatten`, renomes, aliases,
   validação com `try_from` e o mesmo tipo em JSON e TOML.
4. [Configuração tipada](./4-configuracao-tipada.md): precedência entre
   defaults, arquivos por ambiente, `local.toml` e variáveis de ambiente, com
   segredos mascarados.
5. [Erros por camada](./5-erros-por-camada.md): da violação de domínio ao
   `IntoResponse`, sem expor causa interna.
6. [Laboratório](./6-laboratorio.md) (opcional): quatro etapas cumulativas que
   reorganizam o `catalogo-api` em camadas.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## Como executar os exemplos

Os exemplos marcados com **Run** usam só a biblioteca padrão, `serde` e
`serde_json`, então rodam no Rust Playground. Os que dependem de `axum`,
`sqlx`, `config` ou `toml` aparecem sem o botão Executar; rode-os no workspace
do projeto.

```toml showLineNumbers
# crates/catalogo-core/Cargo.toml
[dependencies]
serde = { version = "1", features = ["derive"] }
```

```toml showLineNumbers
# crates/catalogo-api/Cargo.toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
sqlx = { version = "0.9", default-features = false, features = [
    "runtime-tokio", "postgres", "migrate", "macros",
] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
config = { version = "0.15", default-features = false, features = ["toml"] }
thiserror = "2"
anyhow = "1"
tracing = "0.1"
```

## Pré-requisitos

Os módulos anteriores da trilha
([01](../rust-module-1/index.md), [02](../rust-module-2/index.md),
[03](../rust-module-3/index.md) e [04](../rust-module-4/index.md)) e o
[Módulo 10 do básico](../../rust-basic/rust-module-10/index.md), onde o
workspace `catalogo` e o `axum` apareceram pela primeira vez.

## O que vem depois

O [Módulo 06: Mensageria com RabbitMQ e SQS](../rust-module-6/index.md) coloca
a importação do catálogo em uma fila com confirmação, retry e DLQ. Consulte
também a [ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).
