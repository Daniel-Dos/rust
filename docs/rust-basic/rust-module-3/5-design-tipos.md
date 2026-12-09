---
sidebar_position: 5
sidebar_label: Design idiomático com tipos
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Design idiomático com tipos

Até agora o foco foi sintaxe. Esta aula é sobre **decisão de projeto**: usar o
sistema de tipos para impedir que dados inválidos existam. Rust ajuda nisso de
um jeito que linguagens com tipos mais frouxos não conseguem: se um estado não
deve ser possível, ele não precisa ser construível.

## Objetivo

Ao final desta aula, você será capaz de:

- trocar `bool` e `String` soltos por enums com significado;
- criar newtypes para dar identidade a tipos primitivos;
- escrever construtores que validam e devolvem `Option`;
- usar `match` exaustivo como contrato do domínio;
- aplicar `#[derive(Debug, Clone, PartialEq)]` com propósito;
- explicar a regra "estado impossível não deve ser construível".

## Troque `bool` e `String` soltos por enums

Considere um produto com `ativo: bool`. O código compila, mas `bool` só carrega
dois valores sem nome. Quem lê `produto.ativo = false` precisa adivinhar se isso
significa "inativo", "esgotado", "suspenso" ou "em análise". E nada impede que
um terceiro estado apareça no futuro.

O mesmo vale para `categoria: String`. Qualquer texto é aceito, inclusive
`"Eletronicos"`, `"eletrônico"` e `"ELETRONICO"`, e o `match` não consegue ser
exaustivo sobre um conjunto aberto de strings.

Enums resolvem os dois problemas:

<InteractiveCodeSnippet
    src="code/mod3/design-estados.rs"
    allowExecute={true}
    allowEdit={true} />

Repare em como o `match` em `descricao` funciona como **contrato**: se amanhã
`Status` ganhar a variante `Suspenso`, o método deixa de compilar até você
decidir o texto dela. Com `bool`, a nova possibilidade passaria batido.

:::tip[Quando `bool` ainda é aceitável]
`bool` é ótimo para uma pergunta binária de verdade, como `esta_vazio()` ou
`foi_encontrado()`. O problema é usar `bool` como abreviação de um estado de
domínio que tem nome e pode crescer.
:::

## Newtype: dê identidade ao tipo primitivo

Um id de produto é um `u32`, mas nem todo `u32` é um id de produto. Se uma
função recebe `(u32, u32)`, é fácil trocar a ordem dos argumentos e passar o
preço no lugar do id. O compilador não percebe, porque os dois são `u32`.

Um **newtype** cria um tipo novo em volta de um valor:

<InteractiveCodeSnippet
    src="code/mod3/design-newtype.rs"
    allowExecute={true}
    allowEdit={true} />

`struct ProdutoId(u32)` é uma tuple struct com um campo. Ela não é um `u32`
qualquer: funções que pedem `ProdutoId` recusam um `u32` solto. Isso pega
trocas de argumento em tempo de compilação, com custo zero em tempo de execução.

O mesmo padrão serve para e-mail (`struct Email(String)`), CPF, telefone, cor em
hexadecimal: qualquer valor em que "ser do tipo certo" já significa "ter passado
por uma validação".

## Construtor que valida

Se o tipo representa algo válido, a validação deve acontecer na criação. O
construtor devolve `Option<Self>`: `Some` quando os dados passam, `None` quando
não passam.

No exemplo, `Produto::new` recusa nome vazio e preço negativo. Quem chama recebe
um `Option` e precisa decidir o que fazer com o `None`; um `Produto` com preço
negativo não chega a ser construído.

:::info[Por que `Option` e não `Result`?]
`Result` carrega o motivo do erro e será o tema do Módulo 06 (Tratamento de
erros). Por enquanto, `Option` basta para "válido ou inválido". Quando você
precisar dizer **por que** falhou, aí sim vale trocar por `Result`.
:::

### A regra do estado impossível

O princípio é: **torne estados inválidos impossíveis de construir**, em vez de
checá-los depois. Isso vale para:

- um `Produto` sem nome (validação no construtor);
- um id que veio de outro tipo (newtype);
- um pedido que é "pago" e "cancelado" ao mesmo tempo (enum com uma variante por
  estado, não dois booleanos).

Cada vez que você substitui uma checagem em tempo de execução por uma garantia
em tempo de compilação, o programa fica menor e mais seguro.

## `match` exaustivo como contrato

Quando você usa `match` sobre um enum de domínio, está declarando: "eu conheço
todos os estados possíveis e tratei cada um". Adicionar um estado novo vira um
erro de compilação em **todos** os lugares que precisam de decisão. Isso é
documentação executável.

O oposto é o `_ =>` preguiçoso. Ele é útil para "o resto", mas em um enum de
domínio ele esconde a chegada de uma variante nova. Prefira listar as variantes
e deixar `_` só quando o "resto" for realmente genérico.

## `derive` com propósito

`#[derive(Debug, Clone, PartialEq)]` gera implementações automaticamente:

- **`Debug`** permite `{:?}`, essencial para depuração e mensagens.
- **`Clone`** permite `.clone()`, quando você precisa de uma cópia explícita.
- **`PartialEq`** permite `==` e `!=`, usado no exemplo para comparar status.
- **`Eq`** acompanha `PartialEq` em tipos sem ponto flutuante.

Use só o que precisa. `Clone` em um tipo grande pode esconder cópias caras; o
Módulo 04 vai mostrar por que clonar não é a primeira resposta.

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| `bool` para estado de domínio | nenhum erro, mas o código mente | trocar por enum |
| `String` para categoria | `match` nunca é exaustivo | usar enum |
| Passar `u32` onde se espera `ProdutoId` | `expected ProdutoId, found u32` | construir `ProdutoId(x)` |
| Esquecer de tratar `None` do construtor | `expected Produto, found Option<Produto>` | usar `match` ou `if let` |
| Derivar `Eq` em tipo com `f64` | `the trait bound f64: Eq is not satisfied` | manter só `PartialEq` |
| `_ =>` em enum de domínio | nenhum aviso, mas esconde variantes | listar as variantes |

## Resumo

- `bool` e `String` soltos não expressam o domínio; enums sim.
- Newtype dá identidade a um primitivo e impede troca de argumentos.
- O construtor valida e devolve `Option<Self>`.
- `match` exaustivo é o contrato de que todos os estados foram tratados.
- `derive` gera `Debug`, `Clone`, `PartialEq` e `Eq` quando faz sentido.
- Estado impossível não deve ser construível.

<LessonComplete
    moduleId="rust-basic-module-3"
    lessonId="5-design-tipos"
/>

Hora de juntar tudo no [laboratório](./6-laboratorio.md): refatorar o CRUD com
funções, métodos, `match`, `if let`, `let else` e tipos bem projetados.
