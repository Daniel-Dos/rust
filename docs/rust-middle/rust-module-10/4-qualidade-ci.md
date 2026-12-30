---
sidebar_position: 4
sidebar_label: 4. Qualidade e cobertura em CI
---

import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Qualidade e cobertura em CI

## Objetivo

- organizar o pipeline em jobs com feedback rápido e responsabilidades claras;
- rodar testes de integração em CI com Postgres e Redis como serviços do job;
- usar matriz para cobrir um toolchain fixo e a versão estável;
- medir cobertura com `cargo llvm-cov` sem transformar número em meta cega;
- integrar `cargo deny` e auditoria agendada à política de segurança;
- aplicar cache, concorrência, permissões mínimas e limites de tempo.

<LessonFigure
    name="corrida"
    alt="Ferris atravessando uma esteira de etapas paralelas com placas de formatação, testes, cobertura e segurança, até a linha de chegada do merge."
    caption="Jobs paralelos dão feedback rápido; cada um tem uma responsabilidade."
    size="small"
    align="right"
/>

O Módulo 09 do básico mostrou o workflow mínimo com `fmt`, `clippy` e `test`,
e o Módulo 07 desta trilha configurou `cargo deny`. Aqui o foco é o que muda
quando o projeto tem banco, cache, feature de integração e uma esteira de
entrega: os jobs precisam de serviços de apoio, a matriz precisa cobrir mais de
um toolchain e a cobertura precisa refletir também os testes de integração.

O objetivo do pipeline não é ter muitos jobs. É ter portões confiáveis, rápidos
e baratos o bastante para que ninguém pense em contorná-los.

## Desenho do pipeline

```mermaid
flowchart LR
    PR["Push ou pull request"] --> Q["Qualidade: fmt e clippy"]
    PR --> T["Testes: matriz e servicos"]
    PR --> C["Cobertura: llvm-cov"]
    PR --> S["Seguranca: cargo deny"]
    Q --> M["Merge liberado"]
    T --> M
    C --> M
    S --> M
    Cron["Agenda semanal"] --> A["Advisories novos"]
    A --> D["Alerta para o time"]
```

Cada job tem um papel:

- **qualidade:** formatação e lints, sem serviços, termina em segundos;
- **testes:** matriz de toolchains, com Postgres e Redis de serviço, roda a
  suíte inteira com `--all-features`;
- **cobertura:** gera LCOV e aplica o piso de cobertura, também com serviços se
  a feature de integração participar;
- **segurança:** `cargo deny` em todo pull request e auditoria agendada para
  capturar advisory novo em dependência que não mudou.

Jobs independentes rodam em paralelo. O job de qualidade falha primeiro e dá o
feedback mais rápido, mas os outros não ficam esperando por ele.

## Base do workflow

Comece com permissões mínimas, concorrência para cancelar execuções antigas da
mesma branch e limite de tempo em cada job:

```yaml showLineNumbers
name: CI

on:
  push:
    branches: [main]
  pull_request:
  schedule:
    - cron: "0 6 * * 1"
  workflow_dispatch:

permissions:
  contents: read

concurrency:
  group: ci-${{ github.ref }}
  cancel-in-progress: true

env:
  CARGO_TERM_COLOR: always
  RUST_BACKTRACE: 1
```

- `permissions: contents: read` aplica o menor privilégio; quem precisa publicar
  imagem ou acessar nuvem declara permissão no próprio job.
- `concurrency` cancela o run anterior quando um push novo chega na mesma
  branch, evitando gastar CI com commit velho.
- `schedule` é opcional aqui porque a auditoria de segurança também tem gatilho
  agendado; em projeto pequeno, basta o job de segurança rodar no `schedule`.

## Qualidade: formatação e lints

