---
sidebar_position: 8
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 07

Parabéns! Você concluiu o módulo que muda a forma de escrever laços em Rust.
`Vec` e `HashMap` deixaram de ser só recipientes e passaram a fazer parte de um
pipeline declarativo, lazy e sem alocações intermediárias.

## O que você aprendeu

- Diferenciar `len` de `capacity` e reservar espaço com `reserve`.
- Fatiar vetores com `split_at`, `chunks` e `windows`.
- Ordenar, remover duplicatas e buscar com `binary_search`.
- Usar `HashSet`, `BTreeMap` e `BTreeSet` e escolher a coleção certa.
- Escrever closures com `Fn`, `FnMut` e `FnOnce`.
- Usar `move` e devolver closures com `impl Fn`.
- Explicar laziness e compor adaptadores de `Iterator`.
- Consumir pipelines com `collect`, `fold`, `sum`, `any` e `partition`.
- Coletar em `Result` e parar no primeiro erro.
- Implementar `Iterator` e `IntoIterator` para tipos próprios.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Qual a diferença entre <code>len</code> e <code>capacity</code>?</summary>

`len` é a quantidade de itens em uso. `capacity` é quanto espaço foi reservado
no heap. `capacity` é sempre maior ou igual a `len`; quando o tamanho passa da
capacidade, o vetor realoca e copia os elementos.
</details>

<details>
<summary>2. Por que <code>binary_search</code> exige vetor ordenado?</summary>

Porque ele não percorre o vetor: ele descarta metades com base na comparação. Se
o vetor não estiver ordenado, a comparação não garante em qual metade o item
está, e o resultado fica incorreto sem erro de compilação.
</details>

<details>
<summary>3. Quando usar <code>HashMap</code> e quando usar <code>BTreeMap</code>?</summary>

`HashMap` para busca por chave sem ordem, com O(1) amortizado. `BTreeMap` quando
a ordem importa ou quando você precisa de ranges, com O(log n). `BTreeMap` exige
`Ord`; `HashMap` exige `Hash + Eq`.
</details>

<details>
<summary>4. Qual a diferença entre <code>Fn</code>, <code>FnMut</code> e <code>FnOnce</code>?</summary>

`Fn` pode ser chamada várias vezes sem alterar o que capturou. `FnMut` pode
alterar o estado capturado. `FnOnce` consome o que capturou e só pode ser
chamada uma vez. Toda closure implementa pelo menos um dos três.
</details>

<details>
<summary>5. O que significa dizer que um iterador é lazy?</summary>

Que os adaptadores como `map` e `filter` não percorrem a coleção quando são
chamados. Eles só constroem o pipeline. O trabalho acontece quando um consumidor
como `collect`, `sum` ou `for` chama `next`.
</details>

<details>
<summary>6. Qual a diferença entre <code>iter</code>, <code>iter_mut</code> e <code>into_iter</code>?</summary>

`iter` empresta cada item como `&T`; `iter_mut` empresta como `&mut T`;
`into_iter` consome a coleção e devolve `T`. O `for v in &v` usa `iter`, e
`for v in v` usa `into_iter`.
</details>

<details>
<summary>7. Para que serve <code>collect::&lt;Result&lt;Vec&lt;_&gt;, _&gt;&gt;()</code>?</summary>

Para transformar um iterador de `Result` em um único `Result` com a coleção dos
valores. Se qualquer item for `Err`, o `collect` para no primeiro erro e devolve
esse `Err`; se todos forem `Ok`, devolve `Ok(Vec<_>)`.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 6 e executei os exemplos;
- [ ] completei os cinco passos e o desafio do laboratório (opcional);
- [ ] usei `with_capacity` e expliquei a diferença para `len`;
- [ ] escolhi entre `HashMap`, `HashSet`, `BTreeMap` e `BTreeSet`;
- [ ] escrevi closures com `Fn`, `FnMut` e `FnOnce`;
- [ ] usei `move` para devolver uma closure;
- [ ] compus um pipeline sem `collect` intermediário;
- [ ] coletei em `Result` e tratei o primeiro erro;
- [ ] implementei `Iterator` para uma struct própria;
- [ ] `cargo fmt` foi executado e os avisos do `clippy` foram avaliados.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `E0499`/`E0502` | mutação e empréstimo ao mesmo tempo; separe as fases |
| `E0507: cannot move out of ...` | a closure moveu o valor; use `&`/`&mut` |
| `E0596: cannot borrow as mutable` | declare a closure como `mut` |
| `E0515`/`E0597` | closure ou iterador empresta um local que morre |
| `E0382: use of moved value` | `into_iter` consumiu a coleção; recrie ou use `iter` |
| `E0282: type annotations needed` | anote o destino do `collect` ou use turbofish |
| `E0046: missing next` | implemente `next` no `Iterator` |
| `E0277` | falta `Hash`/`Eq`/`Ord` ou o tipo não é iterador |

Se algum desses aparecer, volte à aula correspondente. Rode `rustc --explain
E0382` (ou o código do erro) para ver a explicação oficial.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-basic-module-7"
    moduleName="Módulo 07: Coleções e iteradores"
/>

## Próximo módulo

No [Módulo 08](../rust-module-8/index.md) o foco passa para **módulos, crates e
Cargo**: dividir o projeto em lib e bin, criar um workspace e controlar
dependências. O pipeline que você escreveu aqui vira uma biblioteca reutilizável.

Até lá! 🦀
