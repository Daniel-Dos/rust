---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 01

Parabéns! Você concluiu os fundamentos do Rust.

## O que você aprendeu

- A história e o propósito do Rust.
- As características que tornam a linguagem segura, rápida e concorrente.
- Como instalar o Rust com `rustup` e usar o `cargo`.
- A estrutura básica de um programa.
- Variáveis, mutabilidade, shadowing e constantes.
- Tipos primitivos, tuplas, arrays e operadores.

## Quiz rápido

Teste seu entendimento. Tente responder antes de abrir as respostas.

<details>
<summary>1. Variáveis em Rust são mutáveis por padrão?</summary>

Não. Elas são **imutáveis** por padrão. Use `mut` para permitir alterações.
</details>

<details>
<summary>2. Qual a diferença entre <code>mut</code> e shadowing?</summary>

`mut` permite alterar o valor mantendo o mesmo tipo. Shadowing (`let` novamente)
cria uma nova variável, que pode ter outro tipo.
</details>

<details>
<summary>3. Qual o tipo padrão de um inteiro?</summary>

`i32`. Para índices e tamanhos, usa-se `usize`.
</details>

<details>
<summary>4. O que acontece com <code>let x = 10; x = 11;</code>?</summary>

O compilador retorna um erro, porque `x` é imutável.
</details>

<details>
<summary>5. Por que <code>10 / 3</code> resulta em <code>3</code>?</summary>

Porque ambos os operandos são inteiros. Para obter `3.33`, use `10.0 / 3.0`.
</details>

## Erros comuns e como o compilador ajuda

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Reatribuir variável imutável | `cannot assign twice to immutable variable` | adicionar `mut` |
| Esquecer `;` | `expected ';'` | adicionar ponto e vírgula |
| Usar `'` em string | `character literal may only contain one codepoint` | usar aspas duplas |
| Tipo incompatível | `mismatched types` | converter com `as` ou ajustar o tipo |

:::tip[Leia o erro inteiro]
As mensagens do Rust são longas de propósito: elas mostram o trecho do código,
a causa e frequentemente uma sugestão pronta.
:::

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-basic-module-1"
    moduleName="Módulo 01: Introdução e fundamentos da linguagem Rust"
/>

## Próximo módulo

No **Módulo 02: Controle de fluxo, coleções e modelagem de dados**, você vai
aprender `if`, `match`, laços, `Vec`, `HashMap`, structs e enums, e vai
construir um CRUD de produtos em memória. Siga para o
[módulo 02](../rust-module-2/index.md).

Continue praticando e bem-vindo ao mundo do Rust! 🦀
