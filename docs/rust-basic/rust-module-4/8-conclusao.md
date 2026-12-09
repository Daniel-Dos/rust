---
sidebar_position: 8
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 04

Parabéns! Você concluiu o módulo que explica o coração da segurança de memória
do Rust: ownership, empréstimos e lifetimes. As regras que pareciam burocracia
agora têm um propósito claro e um custo zero em tempo de execução.

## O que você aprendeu

- Diferenciar stack e heap e descrever a representação de `String` (ponteiro,
  tamanho e capacidade).
- Distinguir `len` de `capacity` e reservar espaço com `with_capacity`.
- Aplicar as três regras de ownership e reconhecer um `move` em atribuições,
  funções e laços.
- Escolher entre `Copy`, `clone` e empréstimo, deixando o custo da cópia
  explícito.
- Prever a ordem de `drop` e confiar na liberação automática sem GC.
- Criar `&` e `&mut` e respeitar a regra um `&mut` ou vários `&`.
- Usar NLL para perceber que o empréstimo termina no último uso.
- Ler diagnósticos do borrow checker e reduzir o escopo para resolver conflitos.
- Fatiar texto e coleções com `&str`, `&[T]` e `&mut [T]`.
- Preferir `&str` a `&String` e `&[T]` a `&Vec<T>` nas APIs.
- Anotar lifetimes em funções com mais de um parâmetro de referência.
- Aplicar as três regras de elision e reconhecer quando a anotação é dispensável.
- Declarar structs com referência, repetir o lifetime no `impl` e usar `'static`
  com critério.
- Entender o que mudou nos temporários da edition 2024.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que <code>let s2 = s1;</code> invalida <code>s1</code> quando o tipo é <code>String</code>?</summary>

Porque `String` não implementa `Copy`. A atribuição move a posse: os três campos
da stack são copiados, mas o dono do bloco no heap passa a ser `s2`. Manter `s1`
válida criaria dois donos e um `double free` no fim do escopo.
</details>

<details>
<summary>2. Qual a diferença entre <code>Copy</code> e <code>Clone</code>?</summary>

`Copy` é uma cópia bit a bit, implícita e gratuita, permitida só em tipos de
tamanho fixo e sem destrutor. `Clone` é uma cópia explícita que pode alocar, como
duplicar o texto de uma `String`; o custo fica visível no código com `.clone()`.
</details>

<details>
<summary>3. Por que o código compila quando você usa <code>&mut</code> depois do último uso do <code>&</code>?</summary>

Por causa das non-lexical lifetimes (NLL). O compilador não estende o empréstimo
até o fim do bloco: ele termina no último uso da referência. Se o `println!` que
usa a referência imutável vier antes da escrita, os dois empréstimos não se
sobrepõem.
</details>

<details>
<summary>4. O que o borrow checker verifica, e quando?</summary>

Ele verifica, em tempo de compilação, se toda referência aponta para um dado que
vive o suficiente e se as regras de exclusividade foram respeitadas. Não há
checagem em runtime: o binário não carrega essa lógica.
</details>

<details>
<summary>5. Por que <code>fn mais_longa(x: &str, y: &str) -> &str</code> exige anotação de lifetime?</summary>

Porque há dois parâmetros de referência e o compilador não sabe de qual deles o
retorno vem. A regra 2 de elision só se aplica quando existe exatamente um
parâmetro de referência. A correção é `fn mais_longa<'a>(x: &'a str, y: &'a str)
-> &'a str`, que liga os dois parâmetros e o retorno ao mesmo `'a`.
</details>

<details>
<summary>6. Quando uma struct precisa declarar <code>&lt;'a&gt;</code>?</summary>

Sempre que guarda uma referência, como `struct Trecho<'a> { texto: &'a str }`. O
lifetime garante que a struct não sobreviva ao dado apontado. O `impl` também
repete o parâmetro: `impl<'a> Trecho<'a>`.
</details>

<details>
<summary>7. <code>'static</code> é a solução para um erro de lifetime?</summary>

Quase nunca. `'static` significa que a referência pode viver o programa inteiro,
como os literais que ficam no binário. Aplicá-lo a uma referência local só
empurra o erro adiante ou exige vazar memória. O mais comum é devolver o valor
com posse.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 6 e executei os exemplos;
- [ ] completei as cinco práticas e o desafio do laboratório (opcional);
- [ ] expliquei, sem consultar, as três regras de ownership;
- [ ] resolvi pelo menos um erro `E0502` reduzindo escopo, sem `clone`;
- [ ] troquei uma API de `&String` para `&str` e de `&Vec<T>` para `&[T]`;
- [ ] anotei lifetimes em uma função com dois parâmetros de referência;
- [ ] declarei uma struct com campo `&'a T` e implementei um método que devolve
      `&'a`;
- [ ] `cargo fmt` e `cargo clippy` rodaram sem avisos.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `E0382: borrow of moved value` | o valor foi movido; use referência ou reordene |
| `E0499: cannot borrow ... as mutable more than once` | dois `&mut` ao mesmo tempo; encerre o primeiro |
| `E0502: ... also borrowed as immutable` | há leitura e escrita simultâneas; separe os usos |
| `E0505: cannot move out of ... because it is borrowed` | termine o empréstimo antes do move |
| `E0596: ... not declared as mutable` | falta `let mut` na variável |
| `E0597: ... does not live long enough` | o dado morre antes da referência; aumente o escopo |
| `E0106: missing lifetime specifier` | anote `'a` nos parâmetros e no retorno |
| `E0515: cannot return value referencing local variable` | devolva o valor com posse |
| `E0716: temporary value dropped while borrowed` | dê um nome ao temporário com `let` |

Se algum desses aparecer, volte à aula correspondente. Rode `rustc --explain
E0502` (ou o código do erro) para ver a explicação oficial.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-basic-module-4"
    moduleName="Módulo 04: Ownership, borrowing e lifetimes"
/>

## Próximo módulo

No [Módulo 05](../rust-module-5/index.md) o foco passa para **traits e
generics**: como escrever código que serve para vários tipos sem repetição. Você
vai ver que lifetimes são apenas mais um tipo de parâmetro genérico, agora com
nome e regras familiares.

Até lá! 🦀
