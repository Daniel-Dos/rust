---
sidebar_position: 1
sidebar_label: Módulos e visibilidade
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Módulos e visibilidade

Até aqui cada exercício vivia em um arquivo. Quando o projeto cresce, você
precisa de **namespaces** e de uma fronteira entre o que é público e o que é
detalhe interno. Em Rust isso é feito com módulos.

## Objetivo

Ao final desta aula, você será capaz de:

- declarar módulos com `mod`, inline e em arquivo;
- explicar por que itens são privados por padrão;
- escolher entre `pub`, `pub(crate)` e `pub(super)`;
- escrever paths com `crate::`, `super::` e `self::`;
- trazer nomes com `use`, renomear com `as` e reexportar com `pub use`;
- organizar arquivos na convenção moderna, sem `mod.rs`.

## O problema

Sem módulos, todo item mora no mesmo namespace. Duas funções `total` em
contextos diferentes colidem, e qualquer pessoa pode chamar uma função
auxiliar que deveria ser interna. Módulos resolvem os dois problemas: separam
nomes e escondem detalhes.

Se você vem de Java, o equivalente mais próximo são pacotes; de Go, são
packages. A diferença central é que, em Rust, **privacidade é o padrão**: o
item só é visível fora do módulo se você escrever `pub`.

## Declarando um módulo

`mod` cria um escopo nomeado. Os itens dentro dele são acessados com `::`:

```rust showLineNumbers
mod estoque {
    pub fn total() -> u32 {
        10
    }
}

fn main() {
    println!("{}", estoque::total());
}
```

`mod` faz duas coisas: registra um módulo filho e define a fronteira de
privacidade dele. Ele **não** importa os itens do módulo para o escopo atual.
No exemplo, `total()` só é chamado por `estoque::total()`.

Para usar o nome curto, você precisa de `use`:

```rust showLineNumbers
mod estoque {
    pub fn total() -> u32 {
        10
    }
}

use estoque::total;

fn main() {
    println!("{}", total());
}
```

Essa distinção explica muitos erros de iniciante: criar o arquivo não basta, e
declarar o módulo não traz os nomes para perto. `mod` monta a árvore; `use`
encurta o caminho.

| O que você quer | O que escrever |
| --- | --- |
| criar o módulo e seus itens | `mod estoque { ... }` ou `mod estoque;` + arquivo |
| chamar um item de outro módulo | `estoque::total()` ou `use estoque::total;` |
| tornar o módulo e o item visíveis fora | `pub mod estoque;` e `pub fn total` |

## `mod` declara a árvore; o arquivo só organiza o texto

O compilador não descobre módulos varrendo pastas. A árvore de módulos é a
árvore de declarações `mod`. Quando você escreve:

```rust showLineNumbers
mod estoque;
```

o compilador procura o arquivo correspondente. Para um módulo declarado em
`src/main.rs` ou `src/lib.rs`, ele procura `src/estoque.rs` ou
`src/estoque/mod.rs`. Para um filho declarado em `src/estoque.rs`, procura
`src/estoque/relatorio.rs` ou `src/estoque/relatorio/mod.rs`.

Repare no padrão: a pasta leva o nome do módulo **pai**, e o arquivo dentro
dela leva o nome do **filho**. Um `mod relatorio;` dentro de `estoque.rs` não
aponta para `src/relatorio.rs`.

Se o arquivo existir mas o `mod` não existir, ele é ignorado. Se o `mod` existir
e o arquivo não existir, o compilador falha.

| Situação | Resultado |
| --- | --- |
| `src/estoque.rs` existe, mas `main.rs` não tem `mod estoque;` | arquivo ignorado |
| `main.rs` tem `mod estoque;`, mas `src/estoque.rs` não existe | `E0583: file not found for module` |
| `mod estoque;` e o arquivo existem | módulo compilado |

## Módulos em arquivos sem `mod.rs`

A convenção moderna (Rust 2018+) usa um arquivo com o nome do módulo para o
módulo pai e uma pasta com o mesmo nome para os filhos:

```text showLineNumbers
src/
├── main.rs
├── estoque.rs
├── estoque/
│   └── relatorio.rs
└── caixa.rs
```

Leia a árvore assim:

- `src/main.rs` é a raiz do binário. Ele declara `mod estoque;` e `mod caixa;`.
- `src/estoque.rs` é o módulo `estoque`. Ele declara `pub mod relatorio;`.
- `src/estoque/relatorio.rs` é o módulo `estoque::relatorio`. Ele não declara
  nada, porque não tem filhos.
