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
- criar uma `macro_rules!` do zero, com um ou mais braços;
- escolher o fragmento certo para cada argumento;
- reconhecer uma chamada de macro no código que já escreve.

## O que uma macro faz

Uma função recebe **valores**. Uma macro recebe **código-fonte** e devolve mais
código-fonte. O compilador expande a chamada antes de checar tipos, como se você
tivesse digitado o resultado.

Não é substituição de texto: o compilador casa a **estrutura dos tokens** do
argumento, e a expansão precisa ser Rust válido. Se a macro gerar algo inválido,
o erro aparece na compilação, não em runtime.

:::info[Vindo de C]
Em C, `#define` substitui texto antes do parse. Em Rust, a macro recebe tokens e
a expansão é validada pelo compilador: não há concatenação de strings, e sim
tokens que precisam formar Rust válido.
:::

## Criando a primeira macro

Comece com o menor exemplo possível: uma macro que calcula o quadrado de uma
expressão. A definição tem nome, padrão e expansão; a chamada usa `!` para
deixar claro que é macro, não função.

```rust showLineNumbers
macro_rules! quadrado {
    ($valor:expr) => {
        $valor * $valor
    };
}

fn main() {
    println!("{}", quadrado!(5));     // 25
    println!("{}", quadrado!(1 + 2)); // 9
}
```

Lendo de fora para dentro:

| Parte | O que faz |
| --- | --- |
| `macro_rules! quadrado` | abre a definição e dá o nome da macro |
| `($valor:expr)` | padrão: um argumento chamado `$valor`, capturado como expressão |
| `=>` | separa o padrão da expansão |
| `$valor * $valor` | expansão: o código em que a chamada se transforma |
| `;` | separa esta regra da próxima (o último `;` é opcional) |
| `quadrado!(5)` | chamada: o compilador substitui por `5 * 5` |

Três detalhes importantes:

- `$valor` é uma **metavariável**: ela guarda o fragmento que casou com o padrão
  (uma expressão, neste caso), não o valor calculado.
- `expr` é o **fragmento**: diz que `$valor` aceita uma expressão. Na próxima
  seção você vê os fragmentos mais usados.
- no mesmo escopo textual, a definição precisa vir **antes** da chamada. A aula
  3 mostra como exportar a macro para outros módulos e crates.

O fragmento `expr` captura a expressão inteira como uma unidade. Por isso
`quadrado!(1 + 2)` equivale a `(1 + 2) * (1 + 2)` e imprime `9`: a
multiplicação não “vaza” para os operandos. É diferente de uma substituição cega
de texto.

## Fragmentos mais usados: o que cada `$x:...` aceita

Depois de `expr`, os fragmentos que você mais vai encontrar são:

| Fragmento | Casa com | Exemplo |
| --- | --- | --- |
| `expr` | qualquer expressão | `1 + 2`, `&sku`, `vec![1]` |
| `ident` | identificador | `quantidade`, `sku` |
| `ty` | tipo | `Vec<String>`, `u32` |
| `literal` | literal | `"SKU-001"`, `42`, `true` |
| `path` | caminho | `std::io::Result` |
| `tt` | **um** token ou grupo delimitado | `[1, 2]`, `+`, `nome` |
| `block` | bloco `{ ... }` | `{ let x = 1; x }` |
| `stmt` | statement sem o `;` final | `let x = 1` |
| `item` | item (fn, struct...) | `fn f() {}` |

`tt` é a válvula de escape: quando a gramática do argumento é livre (DSL
própria, como `html!` ou `sql!`), você casa token por token e monta o que
quiser. Para o resto, prefira o fragmento mais específico possível, que dá
mensagens de erro melhores.

## Braços: a macro escolhe pelo formato, não pelo valor

Agora que você sabe o que cada `$x:...` aceita, dá para combinar formatos. Uma
macro pode ter várias regras; o compilador tenta os braços **na ordem** e usa o
primeiro que casa. Por exemplo, um rótulo que aceite um nome, um número ou um par
valor/unidade precisa de três formatos — uma função não daria conta dessa
variedade de sintaxe:

```rust showLineNumbers
macro_rules! rotulo {
    // 1) um identificador vira o próprio nome, como string
    ($nome:ident) => { stringify!($nome).to_string() };
    // 2) uma expressão vira texto pelo Display
    ($nome:expr) => { $nome.to_string() };
    // 3) um par vira "valor unidade"
    ($nome:expr, $unidade:expr) => { format!("{} {}", $nome, $unidade) };
}
```

`stringify!` devolve o nome como `&str`; `.to_string()` alinha o tipo com os
outros braços, que também devolvem `String`.

Quatro detalhes que costumam morder:

1. **ordem importa**: `$nome:ident` antes de `$nome:expr` é proposital. Um
   `ident` também casa como `expr`; invertendo, o primeiro braço nunca seria
   alcançado para nomes.
2. **cada braço é uma lista de tokens**: `=>` separa padrão e expansão, e a
   expansão precisa ser válida na posição da chamada (expressão, statement,
   item, tipo ou padrão). Quando ela tem `let`, escreva `{{ ... }}`: as chaves
   externas delimitam a expansão do braço e as internas formam um bloco Rust
   válido.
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

:::tip[Experimente]
No snippet acima, tente:

- criar um `cubo!` que eleva a expressão ao cubo e chamar `cubo!(1 + 2)`;
- inverter os braços `ident` e `expr` e comparar `rotulo!(quantidade)`;
- chamar `rotulo!(42,)`, ler o erro e ajustar o braço de expressão para
  `($nome:expr $(,)?)`.
:::

:::info[Macros didáticas]
`quadrado!` e `total!` existem só para mostrar a sintaxe. Em código real,
calcular valores é trabalho de função: ela é testável, aparece no autocomplete
e devolve mensagem de erro melhor. A expansão repete os tokens:
`quadrado!(proximo())` chamaria `proximo()` duas vezes — outro motivo para
preferir função. O critério completo está na
[aula 5](./5-ecossistema-quando-nao-usar.md).
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| Braço genérico antes do específico | o específico nunca é alcançado | ordene do mais restrito ao mais amplo |
| Esquecer vírgula no padrão | chamada com vírgula não casa | inclua `,` no padrão ou `$(,)?` |
| Usar `tt` para expressão | você remonta os tokens e a precedência pode mudar | prefira `expr` |
| Expandir o argumento mais de uma vez | efeito colateral duplicado | avalie em uma variável na expansão |
| Esperar que a macro veja tipos | ela só vê sintaxe | deixe o compilador checar após expandir |
| Expansão com `let` sem bloco | erro de expressão no ponto da chamada | use `{{ ... }}` quando precisar de statements |
| Definir depois de usar | erro de macro não encontrada | mova a definição para cima |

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
- Para criar uma: `macro_rules! nome`, um padrão entre parênteses, `=>` e a
  expansão.
- Braços são testados na ordem; o padrão é decidido pelo **formato**, não pelo
  valor.
- Escolha o fragmento mais específico que funcione; `tt` é para sintaxe livre.
- `expr` captura a expressão inteira; a expansão repete tokens, então cuidado
  com efeitos colaterais.

<LessonComplete
    moduleId="rust-middle-module-3"
    lessonId="1-macro-rules"
/>

Agora que uma macro com número fixo de argumentos funciona, o próximo passo é
aceitar listas de tamanho variável. Próxima aula:
[Repetição e higiene](./2-repeticao-higiene.md).
