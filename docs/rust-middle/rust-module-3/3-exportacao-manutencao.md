---
sidebar_position: 3
sidebar_label: Exportação e manutenção
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Exportação e manutenção

## Objetivo

Ao final desta aula, você será capaz de:

- publicar uma macro com `#[macro_export]` e chamá-la de qualquer módulo;
- usar `$crate` para que a macro funcione fora do crate de origem;
- ver o código gerado com `cargo expand`;
- reconhecer os limites da macro declarativa e quando ela deixa de valer a
  pena.

## `#[macro_export]` coloca a macro na raiz

Sem atributo, uma `macro_rules!` só existe **depois** da definição e no mesmo
módulo (o famoso escopo textual). Com `#[macro_export]`, ela passa a existir na
raiz do crate e pode ser chamada de qualquer lugar:

```rust showLineNumbers
mod dominio {
    #[macro_export]
    macro_rules! centavos {
        ($reais:expr) => { $reais * 100 };
    }
}

mod api {
    pub fn total(quantidade: i64) -> i64 {
        crate::centavos!(quantidade) + 50
    }
}
```

Três consequências:

1. a macro **não** fica em `dominio::centavos!`, e sim em `crate::centavos!`,
   porque `#[macro_export]` ignora o módulo onde ela foi escrita;
2. em outro crate, a chamada é `meu_crate::centavos!(...)`, com caminho
   qualificado. `#[macro_use]` (no topo do módulo) ainda funciona, mas é
   legado; prefira caminho;
3. `macro_rules!` não aparece na documentação como função: quem consome precisa
   saber que ela existe. Invista em doc comment na macro.

## `$crate` e o teste que revela o problema

O teste mental é simples: **“esta macro compila se eu copiar a chamada para
outro crate?”** Se ela usa `crate::` ou `self::`, não. `$crate` resolve para o
crate **que definiu** a macro:

```rust showLineNumbers
#[macro_export]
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

Também vale para tipos e funções: `$crate::dominio::Produto` continua achando o
`Produto` do crate de origem, mesmo que o chamador tenha um `Produto` diferente.

## `cargo expand`: ver o que a macro virou

Macro é código que você não vê. Para depurar, expanda:

```bash showLineNumbers
cargo expand                    # o crate inteiro
cargo expand --lib modulo::x    # um item
cargo expand --bin importador   # um binário
```

`cargo expand` é uma ferramenta externa (`cargo install cargo-expand`). A saída
é o código que o compilador realmente viu: útil para descobrir por que a
expansão não compila, por que uma variável aparece duas vezes ou quanto código
uma macro está gerando.

Se você não puder instalar nada, `cargo rustc -- -Zunpretty=expanded` faz algo
parecido no nightly. `rustc --explain` não ajuda aqui: o problema costuma estar
na expansão, não no erro original.

## Os limites da macro declarativa

`macro_rules!` é poderosa, mas cega:

| Limite | Consequência |
| --- | --- |
| Não vê tipos | não dá para gerar código diferente para `i32` e `String` |
| Não tem estado | não acumula informação entre expansões |
| Erros apontam a expansão | a mensagem cita o código gerado, não o seu |
| Sem autocomplete | a IDE não sabe o que a macro produz |
| Hygiene parcial | itens e campos colidem normalmente |

Quando precisar **inspecionar tipos ou nomes de campos**, a resposta é
proc-macro (próxima aula). Quando precisar de comportamento diferente por tipo,
a resposta quase sempre é trait, não macro.

## Exemplo: macro no módulo, chamada na raiz e em outro módulo

<InteractiveCodeSnippet
    src="code/mod13/exportacao.rs"
    allowExecute={true}
    allowEdit={true} />

```text
raiz: 300
api: 250
formatado: R$ 3,00
```

O que observar:

- `centavos!` foi definida dentro de `mod dominio`, mas é chamada como
  `centavos!` na raiz e como `crate::centavos!` em `api`;
- `preco_formatado!` usa `$crate::centavos!`; se trocar por `crate::centavos!`,
  continua funcionando **neste** crate e quebraria em outro;
- `api::total(2)` é `2 * 100 + 50`, mostrando que a expansão acontece antes da
  soma normal.

:::warning[Macro exportada é API pública]
Depois de `#[macro_export]` e um release, o padrão de tokens da macro vira
contrato. Renomear um braço ou mudar um separador quebra consumidores. Trate
macro exportada com o mesmo cuidado de uma função pública: documente exemplos e
prefira padrões estáveis.
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| Chamar `dominio::centavos!` | macro exportada está na raiz | use `crate::centavos!` |
| `crate::` dentro da macro | quebra para outros crates | `$crate::` |
| Definir depois de usar no mesmo módulo | erro de macro não encontrada | mova a definição para cima |
| Debugar sem expandir | erro confuso na linha errada | `cargo expand` |
| Exportar macro com item privado | erro de visibilidade no consumidor | torne o item `pub` |
| Mudar tokens em release | consumidores quebram | versione e documente |

</div>
<div className="col col--5">

<LessonFigure
    name="owner"
    alt="Ferris segurando uma chave ao lado de uma caixa etiquetada, representando a macro que carrega o caminho do crate de origem com $crate."
    caption="`$crate` mantém o caminho apontando para quem definiu a macro."
    size="medium"
/>

</div>
</div>

## Resumo

- `#[macro_export]` publica a macro na raiz do crate; o caminho é qualificado.
- `$crate` fixa o caminho no crate de origem e é obrigatório em macro
  exportada.
- `cargo expand` é o depurador de macro: mostra o código real.
- Macro declarativa não vê tipos nem estado; para isso, proc-macro ou trait.

<LessonComplete
    moduleId="rust-middle-module-3"
    lessonId="3-exportacao-manutencao"
/>

Falta o outro tipo de macro: a que roda como programa do compilador. Próxima
aula: [Proc-macros](./4-proc-macros.md).
