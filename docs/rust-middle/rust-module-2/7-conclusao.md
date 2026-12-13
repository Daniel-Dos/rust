---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 02

Você começou o módulo sabendo escrever `async`/`await`; termina sabendo
**operar** um serviço assíncrono: escolher runtime, cancelar sem corromper
estado, repetir com critério, coordenar tasks e reconhecer o que pode ou não
cruzar threads.

## O que você aprendeu

- `multi_thread` usa vários workers e permite paralelismo; `current_thread` usa
  um e facilita determinismo e testes.
- `tokio::spawn` cria tasks `Send + 'static` que continuam rodando mesmo sem o
  `JoinHandle`; `JoinSet` agrupa tasks dinâmicas, entrega na ordem de conclusão
  e aborta o que sobrar ao ser descartado.
- `spawn_blocking` tira I/O síncrono e CPU da pool async.
- Cancelamento é cooperativo: `abort` e `select!` interrompem no próximo ponto de
  suspensão. Operações cancel-safe não perdem dados; as demais exigem `&mut
  future` ou isolamento da parte crítica.
- `timeout` por tentativa, retry com limite, backoff exponencial com teto e
  jitter; retry só para falha transitória e operação idempotente.
- `mpsc` limitado aplica backpressure; `watch` guarda o último estado; `Notify`
  sinaliza sem valor; `Semaphore` limita concorrência com permit RAII.
- Um future só é `Send` se tudo que vive entre `await`s for `Send`;
  `MutexGuard` do `std` é o caso clássico, e `LocalSet`/`spawn_local` resolvem
  futures `!Send` na thread atual.
- `Runtime::new`/`Builder` + `block_on` ligam o Tokio em código síncrono; nunca
  aninhe runtimes.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Quando <code>current_thread</code> é a escolha certa?</summary>

Para CLIs, testes e cargas leves, quando você quer menos custo e saída mais
determinística. Ele ainda permite concorrência (tasks cedem no `await`), mas não
paralelismo: uma task avança por vez. Para CPU com I/O e servidores, o
`multi_thread` aproveita os núcleos.
</details>

<details>
<summary>2. Qual a diferença entre dropar um <code>JoinHandle</code> e dropar um <code>JoinSet</code>?</summary>

Dropar o `JoinHandle` deixa a task rodando (*detached*). Dropar o `JoinSet`
**aborta** as tasks que ainda estão nele. Se você precisa do resultado, drene com
`join_next().await` até `None` antes de descartar.
</details>

<details>
<summary>3. Por que <code>std::fs::read_to_string</code> dentro de um handler async é problema?</summary>

Porque ele bloqueia a thread do worker até terminar; o worker não polla outras
tasks. Use `tokio::fs` (versão async) ou `spawn_blocking` para I/O síncrono e CPU.
</details>

<details>
<summary>4. O que <code>abort()</code> garante?</summary>

Garante apenas o pedido de cancelamento. A task para no próximo ponto de
suspensão; um trecho síncrono longo termina antes. O `await` no handle devolve
`Err` com `is_cancelled()` verdadeiro, ou `Ok` se ela já tinha concluído.
</details>

<details>
<summary>5. Por que <code>select!</code> exige cuidado com operações não cancel-safe?</summary>

Os branches perdedores são dropados no meio. `read_exact` e `write_all`, por
exemplo, podem ter feito parte do trabalho; cancelar perde ou corrompe dados.
Mantenha o future em uma variável e passe `&mut future` (retoma em vez de
reiniciar) ou isole a parte crítica.
</details>

<details>
<summary>6. Timeout por tentativa ou um timeout único para o retry inteiro?</summary>

Quase sempre por tentativa, com um limite de tentativas. Um prazo único curto
corta tentativas legítimas; um prazo único longo faz o usuário esperar a soma dos
timeouts. O `timeout` devolve `Ok(Ok)`, `Ok(Err)` e `Err`: trate os três.
</details>

<details>
<summary>7. <code>watch</code> ou <code>Notify</code> para pedir shutdown?</summary>

`watch` quando o valor importa e pode ser lido por quem chega depois (estado
“parar = true”, configuração, progresso). `Notify` quando basta acordar quem já
está esperando por um evento, sem valor. Para shutdown com vários workers,
`watch` é mais simples de distribuir.
</details>

<details>
<summary>8. O erro diz que o future não é <code>Send</code> por causa de um <code>MutexGuard</code>. O que fazer?</summary>

O guard do `std::sync::Mutex` está vivo em um `await`. Solte o guard antes
(copie o valor, feche o escopo), que é a opção preferível, ou troque para
`tokio::sync::Mutex`, cujo guard é `Send`. Não use `unsafe impl Send`.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e rodei todos os snippets interativos;
- [ ] sei escolher `multi_thread` ou `current_thread` e explicar o custo;
- [ ] uso `JoinSet` para tasks dinâmicas e sei que dropar aborta o restante;
- [ ] distingo cancelamento cooperativo de `kill` e conheço cancel-safety;
- [ ] faço retry com limite, backoff com teto e só em operação idempotente;
- [ ] escolho entre `mpsc`, `watch`, `Notify`, `Semaphore` e `broadcast` pela
      pergunta, não por hábito;
- [ ] identifico future `!Send` e sei quando `LocalSet` é a saída;
- [ ] completei o laboratório `importador-async` (opcional) com a saída exata
      em execuções repetidas.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `future cannot be sent between threads safely` | guard, `Rc` ou `RefCell` vivo no `await` |
| `Cannot start a runtime from within a runtime` | use `.await`, não `block_on` |
| `there is no reactor running` | falta runtime ou `enable_all()` |
| Programa pendurado no fim | `Sender` sem `drop` ou task não aguardada |
| `select!` escolhendo o branch errado | falta `biased;` para prioridade |
| Retry virando tempestade | limite, teto e jitter |

`rustc --explain E0277` continua útil quando o `Send` não estiver óbvio.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-middle-module-2"
    moduleName="Módulo 02: Async e Tokio avançados"
/>

## O que vem depois

O [Módulo 03: Macros](../rust-module-3/index.md) aprofunda `macro_rules!` e
proc-macros, sempre com o `catalogo-core` como projeto condutor. Os demais
módulos da trilha aparecem na sidebar assim que forem publicados. Enquanto isso,
revise a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).

Até a próxima! 🦀