```yaml showLineNumbers
jobs:
  qualidade:
    runs-on: ubuntu-latest
    timeout-minutes: 15
    steps:
      - uses: actions/checkout@v4

      - name: Instala Rust 1.100
        uses: dtolnay/rust-toolchain@master
        with:
          toolchain: "1.100"
          components: rustfmt, clippy

      - name: Cache do Cargo
        uses: Swatinem/rust-cache@v2

      - name: Formatação
        run: cargo fmt --all -- --check

      - name: Lint
        run: cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Use o toolchain fixo da referência do curso (`1.100`) no job principal. Rodar
`--all-targets --all-features` evita a surpresa de uma feature de teste que
quebra o lint mas não era compilada antes. O `Swatinem/rust-cache@v2` usa
`Cargo.lock`, toolchain e perfis na chave automaticamente; não invente uma chave
manual que ignore o lockfile.

## Testes com serviços

O job de testes usa `strategy.matrix` para validar o toolchain fixo e o estável
atual, e `services` para subir Postgres e Redis com health check:

```yaml showLineNumbers
  testes:
    runs-on: ubuntu-latest
    timeout-minutes: 20
    strategy:
      fail-fast: false
      matrix:
        rust: ["1.100", "stable"]
    services:
      postgres:
        image: postgres:17-alpine
        env:
          POSTGRES_USER: catalogo
          POSTGRES_PASSWORD: catalogo
          POSTGRES_DB: catalogo
        ports:
          - 5432:5432
        options: >-
          --health-cmd "pg_isready -U catalogo -d catalogo"
          --health-interval 5s
          --health-timeout 3s
          --health-retries 10
      redis:
        image: redis:8-alpine
        ports:
          - 6379:6379
        options: >-
          --health-cmd "redis-cli ping"
          --health-interval 5s
          --health-timeout 3s
          --health-retries 10
    env:
      DATABASE_URL: postgres://catalogo:catalogo@127.0.0.1:5432/catalogo
      REDIS_URL: redis://127.0.0.1:6379/
    steps:
      - uses: actions/checkout@v4

      - name: Instala Rust
        uses: dtolnay/rust-toolchain@master
        with:
          toolchain: ${{ matrix.rust }}

      - name: Cache do Cargo
        uses: Swatinem/rust-cache@v2
        with:
          key: ${{ matrix.rust }}

      - name: Testes com integração
        run: cargo test --workspace --all-features
```

Três detalhes importam:

- **`--all-features`** liga a feature `integration`; sem isso, os testes de
  banco e Redis são pulados silenciosamente e o job verde não prova nada.
- **health check no serviço** garante que o banco está pronto antes do primeiro
  teste. Sem isso, o teste tenta conectar em um Postgres que ainda está
  inicializando.
- **`fail-fast: false`** mostra todos os resultados da matriz, útil para saber
  se a quebra é específica da versão estável.

Se o projeto usar migrations versionadas no banco de teste, rode-as depois de
instalar o `sqlx-cli` e antes dos testes: `sqlx migrate run --source
crates/catalogo-api/migrations`. No exemplo deste módulo, o próprio teste cria
um schema de fixture, então não há migrations para aplicar.

## Cobertura como sinal

O job de cobertura é parecido com o de testes, mas instala `llvm-tools-preview`, o
`cargo llvm-cov` e aplica um piso. Reaproveite o mesmo bloco `services` do job
de testes, porque `--all-features` inclui a integração:

```yaml showLineNumbers
  cobertura:
    runs-on: ubuntu-latest
    timeout-minutes: 20
    services:
      postgres:
        image: postgres:17-alpine
        env:
          POSTGRES_USER: catalogo
          POSTGRES_PASSWORD: catalogo
          POSTGRES_DB: catalogo
        ports:
          - 5432:5432
        options: >-
          --health-cmd "pg_isready -U catalogo -d catalogo"
          --health-interval 5s
          --health-timeout 3s
          --health-retries 10
      redis:
        image: redis:8-alpine
        ports:
          - 6379:6379
        options: >-
          --health-cmd "redis-cli ping"
          --health-interval 5s
          --health-timeout 3s
          --health-retries 10
    env:
      DATABASE_URL: postgres://catalogo:catalogo@127.0.0.1:5432/catalogo
      REDIS_URL: redis://127.0.0.1:6379/
    steps:
      - uses: actions/checkout@v4

      - name: Instala Rust 1.100
        uses: dtolnay/rust-toolchain@master
        with:
          toolchain: "1.100"
          components: llvm-tools-preview

      - name: Cache do Cargo
        uses: Swatinem/rust-cache@v2

      - name: Instala cargo-llvm-cov
        uses: taiki-e/install-action@cargo-llvm-cov

      - name: Cobertura com piso
        run: |
          cargo llvm-cov --workspace --all-features \
            --lcov --output-path lcov.info \
            --fail-under-lines 75

      - name: Publica artefato
        uses: actions/upload-artifact@v4
        with:
          name: cobertura
          path: lcov.info
