---
sidebar_position: 4
sidebar_label: Estrutura básica de um programa
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Estrutura básica de um programa

**Objetivo:** ler um programa Rust e reconhecer o papel de `fn main`, `println!`,
ponto e vírgula e chaves.

Um programa Rust começa na função `main`. A partir dela, o código é organizado
em funções, módulos e crates.

## Exemplo

<div className="row">
<div className="col">

<InteractiveCodeSnippet
    src="code/mod1/hello-world.rs"
    allowExecute={true}
    allowEdit={true} />

</div>
<div className="col col--4 text--center">
<img
    src={require('@site/static/img/ferris/web/ferris-quadro-negro.webp').default}
    style={{width: '100%', height: 'auto', borderRadius: '12px', marginTop: '32px'}}
    alt="Ferris em uma sala de aula apontando para uma lousa com fn main, stack e heap."
    width={649}
    height={402} />
</div>
</div>

- **`fn main()`**: função de entrada, chamada quando o programa inicia.
- **`println!`**: macro que imprime no terminal. O `!` diferencia uma macro de
  uma função comum.
- **`;`**: termina instruções (*statements*). A última expressão de um bloco, que
  vira o valor desse bloco, não leva ponto e vírgula.
- **`{}`**: delimita blocos e escopos.

## A macro `println!`

```rust showLineNumbers
fn main() {
    let nome = "Rust";
    // A versão fica como texto para preservar o "1.100" exatamente.
    let versao = "1.100";

    println!("Olá, {nome}!");
    println!("Versão do compilador: {versao}");
    println!("Soma: {}", 2 + 3);
}
```

:::tip[Por que a versão é texto?]
`1.100` sem aspas é um número de ponto flutuante (`f64`) e seria exibido como
`1.1`. O zero à direita não existe em ponto flutuante, então a versão fica como
string para que o texto `1.100` apareça exatamente como foi escrito.
:::

Dentro da string de formatação, `{}` é um espaço reservado. Você pode usar
variáveis diretamente dentro das chaves (como em `{nome}`) ou passar argumentos
posicionais.

## Comentários

```rust showLineNumbers
// Comentário de uma linha

/* Comentário
   de várias linhas */

/// Documentação de um item público (usada pelo `cargo doc`).
fn exemplo() {}
```

## O arquivo `Cargo.toml`

Todo projeto Cargo tem um manifesto:

```toml showLineNumbers
[package]
name = "primeiro_projeto"
version = "0.1.0"
edition = "2024"

[dependencies]
# dependências externas entram aqui
```

- `name`: nome do pacote.
- `version`: versão no formato semântico.
- `edition`: edição da linguagem (`2024` é a usada neste curso).
- `[dependencies]`: crates externas.

## `cargo run` por baixo dos panos

```bash showLineNumbers
cargo run
```

O Cargo:

1. Lê o `Cargo.toml`.
2. Resolve e baixa dependências (se houver).
3. Compila o projeto em `target/debug/`.
4. Executa o binário.

Em modo release:

```bash showLineNumbers
cargo run --release
```

## Comparação com outras linguagens

| Rust | Go | Java |
| --- | --- | --- |
| `fn main()` | `func main()` | `public static void main(String[] args)` |
| `println!` (macro) | `fmt.Println` | `System.out.println` |
| Compila para binário nativo | Compila para binário nativo | Roda na JVM |
| Ponto e vírgula obrigatório | Opcional | Obrigatório |

Diferente de Go, o Rust **exige** ponto e vírgula em instruções e usa chaves
para blocos, como Java e C.

## Erros comuns de iniciante

:::danger[Esquecer o `!` na macro]
`println("Olá")` não compila. O correto é `println!("Olá")`.
:::

:::danger[Usar `'` em vez de `"` para strings]
Aspas simples delimitam um `char`; aspas duplas delimitam `&str`.
`'Olá'` é inválido.
:::

:::tip[Leia a mensagem de erro]
O compilador do Rust costuma indicar a linha, o motivo e uma sugestão de
correção. Ler a mensagem inteira economiza muito tempo.
:::

## Resumo

- Todo binário Rust começa em `fn main()`.
- `println!` é uma macro de formatação.
- O `Cargo.toml` descreve o projeto e suas dependências.
- `cargo run` compila e executa.

<LessonComplete
    moduleId="rust-basic-module-1"
    lessonId="4-estrutura-basica"
/>

No próximo tópico vamos trabalhar com
[variáveis, constantes e tipos primitivos](./5-variaveis-tipos.md).
