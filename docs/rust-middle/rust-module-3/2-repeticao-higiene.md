---
sidebar_position: 2
sidebar_label: Repetição e higiene
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Repetição e higiene

## Objetivo

Ao final desta aula, você será capaz de:

- repetir um trecho para cada argumento com `$( ... ),*`;
- aceitar vírgula final com `$(,)?` e escolher separadores;
- usar repetição aninhada quando cada argumento também é uma lista;
- explicar higiene e por que variáveis criadas pela macro não colidem com as
  suas;
- usar `$crate` para que a macro ache os itens do crate que a definiu.

## `$( ... ),*`: o `for` da macro

Funções variádicas não existem em Rust. Uma macro resolve isso repetindo um
trecho de código para cada argumento casado:

```rust showLineNumbers
macro_rules! soma {
    ($( $valor:expr ),* $(,)?) => {{
        let mut total = 0;
        $( total += $valor; )*
        total
    }};
}
```

Três partes para ler:

- `$( ... )*` significa “zero ou mais” ocorrências do padrão interno;
- `,` depois do fechamento é o **separador**: os argumentos precisam ser
  separados por vírgula;
- `$(,)?` é um grupo opcional que aceita **uma** vírgula no fim. Sem ele,
  `soma!(1, 2, 3,)` não compila.

`*` aceita zero ocorrências; `+` exige pelo menos uma. Escolha pelo que a
operação faz sentido: lista vazia é válida para `soma!`, não para “validar
campos”.

As chaves duplas em `=> {{ ... }}` têm dois papéis: a de fora delimita a
expansão do braço; a de dentro cria um bloco Rust, necessário para abrigar
`let` e a expressão final.

Na expansão, você repete **só** o trecho que precisa do argumento. Se você
repetir o inicializador `let mut total = 0;`, a macro gera um `let` por item e
o resultado nunca acumula. A regra é: o que é código comum fica fora do
`$( ... )`; o que depende do argumento fica dentro.

## Repetição aninhada

Quando cada argumento é, ele mesmo, uma lista, você aninha:

```rust showLineNumbers
macro_rules! tabela {
    ($( $chave:literal => [ $($valor:expr),* ] ),* $(,)?) => {
        vec![
            $( ( $chave, vec![ $($valor),* ] ) ),*
        ]
    };
}
```

O compilador exige que o **mesmo conjunto** de variáveis apareça dentro de cada
nível de repetição. Na prática: para cada `$chave`, repita `$valor`. Se você
colocar `$chave` dentro do `$( ... )` interno, o código não compila.

## Higiene: dois `valor` diferentes

Macros em Rust são **higiênicas** para variáveis locais: um identificador
criado dentro da expansão não se mistura com um identificador de mesmo nome no
código que chamou a macro. É como se a macro tivesse o próprio escopo:

```rust showLineNumbers
macro_rules! dobro {
    ($valor:expr) => {{
        let valor = $valor; // este `valor` é da macro
        valor * 2
    }};
}

fn main() {
    let valor = 7;
    println!("{}", dobro!(5));   // 10
    println!("{valor}");         // 7, intacto
}
```

Sem higiene, o `let valor` da macro sobrescreveria o seu: o tipo de bug que
aparece só em produção e some no debug. Vale saber o que **não** é higiênico:
itens (funções, structs, `use`) e nomes de campo seguem a regra normal, então
duas macros que criam `fn helper` no mesmo módulo colidem.

## `$crate`: o caminho que sobrevive à mudança

Se a macro usa um item do crate onde foi definida, não escreva `crate::item`
nem `self::item`; escreva `$crate::item`. `$crate` resolve sempre para o crate
**de origem da macro**, mesmo quando ela é chamada de outro crate:

```rust showLineNumbers
macro_rules! preco_formatado {
    ($reais:expr) => {
        format!(
            "R$ {},{:02}",
            $crate::centavos!($reais) / 100,
            $crate::centavos!($reais) % 100
        )
    };
}
```

Sem `$crate`, o código funcionaria no seu crate e quebraria para quem
importasse a macro. Esse é um dos motivos pelos quais a próxima aula trata
exportação junto com manutenção.

## Exemplo: repetição e higiene no mesmo programa

<InteractiveCodeSnippet
    src="code/mod13/repeticao-higiene.rs"
    allowExecute={true}
    allowEdit={true} />

```text
catalogo: [("SKU-001", 2), ("SKU-002", 1)]
soma: 6
dobro: 10
valor do chamador: 7
```

O que observar:

- `catalogo!` repete o par `(sku, quantidade)` e aceita vírgula final por causa
  do `$(,)?`;
- `soma!` inicializa o acumulador **fora** da repetição; se você mover o `let`
  para dentro, o total vira o último valor;
- `dobro!(5)` imprime 10 e o `valor` do `main` continua 7: higiene em ação;
- troque `soma!(1, 2, 3)` por `soma!()`: com `*`, compila e imprime 0. Se
  quisesse proibir a lista vazia, usaria `+`.

:::info[Higiene não é mágica]
A higiene evita colisão de **variáveis locais**, mas não impede que dois
`println!` no mesmo escopo declarem o mesmo item. Também não substitui `use`:
nomes de tipos e funções que a macro referencia continuam resolvidos no local
da expansão, a menos que você use `$crate`.
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| `let` dentro da repetição | acumulador reiniciado por item | inicialize fora do `$( ... )` |
| Esquecer `$(,)?` | chamada com vírgula final não compila | adicione o grupo opcional |
| Variável fora do nível certo | erro de repetição inconsistente | alinhe as variáveis de cada nível |
| `crate::` em macro exportável | quebra em outros crates | use `$crate::` |
| `$(` sem separador em lista de itens | parse ambíguo | declare `,` ou `;` como separador |
| Esperar higiene para itens | colisão de `fn`/`struct` | renomeie ou encapsule em módulo |

</div>
<div className="col col--5">

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro-negro com padrões e setas repetidas, representando a repetição de trechos de código pela macro."
    caption="O padrão se repete; o inicializador fica fora do laço."
    size="medium"
/>

</div>
</div>

## Resumo

- `$( ... ),*` repete por argumento; `*` aceita zero, `+` exige um.
- `$(,)?` aceita a vírgula final; o separador faz parte do padrão.
- Código comum fora da repetição, código dependente do argumento dentro.
- Higiene protege variáveis locais; `$crate` protege caminhos em macros
  exportadas.

<LessonComplete
    moduleId="rust-middle-module-3"
    lessonId="2-repeticao-higiene"
/>

Com repetição e higiene resolvidas, falta distribuir a macro para outros
módulos e crates. Próxima aula:
[Exportação e manutenção](./3-exportacao-manutencao.md).