```

O `cargo-llvm-cov` já exclui por padrão diretórios `tests/`, `examples/` e
arquivos `tests.rs` e `*-tests.rs` do relatório, então o número não é inflado
pelo próprio código de teste. O piso deve começar abaixo do atual e subir aos
poucos; um portão que falha em todo PR é desligado em duas semanas.

Cobertura de linha é um sinal, não uma prova de qualidade. Prefira olhar a
cobertura das mudanças do PR e dos módulos de regra de negócio. Se quiser
cobertura de branch, saiba que no `cargo-llvm-cov` ela ainda é instável e exige
nightly; não é algo para colocar como portão obrigatório no curso.

## Segurança e auditoria

O job de segurança usa o `deny.toml` do Módulo 07. Rodar em todo pull request
impede que uma dependência vulnerável entre no `Cargo.lock`; rodar por agenda
pega advisories divulgados depois, sem nenhuma mudança no seu código:

```yaml showLineNumbers
  seguranca:
    runs-on: ubuntu-latest
    timeout-minutes: 10
    steps:
      - uses: actions/checkout@v4

      - name: Auditoria de dependências
        uses: EmbarkStudios/cargo-deny-action@v2.1.5
        with:
          command: check
```

O `cargo deny` e o `cargo audit` leem o `Cargo.lock`. Por isso o lockfile
deve estar versionado. Se o job agendado falhar, abra um chamado ou issue com a
versão afetada e o prazo de correção definido pela política do time. Ignorar
advisory sem justificativa e prazo esconde exatamente o risco que a auditoria
existe para mostrar.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| job verde sem rodar testes de banco | feature `integration` desligada | use `--all-features` ou `--features integration` |
| teste de integração falha ao conectar | serviço sem health check ou porta diferente | configure `options` com health check e confira `ports` |
| `clippy` passa local e falha no CI | CI roda `--all-targets --all-features` | rode a mesma linha localmente antes do push |
| cobertura conta testes | padrão de exclusão alterado | preserve os padrões do `cargo-llvm-cov` ou revise o regex |
| piso de cobertura quebra todo PR | limite acima do valor atual | comece abaixo e suba com o tempo |
| cache não acelera | chave manual ignorando `Cargo.lock` | deixe a action gerar a chave ou use o lockfile nela |
| auditoria só falha no merge | advisory novo em dependência antiga | mantenha o job agendado e trate o alerta |
| workflow demora em PR com vários pushes | execuções antigas continuam | use `concurrency` com `cancel-in-progress` |
| permissão ampla demais | `write-all` no topo do arquivo | declare `contents: read` e permissões por job |

## Resumo

- Separe qualidade, testes, cobertura e segurança em jobs paralelos com
  responsabilidade clara.
- `services` com health check fornece Postgres e Redis reais ao job de
  integração.
- Matriz cobre toolchain fixo e estável; `--all-features` liga a integração.
- `cargo llvm-cov` mede cobertura com piso realista; cobertura é sinal, não
  meta absoluta.
- `cargo deny` bloqueia dependência problemática no PR, e o agendamento captura
  advisory novo.
- Concorrência, cache, timeouts e permissões mínimas mantêm o pipeline rápido,
  barato e barulhento só quando deve.

Com os portões de qualidade em vigor, falta transformar build aprovado em
entrega repetível: [Entrega contínua e operação](./5-entrega-operacao.md).

<LessonComplete
    moduleId="rust-middle-module-10"
    lessonId="4-qualidade-ci"
/>
