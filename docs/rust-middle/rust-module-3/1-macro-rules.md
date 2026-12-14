---
sidebar_position: 1
sidebar_label: Fundamentos de macro_rules!
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Fundamentos de `macro_rules!`

## Objetivo

Ao final desta aula, você será capaz de:

- explicar o que uma macro faz em tempo de compilação e por que não é
  substituição de texto;
- escrever `macro_rules!` com um ou mais braços;
- escolher o fragmento certo para cada argumento;
- reconhecer uma chamada de macro no código que já escreve.

## Uma macro é um casador de padrões de sintaxe

Uma função recebe **valores**. Uma macro recebe **código-fonte** e devolve
mais código-fonte. O compilador expande a chamada antes de checar tipos, como
se você tivesse digitado o resultado.

Cada linguagem resolveu isso de um jeito diferente, e a diferença de **quando**
e **sobre o quê** a metaprogramação roda explica boa parte do resto:

| Linguagem | Mecanismo mais próximo | Roda | O que recebe |
| --- | --- | --- | --- |
| C | `#define` (pré-processador) | antes do parse | tokens de pré-processamento |
| Go | nenhum; `go generate` + ferramenta | antes do build | arquivos `.go` |
| Java | processador de anotações (Lombok, MapStruct) | durante a compilação | AST de anotações |
| Python | decoradores e metaclasses | em runtime, ao definir | objetos |
| Rust | `macro_rules!` e proc-macros | durante a compilação | tokens/AST |

Rust fica no meio do caminho entre C e Java: casa **sintaxe** (como o
pré-processador) mas produz código que o compilador valida (como um processador
de anotações). Não existe `eval` nem substituição textual de tokens como no C:
uma expansão inválida é erro de compilação, não surpresa em runtime:

```rust showLineNumbers
macro_rules! soma_tres {
    ($a:expr, $b:expr, $c:expr) => {
        $a + $b + $c
    };
}

fn main() {
    println!("{}", soma_tres!(1, 2, 3)); // vira 1 + 2 + 3
}
```

:::info[Macros didáticas]
`soma_tres!` e, mais adiante, `total!` existem só para mostrar a sintaxe. Em
código real, somar ou multiplicar valores é trabalho de função: ela é testável,
aparece no autocomplete e devolve mensagem de erro melhor. O critério completo
está na [aula 5](./5-ecossistema-quando-nao-usar.md).
:::

Dois efeitos práticos dessa escolha:

- o compilador valida a expansão: um argumento errado gera erro de Rust normal,
  com span apontando o local da chamada;
- a macro não vê tipos. Ela sabe que recebeu uma **expressão**, não que ela é
  `i64` ou `String`. Quem resolve tipos é o compilador depois da expansão.

## Rust × Go × Java × Python: onde a macro entra

Go não tem macro: não existe expansão em tempo de compilação. O que existe é
**geração de código por ferramenta**: `//go:generate` marca um comando que você
roda à mão (`go generate`) para escrever arquivos `.go` antes do build
(`stringer`, `mockgen`, `sqlc`). O resultado é código comum, versionado no
repositório; não há sintaxe nova.

Java chega mais perto com **processador de anotações**: ele roda durante a
compilação, lê a anotação e gera `.java` (é assim que Lombok e MapStruct
funcionam). Python fica no outro extremo: o decorador roda **em runtime**, no
momento em que a função ou classe é definida, e envolve o objeto: não gera
sintaxe nova.

Em Rust, `#[derive(Serialize)]` e `println!` fazem o mesmo trabalho **dentro** do
compilador, sem arquivo intermediário:

| Necessidade | Rust | Go | Java | Python |
| --- | --- | --- | --- | --- |
| Variádicos com formato | `println!` (checagem em compilação) | `fmt.Printf` (runtime; `go vet` ajuda) | `String.format` (runtime) | f-string/`format` (runtime) |
| Código derivado de um tipo | `#[derive(...)]` | gerador + `//go:generate` | processador de anotações | `@dataclass` (runtime) |
| Açúcar de sintaxe local | `macro_rules!` | helper explícito | anotação + processor | decorador |
| Comportamento por tipo | trait ou generics | interface ou generics | interface ou generics | duck typing / `Protocol` |
| Depurar o que foi gerado | `cargo expand` | debugger, arquivo no repo | debugger, fontes em `target/` | `inspect`, debugger |

Um contraste que aparece no dia a dia:

```go showLineNumbers
// Go: o verbo errado só aparece na saída, em runtime.
fmt.Printf("sku: %d\n", "SKU-001") // imprime sku: %!d(string=SKU-001)
```

```rust showLineNumbers
// Rust: o tipo que não implementa `Display` não compila.
let itens: Vec<i32> = vec![1, 2];
println!("itens: {}", itens); // erro[E0277]: `Vec<i32>` não implementa `Display`
```

Java e Python ficam no meio: `String.format("%d", "SKU-001")` compila e lança
`IllegalFormatConversionException` ao executar; `f"{valor:d}"` com `str` lança
`ValueError` na hora de formatar. Em Rust, o tipo incompatível nem gera binário.

E o custo é o inverso: em Go e Java, o código gerado é visível e depurável com o
debugger comum, mas exige rodar a ferramenta e manter o arquivo gerado; em
Python, o decorador é fácil de escrever e impossível de checar antes de rodar;
em Rust, a expansão é invisível, o que dá mais poder e exige `cargo expand`
quando algo dá errado. Nenhuma das quatro é melhor em tudo: cada uma troca
poder de metaprogramação por previsibilidade.

