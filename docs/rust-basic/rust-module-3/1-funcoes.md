---
sidebar_position: 1
sidebar_label: Funções
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Funções

Até aqui, quase tudo aconteceu dentro de `main`. Funções dividem o programa em
peças nomeadas: cada uma recebe dados, faz uma tarefa e devolve um resultado.

Nesta aula você aprende a declarar funções em Rust, a interpretar a assinatura e
a entender por que a ausência de um simples ponto e vírgula muda o resultado.

## Objetivo

Ao final desta aula, você será capaz de:

- declarar funções com `fn`, nomes em `snake_case` e parâmetros tipados;
- indicar o tipo de retorno com `->` e usar o retorno implícito;
- usar `return` antecipado e devolver tuplas;
- distinguir statements de expressões;
- entender que funções podem ser declaradas antes ou depois de `main`;
- reconhecer o retorno unit `()`.

## Declarando uma função

Uma função tem nome, parâmetros e, opcionalmente, um tipo de retorno:

<InteractiveCodeSnippet
    src="code/mod3/funcoes.rs"
    allowExecute={true}
    allowEdit={true} />

O que muda em relação a Java ou Go:

- **todo parâmetro tem tipo**: não existe inferência na fronteira da função;
- **o retorno vem depois de `->`**, não antes do nome;
- **sem `->`, o retorno é `()`**, o tipo unit;
- nomes de função usam `snake_case`.

Repare em dois detalhes que confundem quem vem de outras linguagens:

- **`main` pode chamar funções declaradas depois dela.** A ordem das declarações
  no arquivo não importa, porque o compilador já conhece todas antes de checar o
  corpo.
- **`saudar` não tem `->`.** Ela devolve o tipo unit, escrito `()`, que é o mesmo
  "nada" que `main` devolve. Toda expressão em Rust tem um valor; quando não há
  valor útil, o valor é `()`.

### O tipo unit `()`

`()` parece estranho, mas é só a forma de dizer "esta função não devolve nada".
Ele aparece quando o retorno é omitido e quando um bloco termina com `;`. Não
precisa ser escrito na maioria dos casos, mas você vai vê-lo nas mensagens de
erro, como em `expected i32, found ()`.

## Statements e expressões

Rust separa duas ideias:

- **statement** executa uma ação e não devolve valor;
- **expressão** produz um valor.

`let` é statement. Soma, chamada de função e bloco são expressões. Essa diferença
explica por que um `;` a mais pode quebrar o código:

<InteractiveCodeSnippet
    src="code/mod3/funcoes-expressao.rs"
    allowExecute={true}
    allowEdit={true} />

O bloco `{ ... }` é uma expressão. O valor dele é o **valor da última linha,
desde que essa linha não termine em `;`**. No exemplo, `largura * altura` vale
`12`, então o bloco vale `12` e `area` recebe `12`.

Quando a última linha termina em `;`, ela vira um statement e o bloco passa a
devolver `()`. Por isso o segundo caso imprime `Nada é unit: ()`.

:::danger[O ponto e vírgula que muda o retorno]
```rust showLineNumbers
fn soma(a: i32, b: i32) -> i32 {
    a + b; // erro: mismatched types
}
```

A mensagem é `expected i32, found ()`. O `;` transformou `a + b` em statement, e
o bloco passou a devolver `()`. A correção é remover o ponto e vírgula da última
expressão ou escrever `return a + b;`.
:::

:::tip[Regra prática]
A última expressão de uma função **não** leva `;`. Se você quer devolver o
valor, deixe a linha "solta". Se quer descartar o valor, aí sim o `;` é
necessário.
:::

## Retorno implícito, `return` e tuplas

Rust prefere o retorno implícito, mas aceita `return` para sair antes do fim:

<InteractiveCodeSnippet
    src="code/mod3/funcoes-retorno.rs"
    allowExecute={true}
    allowEdit={true} />

Três padrões aparecem no exemplo:

- **Retorno implícito.** Em `par_ou_impar`, o `if` é a última expressão e os dois
  braços devolvem o mesmo tipo de tupla `(i32, bool)`.
- **`return` antecipado.** Em `conceito`, o `return 'A';` sai cedo; se a condição
  falhar, o fluxo chega em `'B'`.
- **Tupla como retorno.** `divide` devolve o quociente e um `bool` indicando se
  deu certo, sem precisar de `Result`. `Result` e o operador `?` ficam para
  depois.

Uma função só pode ter **um** tipo de retorno. Se em um caminho você devolve
`(i32, bool)` e em outro devolve `i32`, o compilador recusa com
`mismatched types`. Escolha um formato e mantenha em todos os caminhos.

## Escopo e ordem de declaração

Funções são visíveis no módulo inteiro, independentemente da ordem de
declaração. Por isso este código compila:

```rust showLineNumbers
fn main() {
    println!("{}", dobro(5)); // 10
}

fn dobro(x: i32) -> i32 {
    x * 2
}
```

Já uma variável criada dentro de `dobro` não existe em `main`. Se você precisar
do valor fora, devolva-o pelo retorno. Esse é o critério para decidir o que é
parâmetro (entra) e o que é retorno (sai).

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Esquecer o tipo do parâmetro | erro de sintaxe pedindo `: Tipo` | escrever `a: i32` |
| Deixar `;` no retorno | `expected i32, found ()` | remover o `;` ou usar `return` |
| Misturar tipos de retorno | `mismatched types` | devolver o mesmo tipo em todos os caminhos |
| Nome fora de `snake_case` | aviso `function ... should have a snake case name` | usar `calcular_total`, não `calcularTotal` |
| Chamar função com argumentos a mais | `this function takes 2 arguments but 3 were supplied` | conferir a assinatura |

## Resumo

- `fn nome(param: Tipo) -> Tipo` declara funções; parâmetros sempre têm tipo.
- Nomes usam `snake_case`.
- O bloco de uma função devolve o valor da última expressão sem `;`.
- Um `;` no fim transforma a expressão em statement e devolve `()`.
- `return` sai antecipadamente; tuplas devolvem vários valores.
- Sem `->`, o retorno é o unit `()`.
- Funções podem ser declaradas depois de `main`.

<LessonComplete
    moduleId="rust-basic-module-3"
    lessonId="1-funcoes"
/>

Agora que você sabe separar comportamento em funções, vamos prendê-las ao tipo
certo com os [métodos](./2-metodos.md).
