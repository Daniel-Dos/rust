---
sidebar_position: 0
sidebar_label: Performance e profiling
pagination_label: 'Trilha intermediária: Módulo 08'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Performance e profiling

O `catalogo-api` já tem domínio separado, Postgres, importação assíncrona,
mensageria e uma fronteira segura. Agora a pergunta muda: para onde vai o tempo
e a memória quando o pipeline de importação processa um lote grande do
catálogo?

Este módulo ensina a medir antes de mexer no código. Você vai montar um
benchmark confiável com `criterion`, ler um perfil de CPU e de alocações,
enxugar clones e bloqueios escondidos no `async`, aplicar `rayon` só onde
compensa e fechar com um perfil de release com LTO validado por medição. O
laboratório faz isso em um pipeline de importação em memória, sem Postgres,
RabbitMQ nem serviços externos.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="rapido"
    alt="Ferris correndo ao lado de um cronômetro e de um gráfico de barras, representando a medição de desempenho antes de otimizar."
    caption="Otimizar sem medir é chute com aparência de engenharia."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/intermediario/mod18`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/mod18)

Os exemplos de `lets-rust-codigo` deste módulo são isolados e não alteram o
workspace do Módulo 10; a evolução do `catalogo-api` é feita no seu projeto
seguindo a seção **Aplicando no `catalogo-api`** do laboratório.

O estado final enxuto dessa evolução, no domínio `catalogo`, está no
workspace acumulado
[`lets-rust-codigo/intermediario/catalogo-api`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/catalogo-api)
([evolução por módulo](https://github.com/Daniel-Dos/lets-rust-codigo/blob/main/intermediario/catalogo-api/docs/evolucao.md)).

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- escrever benchmarks estatísticos com `criterion`, entendendo warm-up,
  amostras, intervalo de confiança e o papel de `black_box`;
- escolher e usar a ferramenta de profiling certa para CPU, alocações e
  runtime assíncrono, lendo um flame graph sem se enganar;
- encontrar alocações, clones e bloqueios escondidos em código `async` e
  corrigi-los com empréstimos, capacidade e `spawn_blocking`;
- aplicar `rayon` em fases CPU-bound, medir o ganho e reconhecer quando o
  paralelismo não compensa;
- configurar perfis de Cargo com LTO, `codegen-units` e símbolos de debug, e
  validar a otimização com o mesmo resultado funcional e menos alocações.

## Aulas

1. [Medir antes de otimizar](./1-medir-antes-criterion.md): custo de otimizar
   sem medir, `criterion`, warm-up, amostras, `black_box` e baselines.
2. [Profiling, flame graphs e counters](./2-profiling-flamegraph-counters.md):
   CPU versus wall time, release com símbolos, `perf`, `samply`, `pprof`,
   `dhat`, leitura de flame graph e métricas do Tokio.
3. [Alocações, clones e bloqueios em async](./3-alocacoes-clones-async.md):
   `String`/`Vec` em excesso, `Cow` e `&str`, `Arc<Mutex>` atravessando
   `.await`, blocking dentro do runtime e backpressure.
4. [Paralelismo com rayon](./4-paralelismo-rayon.md): `par_iter`, work
   stealing, granularidade, lei de Amdahl, `spawn_blocking` e quando não usar.
5. [Release, LTO e pós-otimização](./5-release-lto-medicao.md): perfis do
   Cargo, `opt-level`, LTO, `codegen-units`, `strip`, `target-cpu=native` e
   validação depois da mudança.
6. [Laboratório](./6-laboratorio.md) (opcional): pipeline de importação do
   catálogo em memória em quatro etapas cumulativas, com medição antes e
   depois.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O laboratório usa só CPU e memória, mas o formato é o mesmo do serviço real:

1. Um lote sintético de linhas CSV do catálogo é gerado a partir de uma
   semente fixa. Cada linha traz SKU, nome, categoria, preço em centavos e
   estoque.
2. O pipeline faz parse, rejeita linhas inválidas, agrega por categoria e
   calcula um checksum sobre os registros aceitos.
3. A primeira versão é propositalmente ingênua: aloca em cada etapa, coleta
   vetores intermediários e clona `String`s.
4. O diagnóstico mostra o custo por fase e conta alocações e bytes. A
   otimização troca clones por empréstimos, elimina intermediários e usa
   `rayon` apenas no processamento CPU-bound.
5. A validação aceita apenas se o total, os rejeitados, o checksum e as
   categorias continuarem iguais, com menos alocações. O benchmark com
   `criterion` compara antes e depois, e o perfil de release com LTO fecha o
   ciclo.

## Infraestrutura local

Os exemplos com `criterion`, `tokio`, `rayon`, `pprof` e `dhat` **não rodam no
Rust Playground**, porque dependem de crates externas. Os exemplos sem
dependências rodam direto no editor interativo. O laboratório **não precisa de
Docker, Postgres nem RabbitMQ**: só de uma toolchain Rust com edition 2024.

Para medir código com o compilador otimizado, compile em release. Se quiser
perfis de CPU, instale uma das ferramentas na sua máquina Linux ou macOS:

```bash showLineNumbers
cargo install flamegraph
cargo install samply
```

No Linux, `perf` faz parte do pacote `linux-tools` da distribuição. O
`cargo flamegraph` usa `perf` por baixo; o `samply` funciona sem `perf` e abre o
perfil no Firefox Profiler.

## Dependências do módulo

As versões abaixo foram validadas para o curso: `criterion` 0.8.2 (MSRV 1.86),
`rayon` 1.12.0, `tokio` 1.55.0, `dhat` 0.3.3 e `pprof` 0.15.0.

```toml showLineNumbers
[package]
name = "mod8-lab"
version = "0.1.0"
edition = "2024"

