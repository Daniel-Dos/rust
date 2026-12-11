---
sidebar_position: 4
sidebar_label: Features e cfg
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Features e `cfg`

Nem todo código deve ir para o binário final. Uma biblioteca pode oferecer
suporte opcional a JSON, a um banco específico ou a logs detalhados. Cargo
resolve isso com **features**: nomes que ligam ou desligam trechos do código em
tempo de compilação.

## Objetivo

Ao final desta aula, você será capaz de:

- declarar features em `Cargo.toml`, incluindo `default`;
- marcar dependências como `optional` e usar `dep:`;
- compilar código condicional com `#[cfg(feature = "...")]` e `cfg!(...)`;
- explicar por que features devem ser aditivas;
- entender a unificação de features no grafo de dependências;
- usar `--no-default-features` e `--all-features`;
- reconhecer `#[cfg(test)]` como um caso especial (aprofundado no Módulo 09).

## O problema

Você tem uma biblioteca de relatórios. A maioria dos usuários quer só o
relatório em texto; alguns querem exportar CSV; poucos precisam de PDF, que
puxa uma dependência pesada. Se tudo for sempre compilado, todo mundo paga o
custo. Features permitem que cada consumidor escolha o que entra no build.

## Declarando features

```toml showLineNumbers
[package]
name = "relatorios"
version = "0.3.0"
edition = "2024"

[features]
# Sem `default`, nenhuma feature é habilitada por padrão.
default = ["texto"]
texto = []
csv = []
pdf = ["dep:printpdf"]

[dependencies]
printpdf = { version = "0.7", optional = true }
```

`texto = []` é uma feature que não habilita nada além de si mesma. `pdf` habilita
a dependência opcional `printpdf`. Com `optional = true`, a dependência só é
compilada quando a feature correspondente é ligada.

:::info[`dep:` evita features implícitas]
Antes do Rust 1.60, toda dependência opcional criava automaticamente uma feature
com o mesmo nome. O prefixo `dep:` desliga essa feature implícita e deixa o nome
público apenas o que você declarou em `[features]`. É o padrão recomendado hoje.
:::

## `#[cfg]` e `cfg!`

Existem duas formas de testar uma feature:

- `#[cfg(feature = "csv")]` remove o item quando a feature está desligada;
- `cfg!(feature = "csv")` é uma expressão que vale `true` ou `false` em tempo de
  compilação.

<InteractiveCodeSnippet
    src="code/mod8/features.rs"
    allowExecute={true}
    allowEdit={true} />

No Playground não existe `Cargo.toml`, então nenhuma feature está declarada e
`cfg!(feature = "...")` vale `false`. O `#[allow(unexpected_cfgs)]` mantém o
exemplo autocontido: em um projeto Cargo, o compilador recebe `--check-cfg` e
avisa quando o `cfg` não corresponde a uma feature do manifesto. Com a feature
declarada, o `allow` deixa de ser necessário.

Aplicado a um módulo, o atributo envolve itens inteiros:

```rust showLineNumbers
#[cfg(feature = "csv")]
pub mod csv {
    pub fn exportar() {
        // ...
    }
}

#[cfg(feature = "pdf")]
pub mod pdf {
    pub fn exportar() {
        // ...
    }
}
```

Também é comum no topo de `lib.rs`:

```rust showLineNumbers
#![cfg_attr(not(feature = "std"), no_std)]
```

## Aditividade e unificação

Uma feature deve **adicionar** capacidade, nunca remover. Se ligar `csv` quebra
o build de quem já usava `texto`, a feature não é aditiva.

O motivo é a unificação: se dois pacotes dependem de `relatorios`, um com
`csv` e outro sem, o Cargo compila `relatorios` **uma vez** com a união das
features. Não existe "duas cópias com features diferentes", exceto quando as
versões são incompatíveis.

Consequências práticas:

- não modele `no_std` como feature; modele `std` como feature que **habilita**
  `std`;
- não use features mutuamente exclusivas se puder evitar;
- documente as features no topo do `lib.rs`.

Se duas features realmente não puderem coexistir, o Cargo sugere um erro de
compilação explícito:

```rust showLineNumbers
#[cfg(all(feature = "foo", feature = "bar"))]
compile_error!("features `foo` e `bar` não podem ser usadas juntas");
```

## Escolhendo features na linha de comando

```bash showLineNumbers
cargo build --features csv          # liga csv
cargo build --all-features          # liga todas
cargo build --no-default-features   # desliga o default
cargo build --no-default-features --features csv
```

Em um workspace, você pode escolher a feature por pacote com
`pacote/feature`:

```bash showLineNumbers
cargo build -p relatorios --features relatorios/csv
```

Em dependências, a feature é escolhida na declaração:

```toml showLineNumbers
[dependencies]
relatorios = { version = "0.3", default-features = false, features = ["csv"] }
```

Se outra dependência do grafo ligar `default` sem `default-features = false`,
os defaults voltam por unificação. Não há como garantir que uma feature fique
desligada se qualquer consumidor a ligar.

## `#[cfg(test)]`: o caso mais comum

O atributo que você mais vai ver no dia a dia é `#[cfg(test)]`. Ele compila o
módulo de testes apenas sob `cargo test`, mantendo o binário de produção
limpo:

```rust showLineNumbers
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soma_basica() {
        assert_eq!(2 + 2, 4);
    }
}
```

É o mesmo mecanismo de `#[cfg(feature = "...")]`, com uma condição que o Cargo
define ao rodar testes. Você vai usá-lo na primeira aula do Módulo 09.

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Feature não declarada | `package does not have feature` | declare em `[features]` |
| Uso sem `dep:` | feature implícita inesperada | use `dep:nome` |
| Código some sem aviso | item inteiro removido por `#[cfg]` | confira a feature ativa |
| Build quebra ao ligar feature | dependência de feature não aditiva | reorganize ou use `compile_error!` |
| `cfg!` em vez de `#[cfg]` | código sempre compila | use `#[cfg]` para remover itens |

## Resumo

- Features são nomes de compilação condicional declarados em `[features]`.
- `default` define o conjunto padrão; `--no-default-features` o desliga.
- `optional = true` + `dep:` cria dependências opcionais sem feature implícita.
- `#[cfg]` remove itens; `cfg!` decide em expressão.
- Features devem ser aditivas por causa da unificação.
- `#[cfg(test)]` é uma condição especial usada pelos testes.

<LessonComplete
    moduleId="rust-basic-module-8"
    lessonId="4-features-cfg"
/>

Na próxima aula, vários pacotes passam a viver juntos:
[workspaces](./5-workspaces.md).
