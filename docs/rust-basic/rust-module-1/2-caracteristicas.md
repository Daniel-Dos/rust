---
sidebar_position: 2
sidebar_label: Características da linguagem
---

# Características da linguagem

Rust combina controle de baixo nível com garantias de alto nível. Neste tópico
veremos as características que definem a linguagem e o que elas significam na
prática.

## Segurança de memória sem garbage collector

O Rust controla a memória por meio de três conceitos que você vai estudar a
fundo no módulo 04:

- **Ownership:** cada valor tem um único dono.
- **Borrowing:** empréstimos controlados por referências (`&` e `&mut`).
- **Lifetimes:** o compilador garante que referências não sobrevivam ao dado.

O resultado é que erros comuns de C/C++ se tornam erros de compilação.

```rust
fn main() {
    let texto = String::from("Olá");
    let referencia = &texto; // empréstimo imutável
    println!("{referencia}");
    // `texto` continua válido aqui.
}
```

## Performance

- Compila para código de máquina nativo.
- Abstrações de custo zero: iteradores e generics geralmente não têm custo em
  tempo de execução.
- Sem runtime pesado e sem coletor de lixo: inicialização rápida e uso de
  memória previsível.

## Concorrência sem medo

O compilador verifica se tipos podem ser compartilhados entre threads por meio
dos traits `Send` e `Sync`. Na prática, isso significa que condições de corrida
de dados são detectadas antes de o programa rodar.

```rust
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        println!("Olá de outra thread!");
    });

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

O [crates.io](https://crates.io/) concentra milhares de bibliotecas. Algumas das
mais usadas:

- `serde` — serialização e desserialização.
- `tokio` — runtime assíncrono.
- `axum` — framework web.
- `sqlx` — acesso a banco de dados assíncrono.
- `clap` — construção de CLIs.

## Curva de aprendizado

Rust exige mais do programador no início, especialmente por causa do borrow
checker. Em troca, você ganha confiança no código e menos depuração em produção.

:::info Expectativa realista
É normal travar em erros de empréstimo nas primeiras semanas. Com prática, o
modelo mental se consolida e o compilador passa a ser um aliado.
:::

## Resumo

- Segurança de memória sem GC, com ownership e borrowing.
- Performance de linguagem compilada, sem runtime pesado.
- Concorrência segura verificada em compilação.
- Ferramental excelente e ecossistema em crescimento.

Agora que você sabe o que torna o Rust especial, vamos
[instalar o ambiente](./3-instalacao.md).