- `src/caixa.rs` é o módulo `caixa`.

O arquivo `src/estoque.rs` e a pasta `src/estoque/` coexistem. A pasta não é um
módulo separado: ela guarda os arquivos dos filhos de `estoque`.

`src/main.rs`:

```rust showLineNumbers
mod caixa;
mod estoque;

fn main() {
    let produto = estoque::Produto::novo("Teclado", 150.0);
    println!("Produto: {}", produto.nome);
    println!("Total: {}", estoque::relatorio::total(&[produto]));
    caixa::fechar();
}
```

`src/estoque.rs`:

```rust showLineNumbers
pub mod relatorio;

pub struct Produto {
    pub nome: String,
    preco: f64,
}

impl Produto {
    pub fn novo(nome: &str, preco: f64) -> Self {
        assert!(preco > 0.0, "preço inválido");
        Self {
            nome: nome.to_string(),
            preco,
        }
    }

    pub fn preco(&self) -> f64 {
        self.preco
    }
}
```

`src/estoque/relatorio.rs`:

```rust showLineNumbers
use super::Produto;

pub fn total(produtos: &[Produto]) -> f64 {
    produtos.iter().map(Produto::preco).sum()
}
```

`src/caixa.rs`:

```rust showLineNumbers
pub fn fechar() {
    println!("Caixa fechada");
}
```

Cada arquivo declara apenas os filhos diretos. `main.rs` não declara
`relatorio`; quem declara é `estoque.rs`. É por isso que o caminho completo é
`crate::estoque::relatorio::total`.

### O estilo antigo com `mod.rs`

Antes da edition 2018, o arquivo do módulo pai ficava dentro da pasta, com o
nome `mod.rs`:

```text showLineNumbers
src/
├── main.rs
├── estoque/
│   ├── mod.rs
│   └── relatorio.rs
└── caixa.rs
```

Nesse layout, `src/estoque/mod.rs` faz o papel de `src/estoque.rs`: declara
`pub mod relatorio;` e contém o código de `estoque`. Os dois layouts são
válidos, mas não podem coexistir.

| Layout | Arquivo do módulo pai | Arquivo do filho | Recomendação |
| --- | --- | --- | --- |
| Moderno | `src/estoque.rs` | `src/estoque/relatorio.rs` | prefira em projetos novos |
| Antigo | `src/estoque/mod.rs` | `src/estoque/relatorio.rs` | válido, comum em projetos antigos |

Se você criar `src/estoque.rs` e `src/estoque/mod.rs` ao mesmo tempo, o
compilador não sabe qual usar:

```text
error[E0761]: file for module `estoque` found at both "src/estoque.rs" and "src/estoque/mod.rs"
```

Escolha um dos dois. O `mod.rs` não é obrigatório e não é a forma "correta" de
fazer módulos em Rust moderno; ele é apenas a convenção antiga para o arquivo
do módulo pai quando a pasta já existe.

:::tip[Adicionando um módulo novo]
1. Crie `src/nome.rs` (ou `src/nome/mod.rs`, mas nunca os dois).
2. Declare `mod nome;` no arquivo pai: `main.rs`, `lib.rs` ou o módulo que
   contém o novo módulo.
3. Se `nome` tiver filhos, crie a pasta `src/nome/` e declare cada filho dentro
   de `src/nome.rs` com `mod filho;`. Depois crie `src/nome/filho.rs`.
4. Marque com `pub` apenas o que precisa sair do módulo.
5. Importe com `use crate::nome::item;`.
:::

## Privacidade por padrão

Todo item é privado para o módulo que o contém e seus descendentes. Isso vale
para funções, structs, campos, enums, constantes e módulos:

```rust showLineNumbers
mod interno {
    fn segredo() {}
}

fn main() {
    // interno::segredo(); // erro[E0603]: function `segredo` is private
}
```

Para expor, adicione `pub`. Mas atenção: `pub mod` apenas torna o módulo
visível, não o conteúdo dele. É preciso marcar cada item interno também.

<InteractiveCodeSnippet
    src="code/mod8/modulos.rs"
    allowExecute={true}
    allowEdit={true} />

O exemplo mostra quatro níveis de visibilidade:

