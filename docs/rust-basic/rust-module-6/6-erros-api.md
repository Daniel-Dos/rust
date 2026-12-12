---
sidebar_position: 6
sidebar_label: Erros em APIs e arquitetura
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';
import ErrorFlowDiagram from '@site/src/components/ErrorFlowDiagram';

# Erros em APIs e arquitetura

Modelar o erro é metade do trabalho. A outra metade é decidir **onde** ele vive e
**o que** o chamador enxerga. Esta aula fecha o módulo com a fronteira entre
domínio, aplicação e borda.

## Objetivo

Ao final desta aula, você será capaz de:

- usar `Box<dyn Error>` em funções de aplicação;
- reconhecer quando um erro opaco é melhor que um enum público;
- separar erro de domínio, erro de aplicação e erro de transporte;
- decidir onde entram `thiserror`, `anyhow` e `IntoResponse`;
- evitar vazar detalhes de infraestrutura na API pública.

## `Box<dyn Error>`

Quando o chamador não precisa distinguir as variantes, `Box<dyn Error>` apaga o
tipo concreto e aceita qualquer erro que implemente `Error`:

<InteractiveCodeSnippet
    src="code/mod6/erro-api.rs"
    allowExecute={true}
    allowEdit={true} />

O `?` converte `ParseIntError` em `Box<dyn Error>` automaticamente, e `into()`
faz o mesmo com a mensagem de texto. O custo é que o chamador perde o tipo e
precisa de `downcast` para recuperar a variante. Use em scripts, `main` e
funções internas onde o objetivo é falhar com uma mensagem, não reagir a cada
caso.

Em bibliotecas, prefira `Result<T, MeuErro>` ou `impl Error`. A assinatura
pública é um contrato: se ela devolve `Box<dyn Error>`, o chamador não sabe o que
pode tratar.

## `impl Error` no retorno

`impl Error` esconde o tipo concreto sem alocar:

```rust showLineNumbers
use std::error::Error;
use std::num::ParseIntError;

fn ler_idade(texto: &str) -> Result<u8, impl Error> {
    let idade: u8 = texto.parse()?;
    // O `impl Error` não fixa o tipo concreto; anote-o para o `?` saber o alvo.
    Ok::<u8, ParseIntError>(idade)
}
```

O chamador sabe que há um erro, mas não pode fazer `match` nas variantes. É útil
para esconder detalhes de implementação, mas não para APIs que precisam de
tratamento específico. Na prática, `thiserror` com um enum público costuma ser
mais útil.

:::info[`impl Trait` no retorno captura lifetimes]
Na edition 2024, o `impl Error` de retorno captura todos os lifetimes em escopo.
Se o erro não tiver referências, isso não muda nada; se tiver, o compilador pode
exigir uma anotação. O `use<>` da aula 3 do Módulo 05 existe para optar por não
capturar.
:::

## Três camadas, três erros

<ErrorFlowDiagram
    variant="layers"
    caption="O erro nasce tipado no domínio, ganha contexto na aplicação e vira resposta HTTP na borda."
/>

| Camada | Responsabilidade | Tipo |
| --- | --- | --- |
| Domínio | regras de negócio | enum com `thiserror` |
| Aplicação | orquestração e contexto | `anyhow::Error` ou enum de aplicação |
| Borda | tradução para o cliente | `IntoResponse`, status e JSON |

Um erro de banco não deve aparecer no domínio. A camada de infraestrutura
converte `sqlx::Error` em `ErroRepositorio`; a aplicação decide se aquilo é
`ErroProduto::Indisponivel` ou um erro interno; a borda escolhe entre 500 e 503.

## O que a API pública deve revelar?

Uma biblioteca deve documentar as variantes que o chamador pode tratar. Se o
erro for opaco, o chamador só pode logar e desistir. Pergunte:

- o chamador precisa distinguir "não encontrado" de "permissão negada"? Então
  use um enum.
- o chamador só precisa saber que falhou? Então `Box<dyn Error>` ou `anyhow` na
  borda resolve.
- o erro carrega dados sensíveis? Então não exponha o detalhe; mapeie para uma
  mensagem segura.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

A fronteira de erro é também uma fronteira de segurança. Mensagens de banco
podem vazar nomes de tabelas; erros de validação podem revelar regras internas.
A borda deve traduzir o erro para algo útil ao cliente, sem entregar o mapa do
sistema.

Em aplicações pequenas, a separação pode parecer exagerada. Ela compensa quando
o projeto cresce e os erros passam a atravessar HTTP, banco e filas.

</div>
<div className="col col--5">

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um quadro com camadas desenhadas, representando a separação entre domínio, aplicação e borda."
    caption="Cada camada traduz o erro para a próxima."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Expor `sqlx::Error` na API pública | nenhum erro de compilação, acoplamento | converta para erro de domínio |
| Usar `Box<dyn Error>` e tentar `match` | `E0308`/`downcast` | use enum tipado |
| `?` sem `From` para `Box<dyn Error>` | `E0277` | o erro precisa implementar `Error + 'static` |
| Mapear todo erro para 500 | nenhum erro, cliente mal informado | diferencie 4xx de 5xx |
| Retornar mensagem interna ao cliente | nenhum erro, vazamento | mensagem segura + log interno |

## Resumo

- `Box<dyn Error>` serve para aplicação e scripts, não para API pública rica.
- `impl Error` esconde o tipo sem alocar, mas impede `match`.
- Domínio, aplicação e borda têm tipos e responsabilidades diferentes.
- A borda traduz erro para status e JSON sem vazar detalhes internos.
- `thiserror` no núcleo, `anyhow` na aplicação, `IntoResponse` na borda.

<LessonComplete
    moduleId="rust-basic-module-6"
    lessonId="6-erros-api"
/>

Hora de juntar tudo no [laboratório](./7-laboratorio.md): um CRUD falível com
erros tipados, contexto e logging.
