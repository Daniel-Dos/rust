---
sidebar_position: 8
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 09

Você fechou o ciclo de qualidade: testa comportamento, documenta com exemplos
executáveis, padroniza formatação, analisa o código com `clippy` e verifica tudo
no CI. Esse é o mínimo esperado de um projeto Rust mantido por mais de uma
pessoa.

## O que você aprendeu

- Estruturar testes unitários em `#[cfg(test)] mod tests`.
- Usar `assert!`, `assert_eq!` e `assert_ne!` com mensagens úteis.
- Testar funções privadas sem quebrar encapsulamento.
- Criar testes de integração em `tests/`, com `common/mod.rs`.
- Rodar um target com `--test`, separar lentos com `#[ignore]`, ver saída com
  `--nocapture`.
- Escrever doc tests e usar `no_run`, `should_panic`, `compile_fail` e `text`.
- Montar builders, tabelas, fakes e testes que devolvem `Result`.
- Configurar `clippy` e `rustfmt`, inclusive com `[lints]` e MSRV.
- Medir cobertura com `cargo llvm-cov` e interpretar seus limites.
- Montar um pipeline de CI com `fmt`, `clippy` e `test`.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que o módulo de testes usa <code>#[cfg(test)]</code>?</summary>

Para ser compilado apenas sob `cargo test`. Assim os testes não entram no
binário de produção e não pagam custo em release.
</details>

<details>
<summary>2. Qual a diferença entre teste unitário e teste de integração?</summary>

O unitário fica dentro de `src/`, no mesmo crate, e pode acessar itens privados.
O de integração fica em `tests/`, é um crate separado e só enxerga a API
pública.
</details>

<details>
<summary>3. Por que helpers vão em <code>tests/common/mod.rs</code>?</summary>

Porque cada arquivo `.rs` diretamente em `tests/` vira um crate de teste. Um
subdiretório com `mod.rs` é importado por `mod common;` e não é executado como
suíte própria.
</details>

<details>
<summary>4. Quando usar <code>no_run</code> em um doc test?</summary>

Quando o exemplo precisa compilar mas não pode executar no ambiente de teste,
por depender de rede, arquivo, servidor ou entrada do usuário.
</details>

<details>
<summary>5. O que <code>compile_fail</code> protege?</summary>

Uma invariante: o exemplo deve continuar **não compilando**. Se a linguagem
passar a aceitar aquele código, o doc test falha e avisa que a garantia mudou.
</details>

<details>
<summary>6. Por que um teste pode devolver <code>Result</code>?</summary>

Para usar `?` e propagar falhas de setup sem `unwrap` espalhado. O teste falha
quando qualquer `?` devolve `Err`. Não combine com `#[should_panic]`.
</details>

<details>
<summary>7. O que <code>cargo clippy -- -D warnings</code> faz?</summary>

Trata todo aviso do `clippy` como erro. É o que permite usá-lo como portão de
CI: o comando falha em vez de apenas imprimir avisos.
</details>

<details>
<summary>8. Cobertura de 100% garante teste bom?</summary>

Não. Cobertura mede linhas executadas, não a qualidade das asserções. Um teste
sem verificação pode cobrir a linha e não detectar bug.
</details>

<details>
<summary>9. O que <code>--fail-under-lines</code> faz?</summary>

Faz o `cargo llvm-cov` sair com status de erro quando a cobertura de linhas fica
abaixo do percentual informado. Serve como portão, com um limite calibrado para
o projeto.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 6 e rodei os exemplos localmente;
- [ ] completei os passos e o desafio do laboratório (opcional);
- [ ] há testes unitários cobrindo regra de negócio e casos de erro;
- [ ] há testes de integração usando só a API pública;
- [ ] há doc tests nos itens públicos principais;
- [ ] `cargo fmt --check` passa;
- [ ] `cargo clippy -- -D warnings` passa;
- [ ] o CI roda os portões em cada pull request;
- [ ] cobertura é usada como sinal, não como meta cega.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `E0603` em teste de integração | item privado; teste como unitário ou exponha |
| `doesn't implement Debug` | derive `Debug` no tipo comparado |
| `can't compare` | derive `PartialEq` |
| `mismatched types` em doc test com `?` | declare `main() -> Result` |
| `running 0 tests` em `common` | mova para `tests/common/mod.rs` |
| falha intermitente | estado compartilhado ou ordem; isole o teste |
| pipeline vermelho por formatação | rode `cargo fmt` antes do commit |

`rustc --explain E0603` e `cargo clippy --explain <lint>` mostram a explicação
oficial quando a mensagem não bastar.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-basic-module-9"
    moduleName="Módulo 09: Testes e qualidade de código"
/>

## Próximo módulo

No [Módulo 10](../rust-module-10/index.md) o foco passa para **web, async e
deploy**. O serviço HTTP que você vai construir herda tudo daqui: biblioteca
separada do binário, testes de integração e pipeline de CI.

Até lá! 🦀