[dependencies]
rayon = "1.12"

[dev-dependencies]
criterion = "0.8"

[[bench]]
name = "passo-1"
harness = false

[[bench]]
name = "passo-4"
harness = false

[profile.release]
lto = "thin"
codegen-units = 1
strip = true
```

Para os exemplos de `tokio`, `dhat` e `pprof`, adicione as features e crates
conforme a aula:

```toml showLineNumbers
[dependencies]
tokio = { version = "1", features = [
    "rt-multi-thread", "macros", "sync", "time",
] }
dhat = "0.3"
pprof = { version = "0.15", features = ["flamegraph"] }
```

## Pré-requisitos

Os módulos anteriores da trilha
([01](../rust-module-1/index.md), [02](../rust-module-2/index.md),
[03](../rust-module-3/index.md), [04](../rust-module-4/index.md),
[05](../rust-module-5/index.md), [06](../rust-module-6/index.md) e
[07](../rust-module-7/index.md)) e o
[Módulo 10 do básico](../../rust-basic/rust-module-10/index.md). Vale ter
fresco a amostra de `rayon` do Módulo 01, o runtime e `spawn_blocking` do
Módulo 02, e iteradores e ownership do básico. `criterion`, `dhat` e `pprof`
entram pela primeira vez aqui.

## O que vem depois

O Módulo 09: Cache, Redis e resiliência e o Módulo 10: Testes avançados e
entrega contínua estão disponíveis (veja o
[índice do Módulo 09](../rust-module-9/index.md) e o
[índice do Módulo 10](../rust-module-10/index.md)). Eles aplicam cache-aside,
Redis, circuit breaker e fallback ao mesmo `catalogo-api` e fecham a trilha com
testes confiáveis, qualidade em CI e entrega contínua. Depois deles vem o
[projeto final opcional](../projeto-final.md), que integra tudo em um serviço
de biblioteca em Postgres, com autenticação, auditoria, importação, mensageria
e performance medida. Ele não bloqueia o certificado. Consulte também a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).
