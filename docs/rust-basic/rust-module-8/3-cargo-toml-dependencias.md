---
sidebar_position: 3
sidebar_label: Cargo.toml e dependências
---

import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# `Cargo.toml` e dependências

O `Cargo.toml` é o manifesto do pacote. Ele diz o nome, a versão, a edition e,
principalmente, **de quais crates o projeto depende** e em que faixa de versões.
Saber ler e escrever esse arquivo evita builds quebrados e surpresas de
versionamento.

## Objetivo

Ao final desta aula, você será capaz de:

- descrever as seções `[package]` e `[dependencies]`;
- interpretar requisitos semver (`^`, `~`, `=`, `*`);
- declarar dependências de registry, path e git;
- diferenciar `dev-dependencies` e `build-dependencies`;
- ajustar perfis de build com `[profile.*]`;
- explicar o papel do `Cargo.lock` em binários e bibliotecas;
- usar `cargo add`, `remove`, `update` e `tree`.

## Anatomia do manifesto

```toml showLineNumbers
[package]
name = "crud"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"

[dependencies]
serde = { version = "1", features = ["derive"] }
thiserror = "2"

[dev-dependencies]
tempfile = "3"

[build-dependencies]
cc = "1"
```

| Seção | Para que serve |
| --- | --- |
| `[package]` | identidade do pacote: nome, versão, edition, MSRV, licença |
| `[dependencies]` | crates usados pelo código de produção |
| `[dev-dependencies]` | crates usados só em testes, exemplos e benchmarks |
| `[build-dependencies]` | crates usados pelo `build.rs` |
| `[features]` | compilação condicional (próxima aula) |
| `[profile.*]` | otimizações por perfil de build |

Apenas `name` é obrigatório para o Cargo compilar. Para publicar no crates.io,
`version`, `description` e `license` (ou `license-file`) também são exigidos
(aula 6).

Se você vem de Maven ou Gradle, o `Cargo.toml` acumula o papel do `pom.xml` ou
`build.gradle`: declara dependências, metadados e perfis. A diferença é que o
Cargo resolve versões de forma centralizada e guarda o resultado no
`Cargo.lock`.

## Requisitos de versão

