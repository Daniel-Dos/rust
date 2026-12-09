---
sidebar_position: 2
sidebar_label: Vetores (Vec)
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Vetores (`Vec<T>`)

Um array tem tamanho fixo: se você criou `[1, 2, 3]`, não há como acrescentar um
quarto item. Mas listas do mundo real crescem: itens de um carrinho, tarefas de
um projeto, produtos de um catálogo. Para isso existe o **vetor**.

## Objetivo

Ao final desta aula, você será capaz de:

- criar vetores com `Vec::new()` e `vec![]`;
- adicionar e remover itens com `push` e `pop`;
- escolher entre indexação (`v[0]`) e acesso seguro com `.get()`;
- percorrer um vetor por referência imutável (`&v`) e mutável (`&mut v`);
- reconhecer o erro de misturar `&` e `&mut` no mesmo vetor.

## Criando vetores

`Vec<T>` é uma sequência de valores **do mesmo tipo**, guardada no heap, que
pode crescer e encolher. O `T` é o tipo dos itens (um parâmetro de tipo;
generics ficam para o Módulo 05): `Vec<i32>`, `Vec<String>`, `Vec<f64>`.

<InteractiveCodeSnippet
    src="code/mod2/vec.rs"
    allowExecute={true}
    allowEdit={true} />

Há duas formas principais de criar: `Vec::new()`, que começa vazio e, sem um
`push` de onde inferir, precisa do tipo anotado (`Vec<i32>`), e a macro
`vec![...]`, que já cria preenchido.

### Por que às vezes o tipo é obrigatório

O compilador infere o tipo de um vetor pelos valores que entram nele. Se o vetor
nunca recebe valor, não há de onde inferir:

:::danger[Tipo não inferido]
```rust showLineNumbers
fn main() {
    let v = Vec::new();
    println!("{}", v.len());
    // erro: type annotations needed
}
```
:::

Com `let mut v: Vec<String> = Vec::new();` ou com um `push` logo depois, o tipo
fica claro.

:::info[De `&str` para `String`]

O literal `"Ana"` é `&str` (Módulo 01). Um `Vec<String>`, porém, guarda textos
que pertencem ao vetor, e cada item precisa ser `String`. Para converter,
existem duas formas equivalentes:

- `String::from("Ana")`: forma explícita, usada neste curso;
- `"Ana".to_string()`: a que você encontra com mais frequência em código de
  terceiros.

```rust showLineNumbers
fn main() {
    let mut nomes: Vec<String> = Vec::new();
    nomes.push(String::from("Ana"));
    nomes.push("Bia".to_string());
    println!("{nomes:?}");
}
```

Sem a conversão, `vec!["Ana"]` anotado como `Vec<String>` falha com
`expected String, found &str`. Os detalhes de posse ficam para o Módulo 04; por
ora, lembre: **literal é `&str`, dono do texto é `String`**.
:::

### Operações básicas

| Operação | O que faz |
| --- | --- |
| `v.push(item)` | adiciona ao fim |
| `v.pop()` | remove e devolve o último item (`Option<T>`) |
| `v.len()` | quantidade de itens |
| `v.is_empty()` | `true` se não há itens |
| `v.clear()` | remove todos |
| `v.contains(&item)` | `true` se o item existe |

Repare que `pop()` devolve `Option<T>`: um vetor vazio não tem último item, e o
tipo obriga você a lidar com isso. Vamos abrir essa "caixa" na aula 5; por
enquanto, `{:?}` mostra o conteúdo.

## Indexar ou acessar com segurança?

Existem duas formas de pegar um item pela posição, e a diferença é importante.
Execute e descomente a última linha para ver o que muda:

<InteractiveCodeSnippet
    src="code/mod2/vec-get.rs"
    allowExecute={true}
    allowEdit={true} />

- `numeros[9]` **entra em pânico** em tempo de execução: `index out of bounds`.
- `numeros.get(9)` devolve `None`, e o programa continua.

:::tip[Regra prática]
Use `v[i]` quando o índice é garantido (por exemplo, dentro de um `for` que
percorre `0..v.len()`). Use `.get(i)` quando o índice vem de fora: entrada do
usuário, cálculo, outra parte do sistema.
:::

O índice é sempre `usize`, o tipo usado para tamanhos e posições.

## Percorrer o vetor

Há três formas de percorrer, e cada uma tem um efeito diferente sobre a posse do
vetor:

<InteractiveCodeSnippet
    src="code/mod2/vec-iteracao.rs"
    allowExecute={true}
    allowEdit={true} />

