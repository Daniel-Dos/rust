---
sidebar_position: 4
sidebar_label: Proc-macros
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Proc-macros

## Objetivo

Ao final desta aula, você será capaz de:

- distinguir `derive`, attribute e function-like;
- explicar por que proc-macros vivem em um crate separado;
- ler um `derive` escrito com `syn` e `quote`;
- decidir quando macro declarativa não basta e proc-macro é necessária.

## O que muda em relação a `macro_rules!`

Uma proc-macro é um **programa** que o compilador executa durante a compilação.
Ela recebe os tokens do item anotado, monta uma árvore sintática (com `syn`) e
devolve tokens novos (com `quote`). Como é código Rust de verdade, pode
inspecionar nomes de campos, tipos e atributos: exatamente o que
`macro_rules!` não consegue.

O preço: vive em um crate separado, com `proc-macro = true` no `Cargo.toml`,
compila mais devagar e o erro só aparece depois de expandir. Por isso a regra
prática é: **comece por `macro_rules!`; vá de proc-macro quando precisar olhar
dentro de um tipo.**

## Os três tipos

| Tipo | Como você chama | Exemplo real |
| --- | --- | --- |
| `derive` | `#[derive(MeuTrait)]` em struct/enum | `Serialize`, `Debug`, `Clone` |
| attribute | `#[minha_macro(...)]` em item | `#[tokio::main]`, `#[axum::debug_handler]` |
| function-like | `minha_macro!(...)` | `sqlx::query!`, `html!` |

`derive` gera `impl` a partir da definição; attribute **substitui ou adiciona**
código ao item anotado; function-like parseia tokens livres com a gramática que
você definir (por isso aparece em macros de SQL e de HTML).

## Usando uma proc-macro sem escrever uma

O jeito mais rápido de entender o efeito é ver uma em ação. `Serialize` não é
uma função: o derive gera, campo a campo, o código que converte a struct em
JSON.

<InteractiveCodeSnippet
    src="code/mod13/proc-macro-uso.rs"
    allowExecute={true}
    allowEdit={true} />

```text
json: {"sku":"SKU-001","quantidade":3}
de volta: Produto { sku: "SKU-001", quantidade: 3 }
```

O que observar:

- nenhuma implementação de `Serialize` foi escrita à mão; o derive gerou uma
  `impl Serialize for Produto` com `sku` e `quantidade`;
- a ordem dos campos no JSON segue a ordem da struct;
- `Deserialize` é um segundo derive, independente: você escolhe quais traits
  gerar (e pode usar `#[serde(rename = "...")]` para ajustar o mapeamento).

Sem o derive, você escreveria à mão um `impl` com `serialize_struct`,
`serialize_field` e tratamento de erro para cada campo, e repetiria isso em
toda struct do catálogo.

## Escrevendo um `derive` mínimo

O código abaixo é de um crate **separado** (não roda no Playground):

```rust showLineNumbers
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput};

#[proc_macro_derive(Campos)]
pub fn campos(input: TokenStream) -> TokenStream {
    let entrada = parse_macro_input!(input as DeriveInput);
    let nome = &entrada.ident;

    let lista = match &entrada.data {
        Data::Struct(dados) => dados
            .fields
            .iter()
            .filter_map(|campo| campo.ident.as_ref())
            .map(|campo| campo.to_string())
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    };

    let expansao = quote! {
        impl #nome {
            pub fn campos(&self) -> &'static str {
                #lista
            }
        }
    };

    expansao.into()
}
```

Leia em quatro camadas:

1. **entrada**: `TokenStream` é a sequência de tokens do item anotado;
2. **parse**: `parse_macro_input!` + `DeriveInput` viram a AST da struct;
3. **geração**: `quote!` monta tokens; `#nome` e `#lista` interpolam valores;
4. **saída**: `.into()` converte para `TokenStream`.

Aplicado a esta struct:

```rust showLineNumbers
#[derive(Campos)]
struct Produto {
    sku: String,
    quantidade: u32,
}
```

o compilador insere este código, e `produto.campos()` imprime `sku, quantidade`:

```rust showLineNumbers
impl Produto {
    pub fn campos(&self) -> &'static str {
        "sku, quantidade"
    }
}
```

O crate de origem precisa declarar as dependências (versões atuais na data do
curso):

```toml showLineNumbers
[lib]
proc-macro = true

[dependencies]
syn = { version = "2", features = ["full"] }
quote = "1"
```

:::info[O snippet completo fica no repositório]
O arquivo exibido no curso é
[`proc-macro-codigo.rs`](https://github.com/daniel-dos/rust/blob/main/static/code/mod13/proc-macro-codigo.rs).
Para rodar localmente: `cargo new --lib catalogo-derive`, configure o
`Cargo.toml` acima e adicione o crate como dependência de quem usa o derive.
Proc-macro **não** compila no Playground porque lá o crate é um binário.
:::

## Attribute e function-like: o mesmo mecanismo

- **attribute** recebe o item anotado e devolve outro item. `#[tokio::main]`
  transforma sua `fn main` em uma `fn main` que cria o runtime e chama
  `block_on`. `#[axum::debug_handler]` injeta checagens de tipos para melhorar a
  mensagem de erro.
- **function-like** recebe qualquer token e devolve qualquer token.
  `sqlx::query!("SELECT ...")` parseia o SQL e gera código de consulta checado
  em compilação, algo impossível para uma função normal.

Os três compartilham `TokenStream` na entrada e na saída. Muda só o contexto que
o compilador entrega.

## Quando ir de proc-macro

| Necessidade | Solução |
| --- | --- |
| Repetir código por formato de argumentos | `macro_rules!` |
| Gerar `impl` a partir dos campos de uma struct | `derive` |
| Alterar o comportamento de um item anotado | attribute |
| Parsear linguagem própria (SQL, HTML, regex) | function-like |
| Comportamento diferente por tipo | trait, não macro |

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| Tentar proc-macro no Playground | erro de crate type | compile localmente |
| `#[derive]` sem o trait implementado | método não encontrado | o derive precisa gerar a `impl` |
| `syn` sem a feature necessária | item não parseia | habilite `full` conforme o caso |
| `quote!` com variável não interpolada | o nome literal aparece no código | use `#nome` |
| Esperar erro na linha do campo | span aponta a expansão | teste com `cargo expand` |
| Ordem de atributos ignorada | macros em ordem inesperada | atributos externos rodam antes |

</div>
<div className="col col--5">

<LessonFigure
    name="match"
    alt="Ferris diante de peças que se encaixam como um quebra-cabeça, representando o parse de tokens em árvore sintática e a geração de código."
    caption="A proc-macro casa tokens, monta a AST e devolve código novo."
    size="medium"
/>

</div>
</div>

## Resumo

- Proc-macro é programa de compilação: recebe `TokenStream`, parseia com `syn`,
  gera com `quote`.
- Os três tipos são `derive`, attribute e function-like; muda o contexto de
  entrada.
- Derive gera `impl` a partir da estrutura; é o que `Serialize` faz.
- Use proc-macro só quando precisar inspecionar tipos, campos ou atributos.

<LessonComplete
    moduleId="rust-middle-module-3"
    lessonId="4-proc-macros"
/>

Falta a pergunta mais importante: quando **não** escrever uma macro. Próxima
aula: [Ecossistema e quando não usar](./5-ecossistema-quando-nao-usar.md).
