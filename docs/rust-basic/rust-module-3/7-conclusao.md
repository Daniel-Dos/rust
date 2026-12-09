---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 03

Parabéns! Você concluiu o módulo que organiza o comportamento do programa:
funções, métodos e pattern matching. Agora o código tem peças nomeadas, tipos com
responsabilidades e estados tratados de forma explícita.

## O que você aprendeu

- Declarar funções com `fn`, `snake_case`, parâmetros tipados e `->`.
- Distinguir statements de expressões e entender o efeito do `;` no retorno.
- Usar retorno implícito, `return` antecipado e tuplas como retorno.
- Criar métodos com `&self`, `&mut self` e `self`, além de funções associadas.
- Encadear métodos devolvendo `&mut Self` e reconhecer o autoref.
- Desmontar tuplas, structs e variantes de enum com padrões.
- Aplicar `|`, faixas `..=`, `_`, `_nome`, `..`, guards e `@`.
- Explicar por que guards não contam para a exaustividade.
- Usar `if let`, `while let` e `let ... else` com critério.
- Projetar enums, newtypes e construtores que impedem estados inválidos.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que a última expressão de uma função não deve terminar com <code>;</code>?</summary>

Porque o `;` transforma a expressão em statement, e o bloco passa a devolver
`()`. Se a função promete `-> i32`, o compilador acusa
`expected i32, found ()`. Sem `;`, o valor da expressão é o valor de retorno.
</details>

<details>
<summary>2. Quando usar <code>&amp;self</code>, <code>&amp;mut self</code> e <code>self</code>?</summary>

`&self` para ler sem alterar, `&mut self` para alterar a instância (exige
`let mut`) e `self` para consumir a instância. Depois de um método `self`, a
variável original não pode mais ser usada; ownership é o tema do Módulo 04.
</details>

<details>
<summary>3. O que um guard faz e como ele afeta a exaustividade?</summary>

Um guard é uma condição extra no braço, como `Some(x) if x % 2 == 0`. Ele evita
aninhar um `if` e permite comparar o valor do padrão com variáveis de fora. Como
o compilador não consegue provar que o guard cobre todos os valores, aquele braço
não conta para a exaustividade: é preciso um braço final sem guard (`_` ou um
binding).
</details>

<details>
<summary>4. Qual a diferença entre <code>if let</code> e <code>match</code>?</summary>

`if let` é um `match` de um braço só: ele executa o bloco se o padrão casar e
ignora silenciosamente o resto. `match` exige cobrir todos os casos e avisa
quando falta um. Use `if let` quando só um caso importa; use `match` quando todos
importam.
</details>

<details>
<summary>5. Por que o <code>else</code> de <code>let ... else</code> precisa divergir?</summary>

Porque a variável do lado esquerdo precisa existir depois do `let`. Se o padrão
falhar e o `else` continuar normalmente, a variável ficaria sem valor. Por isso o
`else` usa `return`, `break`, `continue` ou algo que nunca retorna.
</details>

<details>
<summary>6. O que é um newtype e para que serve?</summary>

É uma struct com um único campo que cria um tipo novo em volta de um valor, como
`struct ProdutoId(u32)`. Ele impede passar um `u32` qualquer onde se espera um
id, pega trocas de argumento em tempo de compilação e não custa nada em tempo de
execução.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e executei os exemplos;
- [ ] completei as seis práticas e o desafio do laboratório (opcional);
- [ ] refatorei o CRUD em funções e métodos;
- [ ] usei guards e `@` em pelo menos um `match`;
- [ ] tratei `Option` com `if let` e `let ... else`, sem `unwrap()`;
- [ ] criei um enum de domínio e um newtype no desafio;
- [ ] `cargo fmt` e `cargo clippy` rodaram; o aviso `ptr_arg` em `&Vec<T>` é
      esperado até o Módulo 04.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `expected i32, found ()` | sobrou um `;` na última expressão |
| `cannot borrow ... as mutable` | o método pede `&mut self`, mas a variável não é `mut` |
| `non-exhaustive patterns` | falta um braço ou um catch-all após guards |
| `borrow of moved value` | um método `self` consumiu a instância |
| `expected ProdutoId, found u32` | construa o newtype: `ProdutoId(x)` |
| `else block must diverge` | use `return`, `break` ou `continue` |

Se algum desses aparecer, volte à aula correspondente: a mensagem do compilador
costuma apontar a linha e a correção.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-basic-module-3"
    moduleName="Módulo 03: Funções, métodos e pattern matching"
/>

## Próximo módulo

No [Módulo 04](../rust-module-4/index.md) você estuda **ownership, borrowing e
lifetimes**, o coração da segurança de memória do Rust. Tudo o que aqui apareceu
como `&self`, `&mut self` e autoref ganha regras explícitas.

Até lá! 🦀
