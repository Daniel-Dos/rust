---
sidebar_position: 2
sidebar_label: Características da linguagem
---

import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Características da linguagem

**Objetivo:** reconhecer o que o Rust oferece e o que isso muda na prática.

Rust combina controle de baixo nível com garantias de alto nível. Neste tópico
veremos as características que definem a linguagem.

## Segurança de memória sem garbage collector

<LessonFigure
    name="seguranca"
    alt="Ferris segurando um escudo contra setas com os rótulos Null Pointer e Segfault."
    caption="Segurança de memória: o compilador barra erros de C/C++ antes da execução."
    align="right"
/>

O Rust controla a memória por meio de três conceitos que você vai estudar a
fundo no módulo 04:

- **Ownership:** cada valor tem um único dono.
- **Borrowing:** empréstimos controlados por referências (`&` e `&mut`).
- **Lifetimes:** o compilador garante que referências não sobrevivam ao dado.

O resultado é que erros comuns de C/C++ se tornam erros de compilação.

```rust showLineNumbers
fn main() {
    let texto = String::from("Olá");
    let referencia = &texto; // empréstimo imutável
    println!("{referencia}");
    // `texto` continua válido aqui.
}
```

## Performance

<LessonFigure
    name="rapido"
    alt="Ferris correndo dentro de um túnel com o rótulo 0-Cost."
    caption="Abstrações de custo zero: código expressivo com performance de linguagem compilada."
    align="right"
/>

- Compila para código de máquina nativo.
- Abstrações de custo zero: iteradores e generics geralmente não têm custo em
  tempo de execução.
- Sem runtime pesado e sem coletor de lixo: inicialização rápida e uso de
  memória previsível.

## Concorrência sem medo

<LessonFigure
    name="corrida"
    alt="Quatro caranguejos Ferris correndo em raias numeradas, com uma lousa mostrando thread::spawn."
    caption="Concorrência segura: o compilador verifica Send e Sync antes de o programa rodar."
    align="right"
/>

Em Rust, criar threads é simples, mas o mais importante é o que o compilador
verifica **antes** de o programa rodar. Dois traits definem o que pode ser usado
entre threads:

- **`Send`**: o valor pode ser **transferido** para outra thread.
- **`Sync`**: uma referência ao valor pode ser **compartilhada** entre threads.

Se um tipo não implementa o trait necessário, o código não compila. É por isso
que condições de corrida de dados (*data races*) são barradas em tempo de
compilação, e não descobertas em produção.

No exemplo abaixo, `thread::spawn` cria uma nova thread e executa a closure
nela. O `move` transfere a posse de `mensagem` para a thread nova. Sem ele, o
compilador não permitiria que a closure usasse um valor que pertence ao `main`.
Já `join()` espera a thread terminar. Como `join()` retorna um `Result`,
`unwrap()` faz o programa principal entrar em pânico se a thread tiver falhado.
Aqui ele serve apenas para manter o exemplo curto.

:::info[Amostra visual: não precisa decorar]
O exemplo abaixo usa `thread`, closures, `move` e `unwrap()`, assuntos que
aparecem mais adiante no curso. Aqui ele serve apenas para mostrar, na prática,
como o compilador verifica a segurança entre threads antes da execução.
:::

```rust showLineNumbers
use std::thread;

fn main() {
    let mensagem = String::from("Olá de outra thread!");

    // `move` transfere a posse de `mensagem` para a nova thread.
    let handle = thread::spawn(move || {
        println!("{mensagem}");
    });

    // `join` espera a thread terminar e devolve um `Result`.
    handle.join().unwrap();
}
```

## Ferramental integrado

| Ferramenta | Função |
| --- | --- |
| `cargo` | build, dependências, testes e documentação |
| `rustfmt` | formatação automática |
| `clippy` | análise estática e sugestões |
| `rust-analyzer` | suporte de IDE (autocomplete, erros, refatoração) |

## Interoperabilidade

Rust pode chamar código C e ser chamado por ele por meio de FFI. Isso permite
adotar Rust aos poucos, substituindo partes críticas de sistemas existentes.

## Ecossistema

O [crates.io](https://crates.io/) concentra dezenas de milhares de bibliotecas.
Algumas das mais usadas:

- `serde`: serialização e desserialização.
- `tokio`: runtime assíncrono.
- `axum`: framework web.
- `sqlx`: acesso a banco de dados assíncrono.
- `clap`: construção de CLIs.

## Curva de aprendizado

Rust exige mais do programador no início, especialmente por causa do borrow
checker. Em troca, você ganha confiança no código e menos depuração em produção.

:::info[Expectativa realista]
É normal travar em erros de empréstimo nas primeiras semanas. Com prática, o
modelo mental se consolida e o compilador passa a ser um aliado.
:::

## Resumo

- Segurança de memória sem GC, com ownership e borrowing.
- Performance de linguagem compilada, sem runtime pesado.
- Concorrência segura verificada em compilação.
- Ferramental excelente e ecossistema em crescimento.

<LessonComplete
    moduleId="rust-basic-module-1"
    lessonId="2-caracteristicas"
/>

Agora que você sabe o que torna o Rust especial, vamos
[instalar o ambiente](./3-instalacao.md).
