---
sidebar_position: 0
sidebar_label: Tratamento de erros
---

<div className="row">
<div className="col">

# Tratamento de erros

Rust não tem exceções. Uma operação que pode falhar devolve `Result<T, E>`, e a
ausência de um valor é representada por `Option<T>`. O compilador obriga você a
tratar os dois casos antes de seguir.

Neste módulo você aprende a escolher entre abortar com `panic!` e retornar um
erro, a propagar falhas com `?`, a modelar erros de domínio e a usar `thiserror`,
`anyhow` e `tracing` no lugar certo. O objetivo não é decorar macros: é desenhar
fronteiras de erro que o chamador consegue entender e tratar.

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/basico/mod06`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/basico/mod06)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- diferenciar falha recuperável (`Result`) de ausência (`Option`) e de bug
  (`panic!`);
- propagar erros com `?` e entender a conversão automática via `From`;
- criar enums de erro com `Display`, `Error` e `source`;
- escolher entre `thiserror` e `anyhow` conforme a camada;
- registrar logs estruturados com `tracing`;
- definir fronteiras entre erro de domínio, erro de aplicação e resposta HTTP.

## Aulas

1. [`panic!`, `Result` e `Option`](./1-panic-result-option.md): quando abortar,
   quando retornar e como representar ausência.
2. [O operador `?`](./2-operador-interrogacao.md): propagação, `From` e `?` em
   `Option`.
3. [Erros customizados](./3-erros-customizados.md): enum de erro, `Display`,
   `Error` e `source`.
4. [`thiserror` e `anyhow`](./4-thiserror-anyhow.md): erros tipados na biblioteca
   e contexto na aplicação.
5. [Logging com `log` e `tracing`](./5-logging.md): eventos, spans e campos
   estruturados.
6. [Erros em APIs e arquitetura](./6-erros-api.md): `Box<dyn Error>`, erro
   opaco e fronteiras de camada.
7. [Laboratório](./7-laboratorio.md) (opcional): CRUD falível com `Result`,
   `thiserror` e `tracing`.
8. [Conclusão](./8-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você transforma o CRUD em uma API falível: funções retornam `Result`, o erro do
domínio vira um enum com `thiserror`, o `main` adiciona contexto com `anyhow` e
o fluxo registra eventos com `tracing`. Todos os passos rodam no Playground,
que já inclui `thiserror`, `anyhow` e `tracing`.

## Pré-requisitos

Este módulo assume os
[Módulos 02](../rust-module-2/index.md),
[04](../rust-module-4/index.md) e
[05](../rust-module-5/index.md):

- enums, `Option`, `match` e `if let`;
- ownership, empréstimos e lifetimes;
- traits, `Display`, `Debug` e `From`/`Into`.

Você **não** precisa de iteradores nem closures: eles ficam para o Módulo 07.
Quando o laboratório precisar percorrer uma coleção, usaremos `for`.

## O que vem depois

No [Módulo 07](../rust-module-7/index.md) o foco passa para **coleções e
iteradores**: processar dados com closures, adaptadores e `collect`, sem
alocar à toa. O `Result` que você aprende aqui aparece de novo no
`collect::<Result<Vec<_>, _>>()`.

</div>
<div className="col col--3 text--left">
<img
    src={require('@site/static/img/rustacean-flat-happy.png').default}
    style={{marginTop: '80px'}}
    alt="Ferris, o mascote do Rust" />
</div>
</div>
