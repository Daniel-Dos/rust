---
sidebar_position: 4
sidebar_label: Structs
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Structs

Imagine um cadastro com três vetores paralelos: `ids`, `nomes` e `precos`. Basta
esquecer um `push` em um deles para o produto 3 receber o preço do produto 4.
Uma tupla resolve parte do problema, mas `("Teclado", 199.90)` não diz o que
cada posição significa.

Quem vem de Java provavelmente resolveria isso com uma classe: campos e métodos
no mesmo lugar. Rust separa os dois papéis:

- a **struct** declara os dados;
- o bloco **`impl`** declara o comportamento.

Nesta aula você vê os dois, começando pelo mais simples: criar e usar uma
struct.

## Objetivo

Ao final desta aula, você será capaz de:

- definir uma struct e criar instâncias;
- acessar e alterar campos, entendendo por que `mut` vale para a instância;
- usar field init shorthand e struct update;
- escrever métodos com `&self` e `&mut self` em um bloco `impl`;
- declarar tuple structs;
- relacionar structs com classes de Java.

## Criando a primeira struct

Uma struct tem duas partes: a **definição** (o molde) e as **instâncias** (os
valores concretos).

<InteractiveCodeSnippet
    src="code/mod2/structs-basico.rs"
    allowExecute={true}
    allowEdit={true} />

Leia em três partes:

1. `struct Produto { ... }` cria um **tipo novo**. A partir daí, `Produto` é tão
   concreto quanto `i32` ou `String`.
2. Cada linha dentro das chaves é um **campo**: um nome e um tipo, separados por
   dois-pontos.
3. `Produto { id: 1, ... }` cria uma **instância**, dando valor a todos os
   campos. O acesso usa ponto: `teclado.nome`.

:::info[Vindo de Java]
A sintaxe lembra uma classe, mas o modelo é diferente:

| Java | Rust |
| --- | --- |
| `class Produto { ... }` | `struct Produto { ... }` + `impl Produto` |
| `new Produto(1, "Teclado", 199.90)` | `Produto { id: 1, nome: ..., preco: ... }` |
| `this.nome` | `self.nome` |
| `public` / `private` | `pub` e módulos (Módulo 08) |
| `toString()` | `#[derive(Debug)]` + `{:?}` |
| campo `final` | não existe: `mut` é da variável inteira |
| herança | composição e traits (Módulo 05) |

Não há construtor embutido nem sobrecarga: `new` é apenas uma função associada
que você escreve. E não há `null`: todo campo tem um valor do tipo declarado.
:::

### Todos os campos precisam de valor

Em Java, um campo de objeto sem inicialização ganha o valor padrão do tipo
(`0`, `false`, `null`). Em Rust não existe valor padrão implícito: a instância
só nasce quando **todos** os campos foram preenchidos.

:::danger[Campo faltando]
```rust showLineNumbers
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
}

fn main() {
    let teclado = Produto { id: 1, nome: String::from("Teclado") };
    // erro: missing field `preco` in initializer of `Produto`
}
```
:::

Preencher tudo é chato, mas elimina a categoria de bug em que um campo fica
"vazio" sem ninguém perceber. Na próxima aula, `Option` mostra como representar
ausência de forma explícita.

### A ordem não importa; os nomes, sim

Os campos podem ser informados em qualquer ordem. O compilador confere nome e
tipo de cada um.

### `mut` vale para a instância inteira

Em Java, cada campo pode ser `final` ou não. Em Rust não existe `final` por
campo: o `mut` fica na **variável** que guarda a instância e vale para a struct
toda.

<InteractiveCodeSnippet
    src="code/mod2/structs-mut.rs"
    allowExecute={true}
    allowEdit={true} />

Três pontos importantes:

1. `let mut produto` cria uma instância **gravável**; `let fixo` cria uma
   somente leitura.
2. O erro `cannot assign to fixo.preco` acontece na linha da atribuição, não na
   definição da struct.
3. `mut` na variável é diferente de `&mut self` nos métodos: o primeiro libera a
   escrita para quem é dono; o segundo empresta a instância para um método
   alterar. Os métodos vêm a seguir.

### Field init shorthand

Quando a variável tem o mesmo nome do campo, basta citá-la uma vez. O mesmo
espírito de `this.nome = nome` em um construtor Java, mas sem a repetição:

```rust showLineNumbers
struct Produto {
    nome: String,
    preco: f64,
}

fn main() {
    let nome = String::from("Teclado");
    let preco = 199.90;

    // Equivale a `Produto { nome: nome, preco: preco }`.
    let produto = Produto { nome, preco };
    println!("{}: {:.2}", produto.nome, produto.preco);
}
```

Atenção: o `String` de `nome` é **movido** para dentro da struct. Depois disso,
usar `nome` diretamente é erro (`borrow of moved value`). O Módulo 04 explica o
motivo em detalhe; por enquanto, trate a variável como "entregue" à struct.

### Struct update

Para criar uma instância parecida com outra, informe só o que muda e use `..`:

```rust showLineNumbers
#[derive(Debug)]
struct Produto {
    id: u32,
    nome: String,
    preco: f64,
    ativo: bool,
}

fn main() {
    let mouse = Produto {
        id: 2,
        nome: String::from("Mouse"),
        preco: 89.90,
        ativo: true,
    };

    let mouse_sem_fio = Produto {
        id: 3,
        nome: String::from("Mouse sem fio"),
        ..mouse // reaproveita `preco` e `ativo`
    };

    println!("{mouse_sem_fio:?}");
}
```