### O que é o `*`?

No laço com `&mut`, cada `preco` é uma **referência** (`&mut f64`), não o número.
O `*` é o operador de **desreferência**: ele abre a referência e chega ao valor.

```rust showLineNumbers
let mut precos = vec![10.0, 20.0];
for preco in &mut precos {
    *preco *= 1.1; // altera o valor apontado, não a referência
}
```

Guarde a relação entre os símbolos:

| Escrita | O que faz |
| --- | --- |
| `&valor` | cria uma referência para leitura |
| `&mut valor` | cria uma referência para alteração |
| `*referencia` | acessa o valor por trás da referência |

Você vai encontrar `*` sempre que precisar **alterar algo através de `&mut`**.
O modelo completo de ownership e borrowing fica para o Módulo 04; por ora, a
regra é: **`&` lê, `&mut` altera, `*` abre a referência para mexer no valor, e
sem `&` o laço leva o vetor**.

### `let mut` e `&mut` não são a mesma coisa

Essa é a confusão mais comum nesta altura do curso. São duas permissões
diferentes:

| Escrita | Pergunta que responde |
| --- | --- |
| `let mut v` | "eu, dono do vetor, posso alterá-lo?" |
| `&mut v` | "posso emprestar o vetor para alguém alterar durante um tempo?" |

Sem `let mut`, você não consegue chamar `push`, `pop` nem atribuir a `v[0]`.
Sem `&mut`, outra função ou laço não consegue alterar os itens. As duas são
necessárias quando o plano é modificar dados emprestados.

## A regra de ouro: `&` e `&mut` não convivem

O compilador impede que você altere o vetor enquanto alguém o está lendo. Um
`push` pode realocar o buffer do vetor, e uma referência antiga passaria a
apontar para memória inválida:

:::danger[Empréstimo conflitante]
```rust showLineNumbers
fn main() {
    let mut numeros = vec![1, 2, 3];

    let primeiro = &numeros[0]; // empréstimo imutável
    numeros.push(4);            // erro: empréstimo mutável com um imutável ativo
    println!("{primeiro}");
}
```
Mensagem: `cannot borrow numeros as mutable because it is also borrowed as immutable`.
:::

A correção é encerrar o empréstimo antes de alterar. Por exemplo, copie o valor
(`let primeiro = numeros[0];`) ou imprima antes do `push`.

## Vetor ou array?

| | Array `[T; N]` | Vetor `Vec<T>` |
| --- | --- | --- |
| Tamanho | fixo, definido no tipo | dinâmico |
| Onde vive | stack (quando local) | buffer no heap |
| Cresce? | não | sim (`push`) |
| Uso típico | quantidade conhecida em compilação | listas que variam |

Na dúvida, use `Vec`. Array fica para casos em que o tamanho é parte do
problema, como uma semana de 7 dias ou uma matriz 3x3.

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Índice fora dos limites | `index out of bounds: the len is 3 but the index is 9` | usar `.get()` ou validar o índice |
| Ler e alterar ao mesmo tempo | `cannot borrow ... as mutable because it is also borrowed as immutable` | encerrar o empréstimo antes |
| Mover item para fora do vetor | `cannot move out of index of Vec<String>` | usar `&v[0]`, `.get(0)` ou `.remove(0)` |
| Tipo do vetor não inferido | `type annotations needed` | anotar `Vec<T>` ou adicionar um item |

O terceiro erro merece um exemplo, porque surpreende quem vem de linguagens com
coleta de lixo:

```rust showLineNumbers
fn main() {
    let nomes = vec![String::from("Ana")];

    // let primeiro = nomes[0]; // erro: cannot move out of index
    let primeiro = &nomes[0];    // ok: apenas empresta
    println!("{primeiro}");
}
```

## Resumo

- `Vec<T>` é uma lista dinâmica de itens do mesmo tipo.
- `Vec::new()` cria vazio; `vec![]` cria preenchido.
- `push` adiciona, `pop` remove e devolve `Option<T>`.
- `v[i]` pode entrar em pânico; `.get(i)` devolve `Option`.
- `&v` lê, `&mut v` altera, e os dois não podem coexistir.
- Quando o tamanho é fixo e conhecido, um array basta.

<LessonComplete
    moduleId="rust-basic-module-2"
    lessonId="2-vetores"
/>

Listas guardam itens em ordem. Quando a pergunta é "qual o valor desta chave?",
a estrutura certa é outra: os [mapas](./3-mapas.md).
