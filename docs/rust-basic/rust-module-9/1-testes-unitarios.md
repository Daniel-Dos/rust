---
sidebar_position: 1
sidebar_label: Testes unitários
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Testes unitários

Um teste unitário verifica uma unidade pequena em isolamento. Em Rust ele mora
no mesmo arquivo do código, dentro de um módulo `tests`, e roda com
`cargo test`. Como o módulo é filho, ele enxerga até funções privadas.

## Objetivo

Ao final desta aula, você será capaz de:

- estruturar testes em `#[cfg(test)] mod tests`;
- trazer o código para o escopo com `use super::*`;
- escolher entre `assert!`, `assert_eq!` e `assert_ne!`;
- dar nomes descritivos e testar um comportamento por função;
- testar funções privadas;
- ler a saída do `cargo test` quando um teste falha.

## O módulo `tests`

O `cargo new --lib` já gera um exemplo:

```rust showLineNumbers
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
```

Três peças:

- `#[cfg(test)]` compila o módulo só sob `cargo test`;
- `mod tests` é um módulo comum, sujeito às regras de visibilidade;
- `use super::*` traz os itens do módulo pai para dentro dos testes.

`#[test]` marca a função. O harness chama todas as funções marcadas em threads
separadas e considera falha qualquer pânico.

## As macros de asserção

| Macro | Passa quando | Use para |
| --- | --- | --- |
| `assert!(cond)` | `cond` é `true` | condições gerais |
| `assert_eq!(a, b)` | `a == b` | igualdade, mostra os dois valores |
| `assert_ne!(a, b)` | `a != b` | garantir que mudou ou que não é zero |

`assert_eq!` e `assert_ne!` exigem `Debug` e `PartialEq` nos tipos comparados.
Derive-os quando necessário:

```rust showLineNumbers
#[derive(Debug, PartialEq)]
struct Ponto {
    x: i32,
    y: i32,
}
```

As três macros aceitam uma mensagem customizada, que aparece na falha:

```rust showLineNumbers
assert_eq!(obtido, esperado, "total divergiu para o caso {caso}");
```

<InteractiveCodeSnippet
    src="code/mod9/asserts.rs"
    allowExecute={true}
    allowEdit={true} />

O exemplo acima roda no Playground porque não usa `#[test]`: apenas executa as
asserções dentro de `main`. O harness de testes não roda no Playground, então os
exemplos com `#[test]` nesta aula são estáticos.

## Um teste de verdade

<InteractiveCodeSnippet
    src="code/mod9/testes-unitarios.rs"
    allowExecute={false}
    allowEdit={false} />

Observe:

- cada teste verifica **um** comportamento, com nome que descreve a regra;
- `calcular_desconto` é testada com um caso feliz, um caso de erro e um caso
  de borda;
- `normalizar` é privada e mesmo assim testada, porque `use super::*` traz o
  módulo pai inteiro para o escopo;
- a comparação de `f64` usa uma tolerância, não `==` direto.

:::warning[Playground não roda testes]
O editor executa um único arquivo como binário, sem o harness do `cargo test`.
Para rodar os exemplos com `#[test]`, copie o arquivo para `src/lib.rs` de um
projeto local e execute:

```bash showLineNumbers
cargo test
```
:::

## Nomes e granularidade

Um nome bom responde "o que deve acontecer". Compare:

| Ruim | Bom |
| --- | --- |
| `test1` | `desconto_de_dez_por_cento_reduz_o_preco` |
| `testa_erro` | `percentual_acima_de_cem_retorna_erro` |
| `test_normaliza` | `normaliza_espacos_e_maiusculas` |

Evite um teste gigante que cobre tudo: quando ele falha, você não sabe qual
regra quebrou. Vários testes pequenos apontam a causa.

Também evite lógica no teste. Se o teste recalcula o resultado com a mesma
fórmula da implementação, ele passa mesmo quando a fórmula está errada. Use
valores esperados literais.

## Testando código privado

Rust permite testar funções privadas porque o módulo `tests` é filho do módulo
que contém o código. Isso é útil para funções auxiliares com regras delicadas.
Não é obrigatório: se a função é detalhe interno, teste o comportamento público
que a usa. Teste a privada quando ela concentra uma regra que merece feedback
direto.

## Lendo a falha

Quando `assert_eq!(5, 4)` falha, a saída mostra:

```text
assertion `left == right` failed
  left: 5
 right: 4
```

Em Rust, a ordem é `left` e `right`, não "esperado e obtido". Inverter os
operandos troca qual valor aparece em cada lado, mas o teste passa ou falha do
mesmo jeito. O importante é que os dois valores apareçam.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## Erros comuns

| Erro | Mensagem | Correção |
| --- | --- | --- |
| Esquecer `#[test]` | teste não aparece na saída | adicione o atributo |
| Esquecer `#[cfg(test)]` | testes entram no binário | envolva o módulo |
| Tipo sem `Debug` | `doesn't implement Debug` | derive `Debug` |
| Tipo sem `PartialEq` | `can't compare` | derive `PartialEq` |
| Comparar `f64` com `==` | falha por precisão | use tolerância |
| Teste depende de ordem | falha intermitente | torne cada teste independente |

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, representando a escrita de testes unitários e a verificação de comportamento."
    caption="Um comportamento por teste, com nome que explica a regra."
    size="small"
/>

</div>
</div>

## Resumo

- Testes unitários moram em `#[cfg(test)] mod tests`.
- `use super::*` traz o código do módulo pai.
- `assert!` verifica condição; `assert_eq!`/`assert_ne!` comparam valores.
- Teste um comportamento por função, com nome descritivo.
- Funções privadas podem ser testadas.
- `cargo test` roda tudo; o Playground não roda o harness.

<LessonComplete
    moduleId="rust-basic-module-9"
    lessonId="1-testes-unitarios"
/>

Na próxima aula você testa a biblioteca de fora dela:
[testes de integração](./2-testes-integracao.md).
