---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 03

Você começou o módulo usando macros sem pensar; termina sabendo **escolher**
quando escrever uma. O critério não é gosto: é sintaxe variável, geração de
código a partir de nomes ou necessidade de inspecionar um tipo.

## O que você aprendeu

- `macro_rules!` casa **sintaxe**, não valores; a expansão é validada pelo
  compilador antes da checagem de tipos.
- Braços são testados na ordem; o fragmento mais específico dá a melhor
  mensagem de erro.
- `$( ... ),*` repete por argumento; `*` aceita zero, `+` exige um, e `$(,)?`
  aceita a vírgula final.
- Código comum fica **fora** da repetição; código dependente do argumento fica
  dentro.
- Higiene protege variáveis locais; `$crate` protege caminhos de macros
  exportadas.
- `#[macro_export]` publica a macro na raiz do crate; chamadas usam caminho
  qualificado.
- `cargo expand` mostra o código que o compilador realmente viu.
- Proc-macros (`derive`, attribute, function-like) rodam como programa de
  compilação, recebem `TokenStream`, parseiam com `syn` e geram com `quote`.
- Função, genérico e trait resolvem a maioria dos reaproveitamentos melhor que
  macro.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que `macro_rules!` não é substituição de texto?</summary>

Porque o padrão casa **tokens e fragmentos de sintaxe** e a expansão precisa ser
Rust válido. O compilador valida o resultado e emite erros normais, com span no
local da chamada. Não há `eval`: a expansão é feita em tokens, não concatenando
strings.
</details>

<details>
<summary>2. Para que serve o fragmento <code>tt</code>?</summary>

Para casar **um** token ou grupo delimitado. É a válvula de escape quando a
gramática do argumento é livre (DSLs como `sql!` e `html!`). Para o resto,
prefira `expr`, `ident`, `ty` ou `literal`, que produzem mensagens de erro
melhores.
</details>

<details>
<summary>3. O que <code>$(,)?</code> faz e por que aparece tanto?</summary>

É um grupo de repetição opcional que aceita **zero ou uma** vírgula no fim dos
argumentos. Sem ele, `soma!(1, 2, 3,)` não compila. Ele deixa a macro tolerante à
vírgula final, como `vec!` e `println!`.
</details>

<details>
<summary>4. O que é higiene de macro?</summary>

Identificadores locais criados pela expansão não colidem com identificadores do
código chamador. A macro tem o próprio “escopo” para variáveis. Isso **não**
vale para itens (funções, structs) nem para nomes de campo: dois `fn helper` no
mesmo módulo colidem.
</details>

<details>
<summary>5. Quando usar <code>$crate</code>?</summary>

Sempre que a macro referenciar um item do crate que a definiu (função, tipo ou
outra macro). `$crate` resolve para o crate de origem mesmo quando a chamada vem
de outro crate; `crate::` resolveria para o crate do chamador e quebraria.
</details>

<details>
<summary>6. Onde uma macro com <code>#[macro_export]</code> fica disponível?</summary>

Na **raiz** do crate, independentemente do módulo onde foi escrita. A chamada é
`crate::minha_macro!` internamente ou `meu_crate::minha_macro!` de fora.
</details>

<details>
<summary>7. Por que proc-macros precisam de um crate separado?</summary>

Porque elas são programas executados pelo compilador durante a compilação e o
crate precisa declarar `proc-macro = true` no `Cargo.toml`. Esse crate não pode
exportar itens comuns; ele só produz macros. É também por isso que não rodam no
Playground.
</details>

<details>
<summary>8. Você precisa de comportamento diferente para <code>i32</code> e <code>String</code>. Macro ou trait?</summary>

Trait. `macro_rules!` não vê tipos e não consegue escolher a implementação.
Trait com `impl` por tipo (ou uma função genérica com bounds) expressa a regra,
mantém o autocomplete e produz erros claros.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e rodei todos os snippets interativos;
- [ ] escrevo uma `macro_rules!` com braços e escolho o fragmento certo;
- [ ] uso repetição, separador e `$(,)?` sem copiar de outro lugar;
- [ ] explico higiene e uso `$crate` em macro exportada;
- [ ] sei expandir com `cargo expand` e ler o resultado;
- [ ] reconheço derive, attribute e function-like;
- [ ] decido entre função, genérico, trait e macro com critério;
- [ ] completei o laboratório de validação (opcional) com a saída exata em
      execuções repetidas.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `macro not found` | macro não exportada, fora do escopo textual ou caminho errado |
| `no rules expected this token` | o padrão de tokens não casa; confira vírgulas e fragmentos |
| `local ambiguity` | dois braços casam ao mesmo tempo; ordene ou restrinja |
| `expected expression` na expansão | braço gerou statement onde se espera expressão |
| `cannot find macro ... in this scope` em outro crate | falta `#[macro_export]` ou o caminho qualificado |
| Erro estranho em macro grande | `cargo expand` antes de qualquer alteração |

`rustc --explain` ajuda pouco aqui: o problema quase sempre está na expansão.
`cargo expand` e um snippet mínimo reproduzem o caso em segundos.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-middle-module-3"
    moduleName="Módulo 03: Macros"
/>

## O que vem depois

O [Módulo 04: Persistência avançada com Postgres e sqlx](../rust-module-4/index.md)
leva o `catalogo-api` para o Postgres, com pool, transações e queries
verificadas em tempo de compilação, e é onde uma macro de verdade (`query!`)
aparece no fluxo do projeto. Em seguida, o
[Módulo 05: Arquitetura e serde avançado](../rust-module-5/index.md) organiza
esse serviço em camadas. Para consultar o plano completo, veja a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).

Até a próxima! 🦀