Versões seguem [SemVer](https://semver.org): `MAJOR.MINOR.PATCH`. Cargo trata
como compatível tudo que compartilha o componente não zero mais à esquerda.

```toml showLineNumbers
[dependencies]
# Forma padrão: compatível com 1.2.3 (>=1.2.3, <2.0.0)
serde = "1.2.3"

# Equivalente explícito; use uma das duas formas, nunca as duas juntas
# serde = "^1.2.3"

# Só patches dentro de 0.8.x
rand = "~0.8.5"       # >=0.8.5, <0.9.0

# Versão exata
anyhow = "=1.0.86"

# Qualquer 4.x
clap = "4.*"
```

| Operador | Intervalo | Uso típico |
| --- | --- | --- |
| `1.2.3` (padrão) | `>=1.2.3, <2.0.0` | dependência normal |
| `^1.2.3` | idêntico ao padrão | explícito, raramente necessário |
| `~1.2.3` | `>=1.2.3, <1.3.0` | quer só correções de patch |
| `=1.2.3` | exatamente `1.2.3` | reprodutibilidade rígida |
| `1.*` | `>=1.0.0, <2.0.0` | aceita qualquer minor |
| `>=1.2, <1.5` | intervalo manual | casos especiais |
| `0.8.5` (padrão) | `>=0.8.5, <0.9.0` | crate em desenvolvimento (`0.x`) |
| `0.0.3` (padrão) | `>=0.0.3, <0.0.4` | muda a cada patch |

Em `0.x`, o componente `MINOR` é o que pode quebrar. `0.8.5` aceita qualquer
`0.8.z`, mas não `0.9.0`; `0.0.3` só aceita `0.0.3`. É a mesma regra do
"componente não zero mais à esquerda" aplicada aos dois primeiros números.

:::tip[Prefira o requisito padrão]
Na maioria dos casos, `serde = "1"` é melhor que `serde = "=1.0.200"`. O
requisito padrão aceita correções e novos recursos compatíveis; a versão exata
impede atualizações de segurança e pode conflitar com outros pacotes.
:::

## Registry, path e git

Nem toda dependência vem do crates.io:

```toml showLineNumbers
[dependencies]
# crates.io (padrão)
serde = "1"

# caminho local, comum em workspaces
crud-core = { path = "../crud-core" }

# repositório git, fixando uma tag
minha-lib = { git = "https://github.com/usuario/minha-lib.git", tag = "v0.3.0" }

# path local durante o desenvolvimento e crates.io quando publicado
bitflags = { path = "vendor/bitflags", version = "2" }
```

`path` aponta para a pasta que contém o `Cargo.toml` da dependência. `git`
aceita `branch`, `tag` ou `rev`. O `Cargo.lock` fixa o commit usado até você
rodar `cargo update`.

:::info[Publicação e dependências locais]
O crates.io não aceita pacotes que dependem apenas de `path` ou `git`. Para
publicar, a dependência precisa existir no registry. A combinação
`path` + `version` resolve isso: usa o código local no desenvolvimento e a
versão publicada quando o pacote é empacotado.
:::

## Dev, build e target

`[dev-dependencies]` não entra no binário final. Serve para `tempfile`,
`proptest`, `rstest` e qualquer coisa usada só em testes. Também não é
propagada para quem depende do seu pacote.

`[build-dependencies]` é para o `build.rs`, o script que roda antes da
compilação (por exemplo, para gerar bindings de C). O `build.rs` não enxerga as
dependências normais nem as de desenvolvimento.

Dependências por plataforma ficam sob `[target.'cfg(...)'.dependencies]`:

```toml showLineNumbers
[target.'cfg(unix)'.dependencies]
libc = "0.2"

[target.'cfg(windows)'.dependencies]
windows-sys = "0.59"
```

### Perfis de build

`[profile.*]` muda os parâmetros de compilação, não as dependências. O Cargo
tem quatro perfis embutidos e escolhe um conforme o comando:

| Perfil | Usado por | Herda de |
| --- | --- | --- |
| `dev` | `cargo build`, `cargo run`, `cargo check` | padrões do Cargo |
| `test` | `cargo test` | `dev` |
| `release` | `cargo build --release` | padrões do Cargo |
| `bench` | `cargo bench` | `release` |

Os padrões que mais importam:

```toml showLineNumbers
[profile.dev]
opt-level = 0
debug = true
debug-assertions = true
overflow-checks = true
incremental = true
codegen-units = 256

[profile.release]
opt-level = 3
debug = false
debug-assertions = false
overflow-checks = false
incremental = false
codegen-units = 16
```

A diferença não é só velocidade. Em `dev`, `debug_assert!` roda e um overflow
de inteiro entra em pânico; em `release`, os dois são desligados. Se o seu
código depende de `cfg(debug_assertions)`, o comportamento muda entre os
perfis.

Para ajustar o release:

```toml showLineNumbers
[profile.release]
lto = "thin"          # otimização entre crates; "fat" é mais lenta
strip = "debuginfo"   # remove informação de debug, mantém símbolos
codegen-units = 1     # menos paralelismo, código potencialmente melhor
```

| Chave | Efeito | Custo |
| --- | --- | --- |
| `lto` | otimiza através de crates | link mais lento |
| `codegen-units` | menos unidades geram código melhor | compilação menos paralela |
| `strip` | remove debug ou símbolos do binário | backtrace e profiling piores |
| `panic = "abort"` | encerra no pânico, sem unwinding | quebra `catch_unwind`; testes ignoram a opção |

`strip = true` equivale a `strip = "symbols"`; `"debuginfo"` mantém os nomes
das funções e costuma ser o melhor equilíbrio para produção.

Se precisar de um perfil próprio, declare `inherits`:

```toml showLineNumbers
[profile.producao]
inherits = "release"
strip = true
```

```bash showLineNumbers
cargo build --profile producao
```

A saída vai para `target/producao/`, não para `target/release/`. `--release` é
atalho para `--profile release`.

Perfis ficam no `Cargo.toml` da raiz do workspace; o que estiver em membros ou
dependências é ignorado. Para mudar só uma dependência, use override:

```toml showLineNumbers
# Compila as dependências otimizadas no dev, mas mantém o seu crate rápido de compilar.
[profile.dev.package."*"]
opt-level = 2

# Um pacote específico.
[profile.dev.package.serde]
opt-level = 3
```

Isso ajuda quando uma dependência pesada domina o tempo de execução em
desenvolvimento. O custo é compilar as dependências novamente com outra
configuração.

## `Cargo.lock`

O `Cargo.lock` registra as versões exatas resolvidas. Ele não é escrito à mão.

| Tipo de projeto | `Cargo.lock` no Git? | Por quê |
| --- | --- | --- |
| Binário / aplicação | **Sim** | builds reproduzíveis em CI e produção |
| Biblioteca | **Não** (convenção) | cada consumidor resolve as próprias versões |

Para uma biblioteca, o `Cargo.lock` local serve para desenvolvimento, mas não
deve ditar as versões de quem depende dela. Para uma aplicação, ele garante que
todo mundo compile exatamente as mesmas versões.

## Comandos do dia a dia

```bash showLineNumbers
cargo add serde --features derive   # adiciona e escolhe a versão mais recente
cargo add tempfile --dev            # adiciona em [dev-dependencies]
cargo remove serde                  # remove do manifesto
cargo update                        # atualiza dentro das faixas permitidas
cargo update -p serde               # atualiza só um pacote
cargo tree                          # mostra a árvore de dependências
cargo tree -d                       # mostra versões duplicadas
cargo tree -e features              # mostra as features resolvidas
```

`cargo add` escreve o requisito no formato padrão (`serde = "1.0.210"`) e já
baixa a versão. `cargo update` nunca sobe de major: se o manifesto pede `1.x`,
ele não vai para `2.0`.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Nome errado do crate | `E0432: unresolved import` | confira `name` e o underscore no `use` |
| Feature inexistente | `package does not have feature` | veja `cargo add` ou a doc do crate |
| Conflito de versões | `failed to select a version` | rode `cargo tree -d` e alinhe requisitos |
| `Cargo.lock` desatualizado no CI | `--locked` falha | rode `cargo update` e commite o lock |
| Build script sem dependência | `can't find crate` no `build.rs` | mova para `[build-dependencies]` |

</div>
<div className="col col--5">

<LessonFigure
    name="cargo"
    alt="Ferris com uma prancheta ao lado de caixas de dependências, representando o manifesto Cargo.toml e a resolução de versões."
    caption="O manifesto declara faixas; o lock fixa o que foi resolvido."
    size="medium"
/>

</div>
</div>

## Resumo

- `[package]` descreve o pacote; `[dependencies]` declara o que ele usa.
- O requisito padrão é caret: aceita versões compatíveis.
- `~` limita a patches; `=` fixa a versão exata; `*` aceita qualquer.
- `path` é local; `git` fixa um repositório; `version` é o registry.
- `dev-dependencies` não vai para produção; `build-dependencies` é do
  `build.rs`.
- `[profile.*]` controla otimização, debug e overflow checks; `--profile`
  escolhe o perfil e a saída vai para `target/<perfil>/`.
- `Cargo.lock` vai para o Git em binários, não em bibliotecas.
- `cargo add/remove/update/tree` são o fluxo normal.

<LessonComplete
    moduleId="rust-basic-module-8"
    lessonId="3-cargo-toml-dependencias"
/>

A seguir você aprende a compilar partes do código sob demanda:
[features e `cfg`](./4-features-cfg.md).
