---
sidebar_position: 3
sidebar_label: Doc tests
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Doc tests

Todo exemplo em `///` ou `//!` é compilado e executado por `cargo test`. Isso
transforma a documentação em **contrato executável**: se a API muda e o exemplo
para de funcionar, o teste quebra antes de o usuário descobrir.

## Objetivo

Ao final desta aula, você será capaz de:

- escrever exemplos em `///` e `//!`;
- rodar só os doc tests com `cargo test --doc`;
- usar `no_run`, `should_panic`, `compile_fail` e `text`;
- usar `?` dentro de um doc test;
- esconder linhas de preparação com `#`;
- tratar doc tests como contrato da API pública.

## O básico

```rust showLineNumbers
/// Soma dois inteiros.
///
/// ```
/// use calculadora::somar;
///
/// assert_eq!(somar(2, 3), 5);
/// ```
pub fn somar(a: i32, b: i32) -> i32 {
    a + b
}
```

O bloco sem linguagem é tratado como Rust. O `rustdoc` injeta
`extern crate <mycrate>;` e envolve o código em `fn main()` quando não há um.
Por isso o exemplo acima não escreve `main`, mas o `use` continua necessário: o
doc test é um crate separado e só enxerga a API pública. Nos exemplos desta
aula, o pacote se chama `calculadora`; troque pelo nome do seu crate.

Rode apenas os doc tests:

```bash showLineNumbers
cargo test --doc
```

## Atributos de cerca

O texto depois das crases controla como o exemplo é tratado:

| Cerca | O que faz |
| --- | --- |
| ` ``` ` | compila e executa |
| ` ```no_run ` | compila, mas não executa |
| ` ```should_panic ` | compila e exige pânico |
| ` ```compile_fail ` | não compila; o teste passa se o erro ocorrer |
| ` ```text ` | não compila, apenas ilustra |
| ` ```ignore ` | não compila (evite; prefira `text`) |

`no_run` é para exemplos que dependem de rede, arquivo ou de um servidor.
`should_panic` documenta uma condição de pânico. `compile_fail` protege uma
invariante: o exemplo só passa se continuar **não** compilando.

`compile_fail` exige um erro de compilação de verdade. Ignorar o retorno com
`let _ = dividir(1, 2)` não serve: `Result` é `#[must_use]`, mas isso gera
apenas o warning `unused_must_use`, e o doc test falharia.

<InteractiveCodeSnippet
    src="code/mod9/doc-tests.rs"
    allowExecute={false}
    allowEdit={false} />

:::warning[`compile_fail` não é eterno]
Um exemplo que falha hoje pode compilar amanhã se a linguagem ganhar uma
capacidade nova. Use `compile_fail` para invariantes claras e revise quando
atualizar a toolchain.
:::

## `?` em doc test

Um exemplo pode usar `?`, mas o `main` implícito não devolve `Result`. A saída é
declarar um `main` que devolve `Result`:

```rust showLineNumbers
/// Lê um número da entrada.
///
/// ```no_run
/// use std::io;
///
/// fn main() -> io::Result<()> {
///     let mut linha = String::new();
///     io::stdin().read_line(&mut linha)?;
///     Ok(())
/// }
/// ```
pub fn ler_numero() {}
```

Também é possível omitir o `main` e anotar o tipo do erro no fim:

```rust showLineNumbers
/// ```no_run
/// use std::io;
///
/// let mut linha = String::new();
/// io::stdin().read_line(&mut linha)?;
/// # Ok::<(), io::Error>(())
/// ```
pub fn ler_numero() {}
```

O `#` esconde a linha do leitor, mas ela continua no código compilado.

## Escondendo preparação

Linhas que começam com `# ` aparecem no arquivo mas não na documentação
renderizada. Use para setup que distrai:

```rust showLineNumbers
/// ```
/// # let itens = vec![1, 2, 3];
/// let total: i32 = itens.iter().sum();
/// assert_eq!(total, 6);
/// ```
pub fn total() {}
```

Não abuse: se metade do exemplo está escondida, o leitor não consegue
reproduzi-lo.

## Doc test como contrato

Um doc test bem escrito:

- usa a API como um usuário usaria;
- verifica o resultado com `assert!`;
- cobre o caminho principal, não cada detalhe interno;
- aparece no topo do crate com um exemplo completo.

Ele não substitui teste unitário nem de integração. Ele garante que o exemplo
da documentação não mente. Para o crates.io e o docs.rs, isso é parte da
qualidade percebida: exemplo quebrado é bug na primeira impressão.

## Doc tests e edition 2024

Na edition 2024, o rustdoc combina doc tests compatíveis em um único crate para
acelerar a compilação. Na prática, você não muda nada. Se um exemplo depender
de `std::panic::Location` ou de número de linha, use `standalone_crate` para
isolá-lo. É um detalhe avançado, não uma preocupação do dia a dia.

## Erros comuns

| Erro | Mensagem | Correção |
| --- | --- | --- |
| Exemplo não compila | erro no `cargo test --doc` | corrija o exemplo ou use `no_run` |
| `?` sem `Result` | `mismatched types` | declare `main() -> Result` ou `Ok::<_, E>(())` |
| `compile_fail` que compila | doc test falha | ajuste o exemplo |
| `should_panic` que não falha | doc test falha | garanta o pânico |
| Exemplo depende de rede | falha no CI | use `no_run` |
| Documentação sem exemplo | contrato fraco | adicione um caso mínimo |

## Resumo

- `///` e `//!` geram doc tests executados por `cargo test`.
- `cargo test --doc` roda só eles.
- `no_run`, `should_panic`, `compile_fail` e `text` controlam a cerca.
- `?` exige um `main` que devolva `Result`.
- `#` esconde preparação.
- Doc test é contrato da API pública.

<LessonComplete
    moduleId="rust-basic-module-9"
    lessonId="3-doc-tests"
/>

Agora que os três tipos de teste estão claros, veja padrões para mantê-los
legíveis: [fixtures e padrões](./4-fixtures-e-padroes.md).
