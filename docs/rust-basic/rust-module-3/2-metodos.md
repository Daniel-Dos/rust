---
sidebar_position: 2
sidebar_label: Métodos e funções associadas
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Métodos e funções associadas

No Módulo 02 você já viu `impl` e métodos com `&self`. Agora vamos olhar para a
decisão de projeto por trás deles: por que pendurar o comportamento no tipo, em
vez de espalhar funções soltas pelo arquivo? E qual a diferença entre `self`,
`&self`, `&mut self` e uma função que não recebe `self`?

## Objetivo

Ao final desta aula, você será capaz de:

- explicar a diferença entre método e função associada;
- usar `Self` e o nome do tipo de forma intercambiável dentro do `impl`;
- escrever construtores `new` e funções associadas como `quadrado`;
- escolher entre `&self`, `&mut self` e `self`;
- encadear métodos e entender por que o autoref permite `p1.distancia(&p2)` e
  `(&p1).distancia(&p2)`.

## Por que método e não função solta

Compare as duas formas de calcular a área de um retângulo:

```rust showLineNumbers
struct Retangulo {
    largura: f64,
    altura: f64,
}

// Função solta: o tipo aparece no parâmetro.
fn area(retangulo: &Retangulo) -> f64 {
    retangulo.largura * retangulo.altura
}

impl Retangulo {
    // Método: o tipo vem do `impl`.
    fn area(&self) -> f64 {
        self.largura * self.altura
    }
}

fn main() {
    let r = Retangulo { largura: 3.0, altura: 4.0 };
    println!("{} {}", area(&r), r.area());
}
```

A função solta obriga quem lê a procurar onde `area` está definida para saber
que ela pertence a `Retangulo`; o método deixa isso explícito na chamada. Com
métodos, ainda dá para ter `area` em tipos diferentes sem conflito de nome e o
editor sugere os métodos depois do ponto, como em Java ou Go.

Rust não exige métodos, mas agrupar o comportamento junto do dado é o padrão
idiomático, pelo mesmo motivo que você guarda `preco` dentro da struct em vez de
em um vetor paralelo.

## `impl`, `Self` e funções associadas

Um bloco `impl` associa funções a um tipo:

<InteractiveCodeSnippet
    src="code/mod3/metodos-associados.rs"
    allowExecute={true}
    allowEdit={true} />

Pontos para observar:

- **`new` não é palavra reservada.** É uma convenção da comunidade: um
  construtor que devolve `Self`.
- **`Self` é o tipo do `impl`.** Dentro de `impl Retangulo`, `Self` e `Retangulo`
  significam a mesma coisa. `Self` é preferido porque continua correto se o tipo
  for renomeado.
- **Funções associadas não recebem `self`.** São chamadas com `Tipo::funcao`,
  como `Retangulo::quadrado(5.0)`. `new` é o caso mais comum, mas você pode ter
  quantas quiser.

:::tip[Mais de um construtor]
Rust não tem sobrecarga de função. Para oferecer caminhos diferentes de criação,
use nomes diferentes, como `new` e `quadrado`, ou `from_*` (`from_str`,
`from_u32`). Todos devolvem `Self` ou algum `Option`/`Result` quando podem falhar.
:::

## Os três receptores

O primeiro parâmetro de um método diz o que ele faz com a instância:

<InteractiveCodeSnippet
    src="code/mod3/metodos-self.rs"
    allowExecute={true}
    allowEdit={true} />

| Receptor | O que faz | Chamado em |
| --- | --- | --- |
| `&self` | lê a instância, sem alterar | variável imutável ou mutável |
| `&mut self` | altera a instância | exige `let mut` |
| `self` | consome a instância | a variável deixa de existir depois |

`finalizar(self)` recebe a instância por valor. Depois da chamada, `contador` não
pode mais ser usado, porque a posse foi transferida para o método. Os detalhes
de **ownership e move** são o assunto do Módulo 04; por enquanto, trate `self`
como "entrego a instância e não recebo de volta".

## Getters, encadeamento e múltiplos `impl`

<InteractiveCodeSnippet
    src="code/mod3/metodos.rs"
    allowExecute={true}
    allowEdit={true} />

Este exemplo reúne quatro ideias:

### Getters

`fn largura(&self) -> f64` devolve o valor de um campo. Um getter só lê, então
usa `&self`. Em Rust não existe a convenção `get_` do Java: o método se chama
`largura`, e o campo também. O compilador distingue os dois pela sintaxe
(`largura` para o campo, `largura()` para o método).

### Encadeamento

`escalar` devolve `&mut Self` em vez de `()`. Isso permite escrever
`retangulo.escalar(2.0).escalar(0.5)`: o resultado da primeira chamada vira o
receptor da segunda.

Se você devolvesse `()`, a segunda chamada não teria em que ser aplicada. Se
devolvesse `Self`, o método estaria consumindo a instância e o encadeamento
também seria possível, mas ao custo de mover o valor. `&mut Self` é a escolha
quando o objetivo é alterar a mesma instância.

### Múltiplos blocos `impl`

Um tipo pode ter vários blocos `impl`. É comum separar o comportamento "principal"
do comportamento utilitário, ou dividir por tema. Nada muda em tempo de
execução: é só organização.

### Autoref

`p1.distancia(&p2)` e `(&p1).distancia(&p2)` funcionam do mesmo jeito. Quando
você escreve `p1.distancia(...)`, o compilador **automaticamente** empresta `p1`
para casar com o receptor `&self`. Isso se chama autoref.

Na prática, você quase nunca escreve `(&p1)` ou `(&mut p1)` na chamada. O
compilador insere o empréstimo necessário.

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Chamar `&mut self` em variável imutável | `cannot borrow ... as mutable` | declarar com `let mut` |
| Usar a instância depois de `self` | `borrow of moved value` | não consumir, ou usar antes |
| Chamar método sem parênteses | `attempted to take value of method` | usar `produto.area()` |
| Chamar função associada como método | `no method named new found` | usar `Produto::new(...)` |
| Tentar sobrecarregar | `duplicate definitions with name new` | criar outro nome |

## Resumo

- Métodos ficam no `impl` e são chamados com ponto.
- `Self` e o nome do tipo são equivalentes dentro do `impl`.
- Funções associadas não recebem `self` e são chamadas com `Tipo::funcao`.
- `new` é convenção, não palavra reservada.
- `&self` lê, `&mut self` altera, `self` consome.
- Devolver `&mut Self` permite encadear alterações.
- Um tipo pode ter vários blocos `impl`.
- O autoref insere `&` ou `&mut` na chamada automaticamente.

<LessonComplete
    moduleId="rust-basic-module-3"
    lessonId="2-metodos"
/>

Com tipos e comportamento organizados, vamos extrair dados com mais precisão no
[pattern matching](./3-pattern-matching.md).
