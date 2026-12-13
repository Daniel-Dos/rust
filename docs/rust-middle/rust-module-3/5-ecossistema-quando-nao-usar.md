---
sidebar_position: 5
sidebar_label: Ecossistema e quando não usar
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Ecossistema e quando não usar

## Objetivo

Ao final desta aula, você será capaz de:

- reconhecer as macros que já usa todos os dias e por que elas são macros;
- escolher entre função genérica, trait e macro com um critério objetivo;
- evitar os custos típicos de macro: erro obscuro, código inflado e
  autocomplete perdido;
- revisar uma macro existente sem transformar o domínio em sintaxe secreta.

## Você já usa macros o tempo todo

| Macro | Por que é macro | Alternativa não existe porque |
| --- | --- | --- |
| `println!`/`format!` | formato checado em compilação e args variádicos | função não aceita aridade variável |
| `vec!` | `vec![0; 10]` e `vec![1, 2, 3]` são sintaxes diferentes | são dois formatos de chamada |
| `assert_eq!` | imprime os dois lados quando falha | precisa saber a expressão original |
| `matches!` | açúcar para `match` | precisa do padrão como sintaxe |
| `write!`/`writeln!` | formato + `Result` | variádico com formato |
| `#[derive(...)]` | gera `impl` a partir da struct | precisa dos campos |
| `tracing::info!` | campos estruturados opcionais | variádico com nomes |
| `sqlx::query!` | SQL checado no banco em compilação | precisa parsear string |

O padrão é sempre o mesmo: **sintaxe variável** ou **necessidade de olhar a
estrutura do código**. Quando o problema é só “reaproveitar lógica”, função
resolve, e resolve melhor.

## O critério de decisão

Antes de escrever uma macro, responda na ordem:

1. **É uma operação com valores?** Função. Tipagem, teste, autocomplete e
   mensagem de erro de graça.
2. **É a mesma operação para vários tipos?** Função genérica com bounds ou
   trait. O compilador escolhe a implementação e você não duplica código.
3. **É comportamento diferente por tipo?** Trait com `impl` por tipo. Macro não
   vê tipos; trait é o mecanismo certo.
4. **É a mesma sintaxe repetida com nomes diferentes?** Aí sim: macro.
5. **Precisa dos campos/nomes de um tipo?** Proc-macro (`derive`).

O erro mais comum em código de produção não é macro errada: é macro onde
caberia uma função. O resultado é erro de compilação apontando tokens gerados,
impossível de testar isoladamente e invisível para o autocomplete.

## Exemplo: função contra macro para a mesma regra

<InteractiveCodeSnippet
    src="code/mod13/quando-nao-usar.rs"
    allowExecute={true}
    allowEdit={true} />

```text
funcao: Err("quantidade fora da faixa: 0")
macro: Err("quantidade fora da faixa: 0")
valido: Ok(3)
```

O comportamento é idêntico, mas os custos não:

- a **função** é testável com `#[test]`, aparece no autocomplete, entra em
  documentação e o erro aponta o argumento;
- a **macro** expande no local, o erro cita tokens gerados e o corpo não pode
  ser testado separadamente;
- repare que `$quantidade` é avaliado **duas vezes** na expansão. Se fosse
  `proximo_id()`, a chamada aconteceria duas vezes. Função avalia uma vez.

Moral: use macro para **sintaxe**, não para esconder uma regra que uma função
expressa melhor.

## Os custos que ninguém mostra no tutorial

- **Mensagem de erro**: o compilador aponta a expansão, não o seu código. Um
  `macro_rules!` mal escrito pode transformar um erro de tipo em uma parede de
  tokens.
- **Código inflado**: cada chamada gera uma cópia. Em laço apertado, isso
  aumenta binário e tempo de compilação; função é otimizada e compartilhada.
- **Autocomplete e “go to definition”**: a IDE não expande macros com a mesma
  fidelidade do compilador. Navegar em código cheio de macro é mais lento.
- **Documentação**: macro exportada precisa de doc e exemplo; sem isso,
  ninguém descobre a sintaxe aceita.
- **Teste**: o corpo da macro não tem `#[test]`. Você testa pela chamada, com
  todos os formatos que o padrão aceita.

## Checklist antes de commitar uma macro

- [ ] a sintaxe aceita está documentada com um exemplo de cada braço;
- [ ] existe teste cobrindo cada braço, inclusive o caso de erro;
- [ ] a macro usa `$crate` se referencia item do próprio crate;
- [ ] não há avaliação repetida de argumento com efeito colateral;
- [ ] o padrão é o mais específico possível (`expr` antes de `tt`);
- [ ] `cargo expand` foi conferido em pelo menos uma chamada;
- [ ] existe motivo para não ser função, genérico ou trait.

:::info[Quando a macro é a resposta certa]
Macros brilham em três cenários: **DSL embutida** (`sql!`, `html!`),
**boilerplate que depende de nomes** (derives) e **sintaxe variádica** com
checagem em compilação (`println!`). Fora desses, desconfie.
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| Macro para lógica simples | erro obscuro e sem teste | função |
| Macro para variar por tipo | não consegue ver o tipo | trait ou genérico |
| Argumento avaliado duas vezes | efeito colateral duplicado | avalie em `let` na expansão |
| Padrão amplo demais (`tt`) | aceita qualquer coisa e falha tarde | use `expr`/`ident` |
| Macro sem doc | ninguém sabe a sintaxe | doc comment com exemplos |
| Macro gigante | binário inflado | divida ou use função |

</div>
<div className="col col--5">

<LessonFigure
    name="seguranca"
    alt="Ferris com um escudo ao lado de um portão, representando o critério que barra macros desnecessárias antes de elas entrarem no código."
    caption="Antes da macro, pergunte: função, genérico ou trait resolvem?"
    size="medium"
/>

</div>
</div>

## Resumo

- O ecossistema usa macro onde há sintaxe variável ou necessidade de inspecionar
  estrutura.
- Função, genérico e trait cobrem a maioria dos reaproveitamentos com menos
  custo.
- Macro cobra em mensagem de erro, tamanho de binário, autocomplete e teste.
- Documente cada braço e teste cada formato antes de publicar.

<LessonComplete
    moduleId="rust-middle-module-3"
    lessonId="5-ecossistema-quando-nao-usar"
/>

Hora de aplicar tudo no [Laboratório: validação no `catalogo-core`](./6-laboratorio.md).
