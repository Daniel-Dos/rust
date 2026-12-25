---
sidebar_position: 0
sidebar_label: Macros
pagination_label: 'Trilha intermediária: Módulo 03'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Macros

Até aqui você **usou** macros em quase toda linha: `println!`, `vec!`,
`format!`, `assert_eq!` e `#[derive(Debug)]`. Este módulo vira a chave: como
escrever as suas, quando elas resolvem o problema e quando uma função genérica
ou uma trait é a resposta certa.

O fio condutor é o `catalogo-core`: regras de validação de produto que hoje se
repetem nos handlers e nas rotinas de importação. A meta não é esconder regra
de negócio dentro de macro, mas eliminar repetição mecânica sem perder
mensagem de erro, teste nem legibilidade.

Macro em Rust não é substituição de texto como no C: o compilador casa
**padrões de sintaxe** e gera código já validado. Isso muda o que dá para
fazer e, principalmente, o que aparece quando você erra.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="rapido"
    alt="Ferris correndo em alta velocidade, representando código gerado em tempo de compilação por macros."
    caption="Macro é código que escreve código; o compilador confere o resultado."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/intermediario/mod13`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/mod13)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- escrever `macro_rules!` com múltiplos braços e escolher o fragmento certo
  (`expr`, `ident`, `ty`, `literal`, `tt`);
- usar repetição `$( ... ),*` para aceitar quantidade variável de argumentos;
- explicar higiene e usar `$crate` para que uma macro funcione de qualquer
  módulo ou crate;
- exportar macros com `#[macro_export]` e depurar a expansão com `cargo expand`;
- reconhecer os três tipos de proc-macro e ler um `derive` com `syn` e `quote`;
- decidir entre macro, função genérica e trait sem transformar o código em
  sopa de símbolos.

## Aulas

1. [Fundamentos de macro_rules!](./1-macro-rules.md): expansão, braços e
   fragmentos.
2. [Repetição e higiene](./2-repeticao-higiene.md): `$( ... ),*`, separadores
   e por que variáveis da macro não colidem com as suas.
3. [Exportação e manutenção](./3-exportacao-manutencao.md): `#[macro_export]`,
   `$crate`, `cargo expand` e os limites da macro declarativa.
4. [Proc-macros](./4-proc-macros.md): derives, atributos, function-like,
   `TokenStream`, `syn` e `quote`.
5. [Ecossistema e quando não usar](./5-ecossistema-quando-nao-usar.md): macros
   que você já usa e o critério para escrever (ou não) uma.
6. [Laboratório](./6-laboratorio.md) (opcional): validação no `catalogo-core`.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você cria `validar_campos!` e `validar_ou_erro!` no `catalogo-core`, acumula
todas as violações de um cadastro e devolve uma mensagem única para a borda
HTTP. Quatro abas executáveis no Playground, cada uma com solução de
referência; no fim, a ligação com o handler do `axum`.

## Pré-requisitos

Os módulos anteriores desta trilha
([01](../rust-module-1/index.md) e [02](../rust-module-2/index.md)) e o
[Módulo 06 do básico](../../rust-basic/rust-module-6/index.md), onde `Cargo`,
módulos e testes apareceram pela primeira vez. Nenhuma aula depende de
`async`: macros são ortogonais ao modelo de concorrência.

## O que vem depois

O [Módulo 04: Persistência avançada com Postgres e sqlx](../rust-module-4/index.md)
troca o SQLite pelo Postgres e leva o `catalogo-api` para queries verificadas
em tempo de compilação, transações e mapeamento de erros do banco. Enquanto
isso, revise a [ementa](../conteudo.md) e o
[certificado do curso](../certificado.md).
