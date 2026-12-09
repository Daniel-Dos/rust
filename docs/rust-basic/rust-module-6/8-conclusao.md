---
sidebar_position: 8
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 06

Parabéns! Você concluiu o módulo que tira o Rust do modo "funciona no caminho
feliz" e coloca falha, contexto e observabilidade no tipo. A partir daqui,
`Result` deixa de ser um detalhe e passa a fazer parte do desenho de cada API.

## O que você aprendeu

- Diferenciar `panic!`, `Result` e `Option` pelo tipo de falha.
- Usar `unwrap`, `expect` e `unwrap_or` com critério.
- Propagar erros com `?` e entender a conversão via `From`.
- Usar `?` em `Option` e devolver `Result` no `main`.
- Criar enums de erro com `Display`, `Error` e `source`.
- Implementar `From` para eliminar `map_err` repetido.
- Gerar o mesmo contrato com `thiserror`.
- Adicionar contexto de aplicação com `anyhow`.
- Registrar eventos estruturados com `tracing` e esconder segredos.
- Separar erro de domínio, aplicação e borda HTTP.
- Escolher entre erro tipado, `Box<dyn Error>` e erro opaco.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Quando usar <code>panic!</code> em vez de <code>Result</code>?</summary>

Quando a falha indica um bug ou uma invariante quebrada, e continuar seria pior
do que parar. Entrada de usuário, arquivo ausente e falha de rede são esperadas
e devem virar `Result`, porque o chamador pode tratar.
</details>

<details>
<summary>2. Qual a diferença entre <code>Option</code> e <code>Result</code>?</summary>

`Option<T>` representa ausência de valor, sem motivo. `Result<T, E>` representa
sucesso ou falha com um motivo tipado. Use `Option` quando "não existe" é uma
resposta normal; use `Result` quando há uma falha que o chamador precisa
entender.
</details>

<details>
<summary>3. O que o <code>?</code> faz com o erro?</summary>

No braço `Err`, o `?` retorna cedo da função, aplicando `From::from` ao erro para
convertê-lo no tipo do retorno. No braço `Ok`, ele extrai o valor e a execução
continua.
</details>

<details>
<summary>4. Por que implementar <code>From</code> para o erro de domínio?</summary>

Porque o `?` usa `From` para converter automaticamente o erro da expressão no
erro do retorno. Com o `impl`, você evita `map_err` em cada chamada e mantém o
caminho feliz linear.
</details>

<details>
<summary>5. Quando usar <code>thiserror</code> e quando usar <code>anyhow</code>?</summary>

`thiserror` para bibliotecas e núcleo de domínio, onde o chamador precisa
distinguir variantes. `anyhow` para aplicações, CLI e handlers, onde o objetivo
é adicionar contexto e registrar o erro, não tratá-lo por variante.
</details>

<details>
<summary>6. O que <code>source</code> preserva?</summary>

A causa original do erro. Em vez de copiar a mensagem, o erro de alto nível
guarda o erro de baixo nível e o devolve em `source`. Ferramentas de log e
`anyhow` percorrem essa cadeia para mostrar todas as causas.
</details>

<details>
<summary>7. Por que registrar campos em vez de concatenar texto no log?</summary>

Campos estruturados podem ser filtrados e agregados por ferramentas. Texto
concatenado exige expressão regular e quebra quando a mensagem muda. `tracing`
com `info!(usuario, "login aceito")` mantém o campo `usuario` separado.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 6 e executei os exemplos std;
- [ ] completei os passos e o desafio do laboratório (opcional);
- [ ] usei `?` em uma função com erro tipado;
- [ ] implementei `Display`, `Error` e `From` em um enum próprio;
- [ ] reproduzi o mesmo enum com `thiserror`;
- [ ] adicionei contexto com `anyhow` no `main`;
- [ ] registrei um evento com `tracing` sem vazar segredo;
- [ ] expliquei a diferença entre erro de domínio e erro de borda;
- [ ] `cargo fmt` foi executado e os avisos do `clippy` foram avaliados.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `E0277: the ? operator can only be used...` | o retorno da função precisa ser `Result` ou `Option` |
| `E0277: the trait bound ... is not satisfied` | falta `From` ou o erro não implementa `Display`/`Error`/`Debug` |
| `E0308: expected Result, found ()` | falta `Ok(())` no fim ou o retorno está errado |
| `unused Result that must be used` | trate ou propague o `Result` |
| `E0277: ... doesn't implement Debug` | o erro do `main` precisa de `Debug` |
| `E0599: no method named context` | falta o import de `anyhow::Context` |
| `E0432: unresolved import` | a crate não está nas dependências do `Cargo.toml` |
| Nenhum log aparece | o subscriber não foi inicializado |

Se algum desses aparecer, volte à aula correspondente. Rode `rustc --explain
E0277` (ou o código do erro) para ver a explicação oficial.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-basic-module-6"
    moduleName="Módulo 06: Tratamento de erros"
/>

## Próximo módulo

No [Módulo 07](../rust-module-7/index.md) o foco passa para **coleções e
iteradores**: processar dados com closures, adaptadores e `collect`. O `Result`
que você aprendeu aqui volta no `collect::<Result<Vec<_>, _>>()` e na validação
de pipelines.

Até lá! 🦀
