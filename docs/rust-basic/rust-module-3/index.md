---
sidebar_position: 0
sidebar_label: Funções, métodos e pattern matching
---

<div className="row">
<div className="col">

# Funções, métodos e pattern matching

No Módulo 02 você modelou dados com structs e enums. Agora o foco muda para o
**comportamento**: como dividir o programa em funções claras, como dar métodos
aos seus tipos e como extrair informação de estruturas com padrões.

Este é o módulo em que o código começa a parecer um projeto de verdade: cada
peça com uma responsabilidade, cada estado representado por um tipo, cada
variação tratada de forma explícita.

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/basico/mod03`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/basico/mod03)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- escrever funções com parâmetros tipados, retorno explícito e retorno
  antecipado;
- distinguir statements de expressões e usar o valor de um bloco;
- criar métodos com `&self`, `&mut self` e `self`, além de funções associadas;
- encadear métodos e reconhecer o funcionamento do autoref;
- usar pattern matching em `let`, em parâmetros, em `for` e em `match`;
- aplicar guards, `|`, faixas, `@` e padrões aninhados;
- usar `if let`, `while let` e `let ... else` com critério;
- projetar tipos que impedem estados inválidos.

## Aulas

1. [Funções](./1-funcoes.md): assinatura, parâmetros, retorno, tuplas e a
   diferença entre statements e expressões.
2. [Métodos e funções associadas](./2-metodos.md): `impl`, `Self`, os três
   receptores, encadeamento e autoref.
3. [Pattern matching](./3-pattern-matching.md): destructuring, guards, `|`,
   faixas, `@` e exaustividade.
4. [`if let`, `while let` e `let else`](./4-if-let-while-let.md): quando um
   `match` completo é exagero e quando ele é obrigatório.
5. [Design idiomático com tipos](./5-design-tipos.md): enums no lugar de
   `bool`, newtypes para ids e construtores que validam.
6. [Laboratório](./6-laboratorio.md) (opcional): refatorar o CRUD em funções e
   métodos, com validação no construtor.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## Laboratório

Você vai pegar o **CRUD de produtos** do Módulo 02 e reorganizá-lo: extrair
funções de listagem e busca, transformar operações em métodos, classificar
preços com guards e validar dados no construtor. No desafio final, entram um
newtype para o id e um enum de categoria.

## Pré-requisitos

Este módulo assume o
[Módulo 02: Controle de fluxo, coleções e modelagem de dados](../rust-module-2/index.md):

- `if`, laços e `match` básico;
- `Vec<T>` e `HashMap`;
- structs, `impl`, métodos com `&self` e `&mut self`;
- enums, `Option<T>` e `if let`.

Você não precisa dominar ownership ainda. Os exemplos usam referências apenas
o suficiente para métodos e coleções; o modelo completo vem no Módulo 04.

## O que vem depois

No [Módulo 04](../rust-module-4/index.md) você estuda **ownership, borrowing e
lifetimes**, o coração da segurança de memória do Rust. As referências que aqui
aparecem como atalho passam a ter regras explícitas.

</div>
<div className="col col--3 text--left">
<img
    src={require('@site/static/img/rustacean-flat-happy.png').default}
    style={{marginTop: '80px'}}
    alt="Ferris, o mascote do Rust" />
</div>
</div>
