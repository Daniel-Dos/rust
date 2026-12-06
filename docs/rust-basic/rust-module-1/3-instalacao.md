---
sidebar_position: 3
sidebar_label: Instalação e primeiro projeto
---

import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Instalação e primeiro projeto

**Objetivo:** deixar o Rust instalado, criar um projeto com `cargo` e executá-lo.

Neste tópico você instala o Rust e conhece as ferramentas do ecossistema.

## Instalando com rustup

O jeito recomendado de instalar o Rust é pelo **rustup**, que gerencia as
toolchains e os componentes.

### Linux e macOS

```bash showLineNumbers
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Windows

Baixe e execute o instalador em [rustup.rs](https://rustup.rs/). No Windows,
instale também as **Build Tools do Visual Studio** (o compilador C++ da
Microsoft), que fornecem o linker usado pelo Rust. O `rustup` avisa se elas
estiverem faltando.

Após a instalação, no Linux e no macOS, reinicie o terminal ou execute:

```bash showLineNumbers
source "$HOME/.cargo/env"
```

No Windows, basta abrir um terminal novo: o instalador ajusta o `PATH`
automaticamente.

## Verificando a instalação

```bash showLineNumbers
rustc --version
cargo --version
rustup --version
```

Você deve ver algo como `rustc 1.100.0`. A versão exata pode variar, mas para
este curso basta que seja recente.

## Toolchains e componentes

O rustup trabalha com canais:

- `stable`: versão estável, recomendada para o curso.
- `beta`: prévia da próxima estável.
- `nightly`: recursos experimentais.

Comandos úteis:

```bash showLineNumbers
rustup update              # atualiza as toolchains
rustup component add clippy rustfmt rust-analyzer
rustup show                # mostra a toolchain ativa
```

O `clippy` e o `rustfmt` já vêm na instalação padrão. Rode o `component add` para
garantir que eles e o `rust-analyzer` estejam presentes.

## Criando o primeiro projeto

<div className="row">
<div className="col col--7">

```bash showLineNumbers
cargo new hello_rust
cd hello_rust
cargo run
```

O `cargo new` cria esta estrutura:

```text
hello_rust/
├── Cargo.toml
├── .gitignore
└── src/
    └── main.rs
```

O arquivo `Cargo.toml` descreve o pacote:

```toml showLineNumbers
[package]
name = "hello_rust"
version = "0.1.0"
edition = "2024"

[dependencies]
```

</div>
<div className="col col--5">

<LessonFigure
    name="cargo"
    alt="Ferris com colete e capacete segurando uma prancheta com Cargo.toml e caixas de dependências como serde, tokio e rand."
    caption="Cargo: manifesto, dependências e build em um só lugar."
    size="small"
/>

</div>
</div>

E o `src/main.rs` já vem com um "Hello, world!":

```rust showLineNumbers
fn main() {
    println!("Hello, world!");
}
```

## Comandos essenciais do Cargo

| Comando | O que faz |
| --- | --- |
| `cargo new nome` | cria um novo projeto binário |
| `cargo new --lib nome` | cria uma biblioteca |
| `cargo init` | inicializa um projeto na pasta atual |
| `cargo run` | compila e executa |
| `cargo build` | compila em modo debug |
| `cargo build --release` | compila com otimizações |
| `cargo check` | verifica erros sem gerar binário |
| `cargo fmt` | formata o código |
| `cargo clippy` | executa o linter |
| `cargo test` | executa os testes |

:::tip[`cargo check` é seu amigo]
Durante o desenvolvimento, `cargo check` é bem mais rápido que `cargo build`,
porque não gera o executável. Use-o o tempo todo.
:::

## Editor recomendado

Você pode usar o editor que preferir. Duas opções com bom suporte a Rust:

### RustRover (JetBrains)

IDE completa e específica para Rust, com integração ao Cargo, Clippy, rustfmt,
depurador e executor de testes. É **gratuita para uso não comercial**, o que
inclui estudos e projetos pessoais. Para uso comercial, é necessária uma
assinatura.

- Site oficial: [jetbrains.com/pt-br/rust](https://www.jetbrains.com/pt-br/rust/)

### VS Code + rust-analyzer

Opção leve e gratuita. Instale a extensão **rust-analyzer** para ter
autocomplete, navegação, diagnósticos e refatorações em tempo real.

Outros editores também têm suporte por meio do language server.

## Sem instalar nada: Rust Playground

Se você quiser testar um trecho rapidamente, use o
[Rust Playground](https://play.rust-lang.org/). É o mesmo ambiente usado pelos
exemplos interativos deste curso.

:::tip[Tema do Playground]
No Playground oficial, você pode escolher o tema **Chaos** no menu **Config**.
:::

## Resumo

- Instale o Rust com `rustup`.
- Use `cargo new` para criar projetos.
- `cargo run`, `cargo check` e `cargo build` serão seus comandos do dia a dia.
- Instale `clippy` e `rustfmt`; para o editor, escolha RustRover ou VS Code com
  `rust-analyzer`.

<LessonComplete
    moduleId="rust-basic-module-1"
    lessonId="3-instalacao"
/>

Agora que o ambiente está pronto, vamos entender a
[estrutura básica de um programa](./4-estrutura-basica.md).
