---
sidebar_position: 8
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 05

Parabéns! Você concluiu o módulo de abstração do curso. Generics, traits e
trait objects são o que permitem escrever bibliotecas reutilizáveis em Rust sem
abrir mão de performance, e agora você sabe escolher entre eles.

## O que você aprendeu

- Escrever funções, structs e enums genéricos.
- Explicar monomorphization e seu efeito no tamanho do binário.
- Declarar traits, implementá-los e fornecer métodos default.
- Exigir comportamento com `T: A + B`, `where` e `impl Trait`.
- Usar `Debug`, `Display`, `Clone`, `Copy`, `PartialEq`, `Default` e
  `From`/`Into`.
- Reconhecer a orphan rule e resolver com newtype.
- Criar `&dyn` e `Box<dyn>` para coleções heterogêneas.
- Verificar se um trait é dyn compatible.
- Usar associated types, supertraits e impl condicional.
- Escolher entre enum, generics, `dyn` e associated types com critério.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. O que acontece com uma função genérica em tempo de compilação?</summary>

O compilador faz monomorphization: gera uma versão especializada para cada tipo
concreto usado. Não há apagamento de tipo nem consulta em runtime. O custo é
mais código no binário; o ganho é zero de indireção na chamada.
</details>

<details>
<summary>2. Qual a diferença entre <code>impl Trait</code> no argumento e no retorno?</summary>

No argumento, é açúcar para um parâmetro genérico: o chamador escolhe o tipo
concreto e a monomorphization acontece. No retorno, é um tipo opaco: existe um
único tipo concreto, escondido do chamador. Por isso não dá para devolver tipos
diferentes em ramos diferentes com `impl Trait`.
</details>

<details>
<summary>3. Por que <code>Display</code> não pode ser derivado?</summary>

Porque não existe uma representação padrão para o usuário. `Debug` tem um
formato estrutural previsível; `Display` depende do domínio. O `derive` só gera
traits com implementação mecânica possível, como `Debug`, `Clone`, `PartialEq` e
`Default`.
</details>

<details>
<summary>4. O que é a orphan rule?</summary>

É a regra que exige que o trait ou o tipo seja do crate atual para permitir um
`impl`. Ela evita que dois crates implementem o mesmo trait para o mesmo tipo,
criando conflito. A saída é criar um tipo local (newtype) e implementar o trait
para ele.
</details>

<details>
<summary>5. Quando usar <code>Box&lt;dyn Trait&gt;</code> em vez de generics?</summary>

Quando a coleção precisa misturar tipos concretos diferentes, quando o tipo só é
conhecido em runtime, ou quando o tamanho do binário importa mais que a indireção.
Generics continuam preferíveis quando o tipo é escolhido na chamada e a
performance é crítica.
</details>

<details>
<summary>6. O que torna um trait dyn compatible?</summary>

Métodos com receiver (`&self` ou `&mut self`), sem parâmetros de tipo genéricos e
com tamanho de retorno conhecido. Funções sem `self` e constantes associadas
também impedem o `dyn`, a menos que recebam `where Self: Sized`. O compilador
moderno chama isso de dyn compatibility; o termo antigo era object safety.
</details>

<details>
<summary>7. Para que serve um associated type?</summary>

Para declarar um tipo que cada implementação fixa, como `type Item`. Diferente de
um parâmetro genérico, ele permite uma única implementação por tipo e expressa
"esta coleção tem um único tipo de item". É o que `Iterator` usa com `type Item`.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 6 e executei os exemplos;
- [ ] completei os cinco passos e o desafio do laboratório (opcional);
- [ ] escrevi uma função genérica com bound e expliquei a monomorphization;
- [ ] criei um trait com método default e sobrescrevi em um dos tipos;
- [ ] implementei `From` e usei o `Into` correspondente;
- [ ] provoquei e corrigi um `E0277` adicionando o bound;
- [ ] provoquei um `E0117` e resolvi com newtype;
- [ ] montei um `Vec<Box<dyn Trait>>` com dois tipos concretos;
- [ ] expliquei por que um método genérico impede `dyn`;
- [ ] `cargo fmt` foi executado e os avisos do `cargo clippy` foram avaliados.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `E0369: binary operation ... cannot be applied` | falta um bound como `PartialOrd` |
| `E0046: not all trait items implemented` | o `impl` não cobre todos os métodos obrigatórios |
| `E0277: the trait bound ... is not satisfied` | falta implementar o trait ou declarar o bound |
| `E0117: only traits defined in the current crate...` | orphan rule; use newtype |
| `E0038: ... is not dyn compatible` | método genérico ou retorno de `Self` impede `dyn` |
| `E0191: the value of the associated type ... must be specified` | escreva `dyn Trait<Item = ...>` |
| `E0220: associated type ... not found` | nome do associated type errado |
| `E0599: no method named ...` | método de impl condicional sem o bound necessário |

Se algum desses aparecer, volte à aula correspondente. Rode `rustc --explain
E0277` (ou o código do erro) para ver a explicação oficial. Note que o
compilador atual usa "dyn compatible" onde a documentação antiga dizia "object
safe".

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-basic-module-5"
    moduleName="Módulo 05: Traits e generics"
/>

## Próximo módulo

No [Módulo 06](../rust-module-6/index.md) o foco passa para **tratamento de
erros**: `panic!`, `Result`, o operador `?`, erros customizados e logging. O
`From` que você aprendeu aqui é exatamente o que permite ao `?` converter um erro
em outro automaticamente.

Até lá! 🦀
