---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 02

Parabéns! Você concluiu o módulo que transforma programas lineares em programas
que decidem, repetem e modelam dados.

## O que você aprendeu

- `if` como expressão, `else if` e a exigência de condições `bool`.
- `loop` com `break` que devolve valor, `while`, `for` em intervalos e coleções.
- `break` e `continue` com rótulos em laços aninhados.
- `match` com padrões, `|`, faixas e o curinga `_`.
- `Vec<T>`: `new`, `vec!`, `push`, `pop`, `.get()`, iteração com `&` e `&mut`,
  e `*` para alterar um valor emprestado.
- `HashMap`: `insert`, `get`, `remove`, iteração e `entry().or_insert()`.
- Structs, field init shorthand, struct update, métodos com `&self` e
  `&mut self`, e tuple structs.
- Enums com variantes de dados diferentes, `impl` em enums e `match` exaustivo.
- `Option<T>`, `if let` e `unwrap_or` no lugar de `null`.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que é possível escrever <code>let x = if cond &#123; 1 &#125; else &#123; 2 &#125;;</code>?</summary>

Porque `if` é uma expressão em Rust: ele devolve o valor do braço executado. Os
dois braços precisam ter o mesmo tipo.
</details>

<details>
<summary>2. Qual a diferença entre <code>v[0]</code> e <code>v.get(0)</code>?</summary>

`v[0]` devolve o item e **entra em pânico** se o índice não existir.
`v.get(0)` devolve `Option<&T>`: `Some` quando existe, `None` quando não. Use
`.get()` quando o índice vem de fora.
</details>

<details>
<summary>3. Por que o compilador impede <code>push</code> enquanto um <code>&v</code> está ativo?</summary>

Porque o `push` pode realocar o vetor na memória, invalidando a referência que
alguém está usando. O compilador recusa misturar empréstimo imutável com
mutável.
</details>

<details>
<summary>4. Quando preferir <code>HashMap</code> a <code>Vec</code>?</summary>

Quando a pergunta principal é "qual o valor desta chave?": busca por id,
contagem de ocorrências, unicidade. O `Vec` é melhor quando a ordem de inserção
importa ou quando os itens serão percorridos por completo.
</details>

<details>
<summary>5. Por que a ordem de iteração de um <code>HashMap</code> não é garantida?</summary>

Porque os itens são distribuídos pelo hash das chaves, com uma semente escolhida
na inicialização do programa. A posição não segue a ordem de inserção nem a
ordem alfabética.
</details>

<details>
<summary>6. O que <code>mapa.entry(chave).or_insert(0)</code> faz?</summary>

Se a chave não existir, insere o valor `0`. Em ambos os casos, devolve uma
referência mutável para o valor, por isso o incremento é
`*mapa.entry(chave).or_insert(0) += 1`.
</details>

<details>
<summary>7. Qual a vantagem de <code>Option&lt;Produto&gt;</code> sobre um <code>null</code>?</summary>

O tipo avisa que o produto pode não existir e o compilador obriga a tratar o
caso `None`. Não há exceção escondida em tempo de execução.
</details>

<details>
<summary>8. O que acontece se um <code>match</code> não cobrir todos os casos?</summary>

O código não compila: `non-exhaustive patterns`. A mensagem indica qual caso
ficou de fora. Isso protege o programa quando um enum ganha uma variante nova.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e executei os exemplos;
- [ ] completei as cinco práticas do laboratório (opcional);
- [ ] implementei o CRUD com `Vec<Produto>`;
- [ ] implementei o CRUD com `HashMap<u32, Produto>`;
- [ ] comparei as duas versões e sei justificar a escolha;
- [ ] concluí o desafio com `estoque` e `enum Status`;
- [ ] `cargo fmt` e `cargo clippy` rodaram sem erros.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `cannot borrow as mutable` | a variável precisa ser `let mut` |
| `non-exhaustive patterns` | falta um braço no `match` |
| `no field ... on type Option<...>` | abra o `Option` com `match` ou `if let` |
| `index out of bounds` | use `.get()` quando o índice não é garantido |
| `borrow of moved value` | um valor foi movido; revise quem é o dono |

Se algum desses aparecer, volte à aula correspondente: a mensagem do compilador
costuma apontar a linha e a correção.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-basic-module-2"
    moduleName="Módulo 02: Controle de fluxo, coleções e modelagem de dados"
/>

## Próximo módulo

No [Módulo 03](../rust-module-3/index.md) você aprofunda **funções e pattern
matching**: parâmetros e retorno, `match` com guards, `while let` e design
idiomático com tipos. O CRUD que você construiu aqui será a base dos exercícios.

Até lá! 🦀
