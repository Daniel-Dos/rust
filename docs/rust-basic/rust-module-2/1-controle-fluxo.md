---
sidebar_position: 1
sidebar_label: Controle de fluxo
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Controle de fluxo

Até aqui seus programas executavam linha após linha, sempre na mesma ordem.
Nesta aula eles passam a **decidir** e a **repetir**. E você vai ver que, em
Rust, até as decisões produzem valores.

## Objetivo

Ao final desta aula, você será capaz de:

- escrever condições com `if`, `else if` e `else`;
- usar `if` como expressão, atribuindo o resultado a uma variável;
- repetir blocos com `loop`, `while` e `for`;
- sair de laços com `break`, pular iterações com `continue` e controlar laços
  aninhados com rótulos.

## `if` é uma expressão

O problema: um cadastro precisa classificar uma pessoa pela idade. Em muitas
linguagens, você escreveria um `if` que apenas executa um bloco. Em Rust, o `if`
também **devolve um valor**. Isso elimina o padrão "declarar variável vazia e
preencher dentro do `if`".

<InteractiveCodeSnippet
    src="code/mod2/controle-if.rs"
    allowExecute={true}
    allowEdit={true} />

Observe três coisas:

1. **`if` sem parênteses.** A condição vai direto entre `if` e `{`. Parênteses
   são aceitos, mas não são necessários, e o código idiomático os omite.
2. **Chaves obrigatórias.** Mesmo para uma única linha, o bloco precisa de `{ }`.
3. **O valor do bloco é o valor da última expressão.** Em
   `if idade >= 18 { "adulto" } else { "menor" }`, o resultado é o texto do
   braço escolhido.

### A condição precisa ser `bool`

Rust não converte números, textos ou ponteiros em verdadeiro/falso. Em
JavaScript, `if ("texto")` executa o bloco; em Python, `if []` não executa. Em
Rust, os dois casos são erro de compilação:

```rust showLineNumbers
fn main() {
    let nome = "Rust";

    // if nome { } // erro: expected `bool`, found `&str`

    if !nome.is_empty() {
        println!("O nome não está vazio");
    }
}
```

Essa exigência parece chata no começo, mas elimina uma fonte clássica de bugs:
`if (x = 0)` em C, que atribui em vez de comparar. Em Rust, `=` não devolve
`bool`, então o compilador recusa. Use `==` para comparar.

### Quando o `if` produz valor, os braços precisam combinar

Um `if` que só executa um bloco não devolve nada para ninguém. Já um `if` usado
como **expressão** devolve um resultado, que normalmente vai para uma variável.
E toda variável tem **um único tipo**, decidido em tempo de compilação.

Veja um caso em que os dois braços produzem texto, então `categoria` é `&str`:

```rust showLineNumbers
fn main() {
    let idade = 20;
    let categoria = if idade >= 18 { "adulto" } else { "menor" };
    println!("{categoria}"); // adulto
}
```

O compilador olha os dois braços para descobrir o tipo do resultado. Se um
devolve número e o outro devolve texto, não há um tipo único para `categoria`:

:::danger[Braços incompatíveis]
```rust showLineNumbers
fn main() {
    let idade = 20;
    let categoria = if idade >= 18 { 1 } else { "menor" };
    // erro: `if` and `else` have incompatible types
}
```
:::

A mensagem quer dizer: "não consigo decidir qual é o tipo do resultado". A
correção é simples: faça os dois braços produzirem o **mesmo tipo**. Use
`"adulto"` e `"menor"`, ou `1` e `0`, mas não um de cada.

:::tip[`else if` é só um `else` com outro `if`]
Não existe um comando especial `else if`: é um `else` cujo bloco contém outro
`if`. Por isso a cadeia é testada de cima para baixo e para no primeiro caso
verdadeiro.
:::

## Repetir com `loop`

`loop` repete para sempre, até um `break`. A diferença em relação às outras
linguagens é que o `break` pode **devolver um valor**, que se torna o resultado
do laço:

```rust title="loop com break que devolve valor" showLineNumbers
fn main() {
    let mut tentativas = 0;

    let senha = loop {
        tentativas += 1;
        if tentativas == 3 {
            break "aberta"; // encerra e devolve o texto
        }
    };

    println!("Porta {senha} após {tentativas} tentativas");
}
```

Saída:

```text
Porta aberta após 3 tentativas
```

`break` com valor só funciona em `loop`. Em `while` e `for`, o `break` encerra
o laço e não devolve nada. Nesses casos, guarde o resultado em uma variável
declarada antes.

### O `mut` do contador

Repare no `let mut tentativas = 0;`. Sem `mut`, a linha `tentativas += 1` seria
recusada com `cannot assign twice to immutable variable`. O `mut` não muda o
tipo da variável: ele apenas libera a escrita. Use-o somente quando o valor
realmente precisa mudar, e o compilador acusa quem tenta alterar sem permissão.

:::danger[Laço infinito de verdade]
Se nenhum caminho executar `break`, o programa fica preso para sempre. Ao
escrever um `loop`, pergunte-se: "qual condição encerra este laço?". Quando a
resposta for uma condição simples, prefira `while` ou `for`.
:::