| Marcação | Visível em |
| --- | --- |
| (sem `pub`) | apenas o módulo atual e seus filhos |
| `pub` | em qualquer lugar que alcance o módulo |
| `pub(crate)` | em qualquer lugar do crate, mas não em crates dependentes |
| `pub(super)` | no módulo pai e nos descendentes dele |

Structs têm uma regra extra: `pub struct` não torna os campos públicos. Cada
campo precisa do seu `pub`. Enums são diferentes: `pub enum` já expõe todas as
variantes, porque um enum sem variantes acessíveis seria inútil.

Em uma biblioteca, `mod estoque;` no `lib.rs` deixa o módulo privado para o
crate. Para outros crates acessarem `meu_crate::estoque`, escreva
`pub mod estoque;`.

## Paths: `crate`, `super` e `self`

Um path diz onde o item mora. Existem duas formas:

- **absoluto**: começa em `crate` (raiz do crate atual) ou no nome de um crate
  externo;
- **relativo**: começa em `self`, `super` ou em um identificador do módulo
  atual.

```rust showLineNumbers
mod a {
    pub fn f() {}

    pub mod b {
        pub fn g() {
            crate::a::f(); // absoluto: raiz do crate
            super::f();    // relativo: sobe para `a`
            self::h();     // relativo: módulo atual (`b`)
        }

        fn h() {}
    }
}
```

`crate::a::f()` é como um caminho absoluto de filesystem. `super::f()` é o
`..`. `self::h()` é o `.`. Não existe `self` como início de path absoluto: ele
sempre aponta para o módulo atual.

## `use`, `as` e `pub use`

Escrever `crate::estoque::relatorio::total` toda hora cansa. `use` traz o nome
para o escopo atual:

```rust showLineNumbers
use crate::estoque::relatorio::total;

fn main() {
    println!("{}", total());
}
```

Use `as` para resolver conflitos ou encurtar nomes:

```rust showLineNumbers
use std::collections::HashMap as Mapa;
use std::fmt::Result as FmtResult;
```

`pub use` reexporta um item: quem usa o crate pode importá-lo pelo caminho
novo. É o que a biblioteca padrão faz com `std::prelude`. No seu crate, é útil
para esconder a estrutura interna e oferecer uma API plana:

<InteractiveCodeSnippet
    src="code/mod8/use-reexport.rs"
    allowExecute={true}
    allowEdit={true} />

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Item privado | `E0603: ... is private` | marque o item e o caminho com `pub` |
| Path inexistente | `E0433: failed to resolve` | confira `crate`/`super` e o `mod` |
| Módulo não declarado | `E0583: file not found for module` | crie o arquivo ou declare o `mod` |
| Arquivo e `mod.rs` juntos | `E0761: file for module ... found at both` | escolha um layout e remova o outro |
| `use` não usado | warning `unused import` | remova ou use `pub use` se for reexportar |
| Campo privado | `E0616: field ... is private` | torne o campo `pub` ou ofereça um construtor |

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

A figura resume a ideia central: o módulo é uma fronteira. O que está dentro
só sai se você declarar `pub`, e o caminho até o item também precisa ser
público.

</div>
<div className="col col--5">

<LessonFigure
    name="seguranca"
    alt="Ferris protegido por uma barreira, representando a privacidade padrão dos módulos e a fronteira entre API pública e detalhe interno."
    caption="Privado por padrão: só sai do módulo o que você marca com pub."
    size="medium"
/>

</div>
</div>

## Resumo

- `mod` declara um módulo filho; não importa os itens dele.
- `use` traz nomes para o escopo atual; `pub use` reexporta.
- Privado é o padrão; `pub` expõe.
- `pub(crate)` e `pub(super)` limitam a visibilidade ao crate ou ao pai.
- `crate::` é absoluto; `super::` sobe um nível; `self::` fica no módulo.
- A árvore de módulos é a árvore de `mod`, não a árvore de pastas.
- Na convenção moderna, `src/estoque.rs` é o pai e `src/estoque/relatorio.rs`
  é o filho.
- `mod.rs` é o estilo antigo; não use `estoque.rs` e `estoque/mod.rs` juntos.

<LessonComplete
    moduleId="rust-basic-module-8"
    lessonId="1-modulos-visibilidade"
/>

Na próxima aula você distribui esses módulos entre uma biblioteca e um binário:
[`lib.rs` e `main.rs`](./2-crates-lib-bin.md).
