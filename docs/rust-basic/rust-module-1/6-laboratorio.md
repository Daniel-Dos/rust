---
sidebar_position: 6
sidebar_label: Laboratório
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';

# Laboratório — primeiros passos em Rust

Neste laboratório você vai criar um projeto do zero, praticar variáveis e tipos
e resolver um pequeno desafio.

## Preparação

Crie um projeto chamado `lab-modulo1`:

```bash
cargo new lab-modulo1
cd lab-modulo1
```

O arquivo que editaremos é `src/main.rs`. Você pode acompanhar cada passo pelo
editor interativo abaixo e rodar o código no Playground.

## Passo 1 — Hello world

Substitua o conteúdo de `src/main.rs` por:

<InteractiveCodeSnippet
    src="code/mod1/lab/hello-world.rs"
    allowExecute={true}
    allowEdit={true} />

Execute com:

```bash
cargo run
```

**Tarefa:** altere a mensagem para incluir seu nome.

## Passo 2 — Variáveis, mutabilidade e constantes

<InteractiveCodeSnippet
    src="code/mod1/lab/variaveis.rs"
    allowExecute={true}
    allowEdit={true} />

**Tarefas:**

1. Descomente a linha `curso = "Go";` e observe o erro do compilador.
2. Crie uma constante com o nome do curso e imprima-a.
3. Explique, em um comentário, a diferença entre `let`, `let mut` e `const`.

## Passo 3 — Shadowing

```rust
fn main() {
    let valor = "42";
    println!("Texto: {valor}");

    let valor: i32 = valor.parse().unwrap();
    println!("Número + 1: {}", valor + 1);
}
```

**Tarefa:** use shadowing para converter o texto em número e somar `1`, sem
criar nomes diferentes.

## Passo 4 — Tipos e operadores

```rust
fn main() {
    let nome: &str = "Ana";
    let idade: u8 = 28;
    let altura: f64 = 1.68;
    let ativa: bool = true;

    println!("{nome} tem {idade} anos, {altura:.2} m. Ativa? {ativa}");
    println!("Nascimento aproximado: {}", 2026 - idade as u16);
}
```

**Tarefa:** calcule o IMC de Ana (`peso / altura²`) e imprima com duas casas
decimais.

## Passo 5 — Tuplas e arrays

```rust
fn main() {
    let coordenadas = (-23.55, -46.63);
    let (latitude, longitude) = coordenadas;
    println!("Lat: {latitude}, Lon: {longitude}");

    let temperaturas = [22.5, 23.8, 21.0, 24.2];
    let soma: f64 = temperaturas.iter().sum();
    let media = soma / temperaturas.len() as f64;
    println!("Média: {media:.2} °C");
}
```

**Tarefa:** adicione uma temperatura ao array (lembre-se de atualizar o tipo) e
recalcule a média.

## Desafio final

Escolha **um** dos desafios abaixo e implemente no seu projeto:

1. **Conversor de temperaturas** — converter Celsius para Fahrenheit (e vice-versa).
2. **Calculadora de IMC** — ler peso e altura fixos e exibir a classificação.
3. **Tabuada formatada** — imprimir a tabuada de um número de 1 a 10.

Referência para o desafio:

<InteractiveCodeSnippet
    src="code/mod1/lab/desafio.rs"
    allowExecute={true}
    allowEdit={true} />

## Checklist de entrega

- [ ] O projeto compila sem erros (`cargo build`).
- [ ] `cargo run` executa e mostra a saída esperada.
- [ ] `cargo fmt` foi executado.
- [ ] `cargo clippy` não aponta erros (avisos são aceitáveis).
- [ ] O código está comentado e legível.

## Dicas

:::tip Erros fazem parte
Se o compilador reclamar, leia a mensagem até o fim. Ele costuma dizer
exatamente o que está errado e como corrigir.
:::

:::tip `unwrap` com moderação
Usamos `unwrap()` no laboratório por simplicidade. No módulo 06 veremos como
tratar erros de forma adequada.
:::

Quando terminar, siga para a [conclusão](./7-conclusao.md).