## Repetir enquanto: `while`

`while` testa a condição **antes** de cada iteração. É a escolha natural quando
o número de repetições depende de algo que muda durante o laço:

```rust showLineNumbers
fn main() {
    let mut contagem = 3;

    while contagem > 0 {
        println!("Faltam {contagem}");
        contagem -= 1;
    }

    println!("Fim da contagem");
}
```

Se a condição já começa falsa, o bloco não executa nenhuma vez. Como Rust não
tem um `do-while` dedicado, quando você precisa executar o corpo pelo menos uma
vez, use `loop` com a condição de saída no fim do bloco.

## Repetir sobre algo: `for`

`for` percorre um **iterador**. Na prática, você vai usá-lo com intervalos e
com coleções, e quase nunca com um contador manual:

```rust showLineNumbers
fn main() {
    // Intervalo inclusivo: 1, 2, 3, 4, 5.
    for numero in 1..=5 {
        println!("{numero}");
    }

    // Intervalo exclusivo: 0, 1, 2, 3, 4.
    for indice in 0..5 {
        println!("Índice {indice}");
    }

    // Sobre uma coleção. O `&` empresta o vetor, então ele continua válido.
    let frutas = vec!["manga", "uva", "caju"];
    for fruta in &frutas {
        println!("Fruta: {fruta}");
    }

    println!("Total de frutas: {}", frutas.len());
}
```

| Escrita | Significado |
| --- | --- |
| `0..5` | de 0 até 4 (o 5 fica de fora) |
| `0..=5` | de 0 até 5 (inclusive) |
| `&vetor` | percorre por referência, sem consumir o vetor |
| `vetor` | consome o vetor: ele não pode ser usado depois |

O último ponto é importante e será detalhado no Módulo 04: `for fruta in &frutas`
**empresta** cada item; `for fruta in frutas` **move** o vetor inteiro para o
laço.

## Rótulos: sair do laço de fora

Em laços aninhados, `break` encerra apenas o laço mais interno. Para encerrar o
de fora, dê um nome ao laço com `'` (apóstrofo) e use esse nome:

```rust showLineNumbers
fn main() {
    'externo: for linha in 1..=3 {
        for coluna in 1..=3 {
            if linha == 2 && coluna == 2 {
                println!("Par ({linha}, {coluna}) encontrado");
                break 'externo;
            }
        }
    }
}
```

O mesmo vale para `continue 'externo`, que salta para a próxima iteração do
laço externo. Rótulos também funcionam em `loop` e `while`.

### Tudo junto

O programa abaixo reúne os três laços e um `break` rotulado. Execute e acompanhe
a ordem das mensagens:

<InteractiveCodeSnippet
    src="code/mod2/controle-loops.rs"
    allowExecute={true}
    allowEdit={true} />

Repare que `loop` devolve `&str` (o valor do `break`), `while` não devolve
nada e `for` percorre sem contador manual. O rótulo `'externo` é o que faz o
programa parar de vez ao encontrar o par `(2, 2)`, em vez de continuar nas
linhas seguintes.

## `match`: a versão expressiva do `if`

Quando há muitos casos possíveis, uma cadeia de `else if` fica difícil de ler.
`match` compara um valor com uma lista de padrões e exige que **todos** os casos
sejam cobertos:

<InteractiveCodeSnippet
    src="code/mod2/controle-match.rs"
    allowExecute={true}
    allowEdit={true} />

<LessonFigure
    name="match"
    alt="Ferris opera uma máquina de triagem com a placa match x, moedas caem em caixas rotuladas Star, Circle e Square(sq), e uma última caixa recolhe o que não casou."
    size="small"
    align="right"
/>

Por enquanto, leia `match` como um `switch` mais rigoroso:

- cada braço é `padrão => resultado`;
- `|` combina padrões e `_` cobre "qualquer outro valor";
- o compilador recusa um `match` que não cubra todos os casos.

O poder real aparece quando os padrões carregam dados. É o assunto da aula 5,
com enums e `Option`.

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar atribuição na condição | `expected bool, found ()` | usar `==` |
| Condição não booleana | `expected bool, found i32` | comparar: `if n != 0` |
| Braços com tipos diferentes | `if and else have incompatible types` | usar o mesmo tipo nos dois braços |
| `break` com valor em `while` | `break with value from a while loop` (E0571) | usar `loop` ou guardar em variável |
| Laço sem saída | o programa não termina | revisar a condição de `break` |

## Resumo

- `if` é expressão e devolve o valor do braço executado.
- A condição precisa ser `bool`; não existe conversão automática.
- `loop` repete até `break`, e o `break` pode devolver um valor.
- `while` testa a condição antes de cada iteração.
- `for` percorre intervalos e coleções; `&` empresta em vez de mover.
- Rótulos (`'externo`) controlam `break` e `continue` em laços aninhados.
- `match` cobre todos os casos e será aprofundado na aula 5.

<LessonComplete
    moduleId="rust-basic-module-2"
    lessonId="1-controle-fluxo"
/>

Agora que o programa sabe decidir e repetir, vamos guardar vários valores em uma
estrutura que cresce: os [vetores](./2-vetores.md).