## Braços: a macro escolhe pelo formato, não pelo valor

Cada braço começa com um padrão. O compilador tenta os braços **na ordem** e
usa o primeiro que casa:

```rust showLineNumbers
macro_rules! rotulo {
    // 1) um identificador vira o próprio nome, como string
    ($nome:ident) => { stringify!($nome).to_owned() };
    // 2) uma expressão vira texto pelo Display
    ($nome:expr) => { $nome.to_string() };
    // 3) um par vira "valor unidade"
    ($nome:expr, $unidade:expr) => { format!("{} {}", $nome, $unidade) };
}
```

Quatro detalhes que costumam morder:

1. **ordem importa**: `$nome:ident` antes de `$nome:expr` é proposital. Um
   `ident` também casa como `expr`; invertendo, o primeiro braço nunca seria
   alcançado para nomes.
2. **cada braço é uma lista de tokens**: `=>` separa padrão e expansão, e a
   expansão precisa ser uma expressão, um bloco ou uma sequência de itens.
   Quando ela tem `let`, escreva `{{ ... }}`: as chaves externas delimitam a
   expansão do braço e as internas formam um bloco Rust válido.
3. **A vírgula é literal**: `($nome:expr)` não aceita `rotulo!(42,)`. O padrão
   precisa prever a vírgula; `$(,)?` a torna opcional, como a próxima aula
   detalha:

   ```rust showLineNumbers
   macro_rules! rotulo {
       ($nome:expr $(,)?) => { $nome.to_string() };
   }
   ```

4. **o delimitador é livre**: toda macro aceita `()`, `[]` ou `{}` na chamada e
   no padrão. `vec![...]`, `println!(...)` e `vec! { ... }` usam o mesmo
   mecanismo; a escolha é estilística.

## Fragmentos: o que cada `$x:...` aceita

| Fragmento | Casa com | Exemplo |
| --- | --- | --- |
| `expr` | qualquer expressão | `1 + 2`, `&sku`, `vec![1]` |
| `ident` | identificador | `quantidade`, `sku` |
| `ty` | tipo | `Vec<String>`, `u32` |
| `literal` | literal | `"SKU-001"`, `42`, `true` |
| `path` | caminho | `std::io::Result` |
| `tt` | **um** token qualquer | `(`, `+`, `nome` |
| `block` | bloco `{ ... }` | `{ let x = 1; x }` |
| `stmt` | statement | `let x = 1;` |
| `item` | item (fn, struct...) | `fn f() {}` |

`tt` é a válvula de escape: quando a gramática do argumento é livre (DSL
própria, como `html!` ou `sql!`), você casa token por token e monta o que
quiser. Para o resto, prefira o fragmento mais específico possível, que dá
mensagens de erro melhores.

## Exemplo: uma macro com três formatos

<InteractiveCodeSnippet
    src="code/mod13/macro-basico.rs"
    allowExecute={true}
    allowEdit={true} />

```text
rotulo: quantidade
rotulo: 42
rotulo: 10 un
total: 2100
```

O que observar:

- `rotulo!(quantidade)` casa o braço `ident` e imprime o **nome**, não o valor
  da variável;
- `rotulo!(42)` cai no braço `expr` e usa `to_string`;
- `rotulo!(10, "un")` só casa o terceiro braço: os dois primeiros não têm
  vírgula no padrão;
- `total!(quantidade, 1050)` expande para `quantidade * 1050`, sem função
  intermediária. Se você trocar por `total!("2", 1050)`, o erro aparece na
  expansão, apontando `*`.

:::info[Macros do dia a dia]
`println!`, `format!`, `vec!`, `assert_eq!`, `matches!` e `write!` são todas
`macro_rules!`. Elas existem porque precisam aceitar **quantidade variável** de
argumentos e checar a string de formato em tempo de compilação, algo que uma
função não consegue.
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| Braço genérico antes do específico | o específico nunca é alcançado | ordene do mais restrito ao mais amplo |
| Fragmento `expr` para sintaxe livre | erro de parse no argumento | use `tt` e monte manualmente |
| Esquecer vírgula no padrão | chamada com vírgula não casa | inclua `,` no padrão ou `$(,)?` |
| Esperar que a macro veja tipos | ela só vê sintaxe | deixe o compilador checar após expandir |
| Expansão com `let` sem bloco | erro de expressão no meio de `match` | use `{{ ... }}` quando precisar de statements |
| Nome do módulo conflitando | erro de macro não encontrada | `#[macro_export]` e `crate::` (próximas aulas) |

</div>
<div className="col col--5">

<LessonFigure
    name="cargo"
    alt="Ferris ao lado de uma caixa de carga etiquetada, representando a macro que empacota código e o entrega pronto ao compilador."
    caption="A macro empacota código; quem monta o resultado é o compilador."
    size="medium"
/>

</div>
</div>

## Resumo

- Macro recebe sintaxe e devolve sintaxe; a expansão é validada pelo compilador
  antes da checagem de tipos.
- Braços são testados na ordem; o padrão é decidido pelo **formato**, não pelo
  valor.
- Escolha o fragmento mais específico que funcione; `tt` é para sintaxe livre.
- Sem `#[macro_export]`, a macro só existe onde foi definida (assunto da aula 3).

<LessonComplete
    moduleId="rust-middle-module-3"
    lessonId="1-macro-rules"
/>

Agora que uma macro de um argumento funciona, o próximo passo é aceitar listas
de tamanho variável. Próxima aula:
[Repetição e higiene](./2-repeticao-higiene.md).
