---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 03

Você começou com um `armazem` concorrente, mas ainda síncrono na borda, e
terminou com um runtime próprio: executor single-thread, reactor `mio` com
timers, `Pin`/`Unpin`, cancelamento via `Drop`, timeout determinístico e um
servidor TCP concorrente que encerra conexões ociosas no shutdown.

## O que você aprendeu

- **`Future` é uma máquina de estados preguiçosa.** Nada anda sem `poll`;
  `Pending` significa “guardei o waker e quero ser acordado quando houver
  progresso”. Pollar sem wake é possível, mas nunca pollar depois de `Ready`.
- **`Context` e `Waker` são a ponte entre executor e fontes de evento.** O
  waker é `Send + Sync`; a fila de IDs é compartilhada, os futures ficam na
  thread do executor; `Wake` com `Arc` é a implementação idiomática.
- **`Pin` impede mover um future depois que o polling começou.** Futures
  `async` podem ser auto-referenciais; `!Unpin` exige `Box::pin` ou `pin!`;
  combinadores seguros usam `Pin<Box<_>>` e `Unpin` sem `unsafe`.
- **Cancelar é dropar.** `Drop` limpa recursos, mas não desfaz efeitos já
  executados. Cancel-safety exige manter buffers/estado persistente fora do
  future cancelável.
- **`Selecionar` e `Timeout` cancelam o perdedor.** `Sleep` cancela o timer no
  `Drop`; `Timeout` tenta o future interno antes do relógio; `Sinal` verifica o
  flag antes de guardar o waker para não perder o shutdown.
- **Reactor traduz readiness e deadlines em wake.** `mio::Poll`, `Registry`,
  `Token`, `Interest`, `Events` e `mio::Waker` formam o I/O driver; timers
  vivem em um heap de deadlines; edge-triggered exige rechecagem após
  registrar o waker.
- **Tokio é a mesma ideia com mais política.** `current_thread`/`multi_thread`,
  work-stealing, I/O driver, time driver e blocking pool (`spawn_blocking`)
  resolvem escala e trabalho bloqueante; no `current_thread`, bloquear um
  worker para o runtime inteiro.
- **Teste determinístico não usa `sleep`.** Poll manual, `RelogioManual` e
  `Sinal` controlam exatamente quando cada evento acontece; o teste de conexão
  ociosa prova shutdown pelo `EOF`, não por espera.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. O que acontece se um future devolver <code>Pending</code> sem guardar o <code>Waker</code>?</summary>

Nada garante que o executor volte a pollar a tarefa. O contrato de `Future`
diz que, ao devolver `Pending`, o future deve ter registrado o waker (ou uma
fonte que o acorde) para ser chamado de novo quando houver progresso. Sem isso,
a tarefa pode ficar pendurada para sempre.

</details>

<details>
<summary>2. Por que <code>Pin&lt;&amp;mut T&gt;</code> não oferece <code>DerefMut</code> quando <code>T: !Unpin</code>?</summary>

Porque um `&mut T` livre permitiria `std::mem::swap` ou `std::mem::replace` e
moveria `T` depois de pinado, invalidando referências internas (como um future
`async` que guarda `&str` para o próprio `String`). O `Pin` só libera
`get_mut`/`DerefMut` quando o tipo promete `Unpin`.

</details>

<details>
<summary>3. Qual é a diferença entre uma operação cancel-safe e uma que não é?</summary>

Cancel-safe é aquela em que dropar o future entre dois `poll`s não perde dados
nem deixa estado inconsistente. Por exemplo, guardar o buffer parcial no
objeto leitor (fora do future) permite retomar do ponto onde parou; guardar o
buffer dentro do future faz os bytes já consumidos da fonte sumirem quando o
future é dropado.

</details>

<details>
<summary>4. Por que o reactor marca tokens prontos quando o evento chega sem waker registrado?</summary>

Porque o `mio` notifica em modo edge-triggered: o evento diz que a fonte mudou
de estado e pode não se repetir. Se o evento chegou antes de o future
registrar o waker, guardar o token em `prontos_io` e acordar o waker assim que
ele for registrado evita perder a readiness. O adaptador ainda recheca a
operação depois de registrar para cobrir a corrida inversa.

</details>

<details>
<summary>5. Por que o executor do laboratório é single-thread e como isso se compara ao Tokio?</summary>

O executor guarda os futures em `Rc<RefCell<HashMap<_, _>>>`, então não é
`Send` e tudo roda na thread do `block_on` — equivalente ao
`Builder::new_current_thread()` do Tokio. O `Waker` continua `Send + Sync`
para que sockets, timers e outras threads acordem a fila. Para múltiplos
workers com tasks `Send`, o Tokio oferece `multi_thread` com work-stealing e
`spawn_blocking` para trabalho bloqueante.

</details>

## Próximos passos

O `armazem` agora tem runtime assíncrono e um servidor TCP funcional com
protocolo textual temporário. O próximo módulo troca esse protocolo por um
[protocolo binário versionado](../conteudo.md): `GET`, `PUT`, `DELETE` e `SCAN`
com framing, partial read/write, timeouts e backpressure nos dois lados.
Consulte a [estrutura da trilha](../estrutura.md), a
[ementa completa](../conteudo.md) e o repositório de códigos
[`lets-rust-codigo/avancado/mod21`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod21).

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-advanced-module-3"
    moduleName="Módulo 03: Internals de async — Future, Pin, runtime e reactor"
/>

## O que vem depois

O Módulo 04 constrói o protocolo binário sobre TCP usando o runtime e o
servidor criados aqui. A trilha avançada tem 10 módulos; o projeto final
integra todos os estágios no `armazem` completo.

Até a próxima!
