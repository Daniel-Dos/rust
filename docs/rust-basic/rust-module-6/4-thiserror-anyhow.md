---
sidebar_position: 4
sidebar_label: thiserror e anyhow
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# `thiserror` e `anyhow`

Implementar `Display`, `Error`, `source` e `From` à mão funciona, mas é código
repetitivo. O ecossistema consolidou duas crates com papéis complementares:
`thiserror` para bibliotecas e `anyhow` para aplicações.

## Objetivo

Ao final desta aula, você será capaz de:

- gerar `Display`, `Error` e `From` com `thiserror`;
- adicionar contexto com `anyhow::Context`;
- escolher `thiserror` ou `anyhow` conforme a camada;
- evitar `anyhow` na API pública de uma biblioteca;
- entender o custo de apagar o tipo do erro.

## Adicionando as crates

```toml showLineNumbers
[dependencies]
thiserror = "2"
anyhow = "1"
```

As versões exatas devem ser conferidas no docs.rs no momento da implementação.
Este curso usa as versões estáveis compatíveis com Rust 1.100.

## `thiserror` para bibliotecas

`thiserror` gera as implementações a partir de atributos no enum. O tipo do erro
continua explícito, então o chamador pode usar `match`:

<InteractiveCodeSnippet
    src="code/mod6/thiserror-exemplo.rs"
    allowExecute={true}
    allowEdit={true} />

Os atributos principais:

| Atributo | Efeito |
| --- | --- |
| `#[error("mensagem")]` | gera `Display` |
| `#[from]` | gera `From` e marca a causa |
| `#[source]` | marca a causa sem gerar `From` |
| `#[error(transparent)]` | delega `Display` e `source` ao erro interno |
| `#[backtrace]` | captura backtrace quando disponível |

`#[from]` já implica `source`, então não é preciso declarar os dois. Use
`#[source]` quando a conversão automática não fizer sentido.

:::info[Playground]
O ambiente do curso já inclui `thiserror`, `anyhow`, `tracing` e
`tracing-subscriber`, então os exemplos deste módulo executam direto no editor.
:::

## `anyhow` para aplicações

`anyhow` define um erro genérico que carrega contexto e a cadeia de causas. Ele
é ideal para o `main`, um CLI ou um handler HTTP, onde o objetivo é registrar e
reportar a falha, não distingui-la por variante:

<InteractiveCodeSnippet
    src="code/mod6/anyhow-exemplo.rs"
    allowExecute={true}
    allowEdit={true} />

`Context` adiciona uma mensagem ao erro sem perder a causa. `bail!` retorna cedo
com uma mensagem. `anyhow::Result<T>` é um atalho para
`Result<T, anyhow::Error>`.

## Qual usar?

| Situação | Ferramenta |
| --- | --- |
| Biblioteca pública | `thiserror` ou erro manual tipado |
| Aplicação, CLI, `main` | `anyhow` |
| Precisa distinguir variantes | `thiserror` |
| Precisa só de contexto e log | `anyhow` |
| API HTTP | erro tipado + `IntoResponse` |
| Protótipo rápido | `anyhow` |

A regra de bolso: **`thiserror` no núcleo, `anyhow` na borda**. Uma biblioteca
que devolve `anyhow::Error` esconde do chamador quais falhas ele pode tratar. Um
binário que devolve um enum gigante só para imprimir mensagem carrega peso sem
necessidade.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

As duas crates não competem: elas se complementam. O núcleo tipado permite que
testes e chamadores reajam a cada variante; a borda com `anyhow` permite
adicionar contexto humano sem criar dezenas de variantes.

Você pode converter um erro tipado em `anyhow::Error` com `?` ou `into()`, mas
não consegue recuperar o tipo original sem `downcast`. Por isso, decida a
fronteira com cuidado.

</div>
<div className="col col--5">

<LessonFigure
    name="cargo"
    alt="Ferris ao lado de caixas de ferramentas organizadas, representando thiserror e anyhow como ferramentas complementares."
    caption="Tipado no núcleo, contextual na borda."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Usar `#[from]` em dois campos do mesmo tipo | `E0119`/erro do derive | use `#[source]` em um deles |
| Esquecer `#[error(...)]` | `E0277: ... doesn't implement Display` | adicione a mensagem |
| Expor `anyhow` em lib pública | nenhum erro, mas API pobre | retorne erro tipado |
| Perder o tipo ao usar `anyhow` | nenhum erro, mas `downcast` necessário | mantenha o núcleo tipado |
| Logar e retornar o mesmo erro | log duplicado | logue na borda, propague no meio |

## Resumo

- `thiserror` gera `Display`, `Error`, `source` e `From` para enums tipados.
- `anyhow` adiciona contexto e apaga o tipo na aplicação.
- Use `thiserror` em bibliotecas e `anyhow` em binários e handlers.
- `#[from]` implica `source`; `#[source]` serve quando não há conversão.
- A fronteira entre os dois é uma decisão de arquitetura, não de gosto.

<LessonComplete
    moduleId="rust-basic-module-6"
    lessonId="4-thiserror-anyhow"
/>

Com o erro bem modelado, falta registrar o que aconteceu. Veja
[logging com `log` e `tracing`](./5-logging.md).