`..mouse` preenche os campos restantes a partir de `mouse`. Se algum desses
campos for `String` (ou outro tipo sem `Copy`), ele é movido, e a variável
original fica **parcialmente movida**. Para evitar isso, informe manualmente os
campos "pesados" ou use `.clone()` quando o custo for aceitável.

## Métodos com `impl`

Uma struct guarda dados; o comportamento fica em um bloco `impl`:

<InteractiveCodeSnippet
    src="code/mod2/structs-metodos.rs"
    allowExecute={true}
    allowEdit={true} />

`format!` funciona como `println!`, mas devolve a `String` formatada em vez de
imprimir; é o que permite ao método `resumo` devolver um texto.

Três detalhes:

1. **`Self`** (com maiúscula) é o tipo do `impl`; aqui, `Produto`.
2. **`&self`** é um empréstimo: o método lê a struct e ela continua existindo
   depois da chamada. Use quando o método só consulta.
3. **`&mut self`** permite alterar. Para chamar um método assim, a variável
   precisa ser declarada `mut`. Repare no `let mut teclado` do exemplo.

Um método **sem** `self` é chamado de função associada. `Produto::new(...)` é o
padrão mais comum para construir instâncias. Funções em profundidade (incluindo
parâmetros e retorno) ficam para o Módulo 03.

:::info[`self` é o `this` do Rust, com uma diferença]
Em Java, todo método recebe `this` implicitamente e pode alterar o objeto. Em
Rust, o primeiro parâmetro diz o que o método faz com a instância:

- `&self`: **lê** a instância (o equivalente a um getter);
- `&mut self`: **altera** a instância (o equivalente a um setter);
- `self` (sem `&`): **consome** a instância; ela não pode ser usada depois
  (ownership, Módulo 04).

Por isso o compilador exige `let mut` na variável: sem isso, não existe
permissão para um método `&mut self`.

`new` não é palavra reservada nem construtor automático: é só uma função
associada que devolve `Self`, uma convenção da comunidade.
:::

:::tip[`#[derive(Debug)]`]
Para imprimir a struct inteira com `{:?}`, ela precisa implementar `Debug`. A
linha `#[derive(Debug)]` acima da definição pede ao compilador para gerar essa
implementação. Sem ela, `println!("{produto:?}")` não compila. Traits são o tema
do Módulo 05; aqui basta saber que a derivação existe e é gratuita.
:::

## Tuple structs

Quando os campos não precisam de nome, use uma **tuple struct**:

```rust showLineNumbers
struct Ponto(f64, f64);

fn main() {
    let origem = Ponto(0.0, 0.0);
    let destino = Ponto(3.0, 4.0);

    println!("De ({}, {}) até ({}, {})", origem.0, origem.1, destino.0, destino.1);
}
```

Acesso por `.0`, `.1`, como em tuplas. A diferença é que a tuple struct é um
**tipo novo**: `Ponto` não é o mesmo tipo que `(f64, f64)`, o que evita passar o
valor errado para a função errada.

Existe também a **unit struct**, sem campos (`struct Marca;`), útil para marcar
comportamentos. Você verá usos quando estudar traits.

## Campos com `String`, não com `&str`

Quem vem de outras linguagens tenta declarar `nome: &str` na struct. O
compilador recusa:

```rust showLineNumbers
struct Produto {
    nome: &str, // erro: missing lifetime specifier
}
```

Uma struct que guarda uma referência precisa declarar por quanto tempo essa
referência é válida. São os *lifetimes*, que você estuda no Módulo 04. Por
enquanto, use `String`: a struct é dona do texto e não depende de ninguém.

```rust showLineNumbers
struct Produto {
    nome: String, // a struct é dona do nome
}

fn main() {
    let nome = String::from("Teclado");
    let produto = Produto { nome };
    println!("{}", produto.nome);
}
```

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Esquecer um campo | `missing field nome in initializer of Produto` | informar todos os campos |
| Nome de campo errado | `struct Produto has no field named descricao` | conferir a definição |
| Chamar `&mut self` em variável imutável | `cannot borrow as mutable, as it is not declared as mutable` | declarar com `let mut` |
| Tentar `toString()` | `no method named toString found` | usar `{:?}` com `#[derive(Debug)]` |
| Imprimir a struct com `{}` | `Produto doesn't implement std::fmt::Display` | usar `{:?}` com `#[derive(Debug)]` |
| Usar variável movida para a struct | `borrow of moved value` | usar antes de mover ou clonar |
| Struct update com campo sem `Copy` | `use of partially moved value` | informar o campo manualmente |

## Resumo

- Structs agrupam campos nomeados em um tipo próprio; em Java, lembre de uma
  classe **sem** herança e **sem** métodos dentro do corpo.
- A definição é um molde; a instância exige valor em todos os campos.
- `mut` vale para a instância inteira (não existe `final` por campo).
- Field init shorthand e `..` reduzem repetição.
- `impl` concentra os métodos; `&self` lê, `&mut self` altera e `self` consome.
- `#[derive(Debug)]` permite imprimir com `{:?}`. É o `toString()` do Rust.
- Use `String` nos campos; referências exigem lifetimes (Módulo 04).

<LessonComplete
    moduleId="rust-basic-module-2"
    lessonId="4-structs"
/>

Structs descrevem **um** formato de dado. Quando o valor pode assumir formas
diferentes, a ferramenta certa são os [enums e `Option`](./5-enums-option.md).
