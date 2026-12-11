---
sidebar_position: 6
sidebar_label: Cobertura e CI
---

import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Cobertura e CI

Testar localmente é necessário, mas o valor real aparece quando **toda mudança**
passa pelo mesmo conjunto de verificações. Isso é integração contínua: um
pipeline roda `fmt`, `clippy` e `test` em cada pull request, e opcionalmente
mede cobertura.

## Objetivo

Ao final desta aula, você será capaz de:

- explicar o que cobertura mede e o que ela **não** mede;
- instalar e usar `cargo llvm-cov`;
- gerar relatório em HTML e em LCOV;
- falhar o build por limite de cobertura com `--fail-under-lines`;
- montar um workflow de GitHub Actions com `fmt`, `clippy` e `test`;
- usar cache de dependências para acelerar o pipeline;
- decidir se cobertura deve ser um portão obrigatório.

## Cobertura não é qualidade

Cobertura conta quais linhas foram executadas pelos testes. Ela **não** diz se
as asserções são boas. Um teste que chama a função e não verifica nada aumenta a
cobertura e não pega bug.

Use cobertura como **sinal**, não como meta absoluta:

- cobertura baixa indica áreas sem teste nenhum, o que é um risco claro;
- cobertura alta não garante teste útil;
- 100% costuma incentivar testes de fachada e `#[allow]` desnecessário.

Uma meta razoável é cobrir os caminhos de regra de negócio e de erro, não cada
getter.

## `cargo llvm-cov`

`cargo-llvm-cov` usa a instrumentação de cobertura do LLVM, a mesma base do
`rustc`. É a ferramenta recomendada hoje.

```bash showLineNumbers
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov
```

Verificando a instalação:

```bash showLineNumbers
cargo llvm-cov --version
```

Rodando a suíte com cobertura:

```bash showLineNumbers
cargo llvm-cov
```

O resumo aparece no terminal. Para um relatório navegável:

```bash showLineNumbers
cargo llvm-cov --html
```

O HTML fica em `target/llvm-cov/html/index.html` e mostra linha a linha o que
foi coberto.

Para integrar com outras ferramentas (Codecov, Sonar, relatórios internos),
gere LCOV:

```bash showLineNumbers
cargo llvm-cov --lcov --output-path lcov.info
```

E para falhar o build quando a cobertura cair:

```bash showLineNumbers
cargo llvm-cov --fail-under-lines 80
```

Flags úteis:

| Flag | Efeito |
| --- | --- |
| `--workspace` | cobre todos os membros |
| `--all-features` | compila com todas as features |
| `--summary-only` | só o resumo, sem tabela por arquivo |
| `--fail-under-lines N` | sai com erro se a cobertura de linhas for menor que N |
| `--fail-under-functions N` | idem para funções |
| `--ignore-filename-regex` | exclui arquivos, como `tests/` |

:::info[Alternativa: `cargo tarpaulin`]
`cargo tarpaulin` também mede cobertura e é popular em projetos antigos. Para
projetos novos, `cargo-llvm-cov` costuma ser mais preciso e mais rápido. Escolha
um e padronize no time.
:::

## O que excluir

Código gerado, `build.rs` e o próprio código de teste raramente devem contar.
Exclua com regex:

```bash showLineNumbers
cargo llvm-cov --workspace \
    --ignore-filename-regex '(tests/|build\.rs|src/bin/)'
```

Excluir `src/bin/` é comum quando o binário é só orquestração e a lógica já
está na biblioteca, exatamente a divisão do Módulo 08.

## Pipeline no GitHub Actions

Um workflow mínimo para o workspace:

```yaml showLineNumbers
name: CI

on:
  push:
    branches: [main]
  pull_request:

env:
  CARGO_TERM_COLOR: always
  RUST_BACKTRACE: 1

jobs:
  qualidade:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Instala toolchain
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      - name: Cache do Cargo
        uses: Swatinem/rust-cache@v2

      - name: Formatação
        run: cargo fmt --all -- --check

      - name: Lint
        run: cargo clippy --workspace --all-targets --all-features -- -D warnings

      - name: Testes
        run: cargo test --workspace --all-features
```

Pontos importantes:

- `cargo fmt --check` falha se algo não estiver formatado;
- `clippy` com `-D warnings` transforma aviso em erro;
- `--workspace` garante que todos os membros são verificados;
- `--all-features` evita que uma feature quebre sem ninguém notar;
- o cache reduz o tempo de build em execuções seguintes.

## Adicionando cobertura ao CI

Um job separado mantém o feedback rápido: o job de testes falha primeiro, a
cobertura roda em paralelo.

```yaml showLineNumbers
  cobertura:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Instala toolchain
        uses: dtolnay/rust-toolchain@stable
        with:
          components: llvm-tools-preview

      - name: Cache do Cargo
        uses: Swatinem/rust-cache@v2

      - name: Instala cargo-llvm-cov
        uses: taiki-e/install-action@cargo-llvm-cov

      - name: Cobertura
        run: cargo llvm-cov --workspace --all-features --lcov --output-path lcov.info

      - name: Publica artefato
        uses: actions/upload-artifact@v4
        with:
          name: cobertura
          path: lcov.info
```

Se quiser que a cobertura seja um portão, troque a linha de execução por:

```yaml showLineNumbers
      - name: Cobertura com limite
        run: cargo llvm-cov --workspace --all-features --fail-under-lines 80
```

Comece com um limite abaixo do atual e suba aos poucos. Um portão que falha no
primeiro PR só ensina o time a desligá-lo.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## Portões recomendados

| Verificação | Obrigatória? | Por quê |
| --- | --- | --- |
| `cargo fmt --check` | sim | elimina ruído de formatação em revisão |
| `cargo clippy -- -D warnings` | sim | impede regressão de padrões |
| `cargo test --workspace` | sim | garante comportamento |
| cobertura com limite | opcional | útil, mas pode virar teatro |
| `cargo doc` sem warnings | recomendado | mantém a API documentada |
| `cargo audit` | recomendado | vulnerabilidades conhecidas |

O CI deve ser rápido e confiável. Um pipeline que falha por motivo falso logo é
ignorado.

</div>
<div className="col col--5">

<LessonFigure
    name="corrida"
    alt="Ferris em uma esteira com marcadores de etapas, representando o pipeline de integração contínua com formatação, lint, testes e cobertura."
    caption="Toda mudança passa pelas mesmas etapas."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Sintoma | Correção |
| --- | --- | --- |
| `cargo-llvm-cov` não encontra `llvm-tools` | erro pedindo o componente | `rustup component add llvm-tools-preview` |
| Cobertura conta `tests/` | número inflado | use `--ignore-filename-regex` |
| Limite alto no primeiro PR | pipeline sempre vermelho | comece abaixo do atual |
| `rust-cache` sem chave | cache inútil | deixe o padrão da action |
| `--all-features` quebrado | job de cobertura falha | corrija a feature ou use `--features` |
| CI sem `--workspace` | membro não testado | adicione a flag |

## Resumo

- Cobertura mede linhas executadas, não a qualidade das asserções.
- `cargo llvm-cov` gera resumo, HTML e LCOV.
- `--fail-under-lines` transforma cobertura em portão.
- Exclua testes, `build.rs` e binários de orquestração.
- CI deve rodar `fmt --check`, `clippy -D warnings` e `test --workspace`.
- Cache acelera; `--all-features` evita surpresa.
- Portões devem ser poucos, rápidos e confiáveis.

<LessonComplete
    moduleId="rust-basic-module-9"
    lessonId="6-cobertura-ci"
/>

Hora de aplicar tudo no [laboratório](./7-laboratorio.md).
