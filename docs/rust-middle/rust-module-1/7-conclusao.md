---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 01

Você saiu do básico com `async` e chegou aqui ao modelo que está por baixo
dele: threads, canais, locks e atomics da `std`. Daqui para frente, runtime
e pool nenhum vão te surpreender, você já viu o que eles escondem.

## O que você aprendeu

- Criar threads com `thread::spawn`, esperar com `join()` e tratar o panic
  de uma thread como `Err` do `join`.
- Emprestar dados locais com `thread::scope` (join automático no fim do
  bloco) em vez de clonar ou mover à força, E0373/E0597 são a recusa do
  compilador a empréstimos que sobrevivem ao dono.
- Comunicar por `mpsc`: um `Receiver`, vários `Sender` clonados, desconexão
  como sinal de fim; e limitar a fila com `sync_channel` para aplicar
  backpressure em vez de empilhar na memória.
- Montar pool multi-worker sobre `Arc<Mutex<Receiver>>` com o lock restrito
  ao `recv()`, guard curto, processamento fora do lock.
- Proteger estado com `Arc<Mutex<T>>` (um por vez) ou `Arc<RwLock<T>>`
  (leitores em paralelo, escritor exclusivo), e decidir o que fazer com
  poisoning em vez de `unwrap()` por reflexo.
- Contar progresso e coordenar parada com atomics: `fetch_add` para
  contadores; `Relaxed` quando o número é independente, par
  `Release`/`Acquire` (ou `SeqCst`) quando o atomic publica um dado.
- Ler um E0277 até o culpado, `Rc`, `RefCell` e `MutexGuard` não cruzam
  threads, e corrigir trocando o par de tipos (`Arc`, `Mutex`/`RwLock`),
  nunca com `unsafe impl Send`.
- Reconhecer a amostra de `rayon` para paralelismo de dados sobre coleções,
  sem depender dela para concluir o módulo.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Qual a diferença prática entre `move` e `thread::scope`?</summary>

`move` entrega a posse à thread, ela pode viver além do escopo atual, porque
`spawn` exige `'static`. `thread::scope` garante join de todas as threads
antes de retornar, então o compilador aceita **empréstimo** de dados locais:
você continua dono do dado quando o bloco acaba.
</details>

<details>
<summary>2. Uma thread entrou em panic. O que o programa da <code>main</code> vê?</summary>

O `join()` devolve `Err` com o payload do panic, e o panic hook padrão
imprime a mensagem no `stderr`. A `main` não cai sozinha; quem chama decide
(logar, repetir, propagar com `unwrap`, responder erro).
</details>

<details>
<summary>3. Por que <code>sync_channel(2)</code> e não <code>channel()</code> num pool?</summary>

`channel()` é ilimitado: produtor rápido empilha itens na heap sem limite se
os workers atrasarem. Com limite, o `send` bloqueia quando a fila enche,
backpressure: o produtor passa a andar no ritmo do pool.
</details>

<details>
<summary>4. O programa trava depois de imprimir tudo, sem erro. Suspeita principal?</summary>

Um `Sender` nunca dropado (original ou clone). O `for`/`recv` do consumidor
só termina quando **todos** os `Sender` caem; falta um `drop` e a fila nunca
fecha.
</details>

<details>
<summary>5. Quando <code>RwLock</code> ganha do <code>Mutex</code>?</summary>

Quando leituras dominam **e** são longas o bastante para competir: vários
leitores simultâneos, um escritor exclusivo. Escrita dominante ou leitura
trivial pede `Mutex`, e a prioridade leitor/escritor do `RwLock` varia por
SO, então meça antes de trocar.
</details>

<details>
<summary>6. Um <code>lock()</code> devolveu <code>Err</code> de poisoning. E agora?</summary>

Decida conscientemente: `unwrap()` propaga o panic (cascata defensável) ou
recupere com `into_inner()`, você recebe o guard mesmo assim, inspecione
ou restaure o invariante e chame `lock.clear_poison()` (no `Mutex`, com o
guard ainda vivo) só se o dado estiver consistente de novo. Recuperar sem
restaurar é esconder o bug.
</details>

<details>
<summary>7. Por que o contador pode usar <code>Relaxed</code> e a flag que libera um buffer, não?</summary>

O contador não publica nenhuma outra memória, ele é só um número, lido de
novo depois do join. A flag do buffer **significa** "o dado está pronto": com
`Relaxed`, outra thread pode ver a flag e ainda ler o dado velho. O par
`Release` (escrita) / `Acquire` (leitura) publica a escrita junto com o sinal.
</details>

<details>
<summary>8. O E0277 diz <code>RefCell&lt;i32&gt; cannot be shared...</code>. Qual trait falta e qual é a troca?</summary>

Falta `Sync` (vários `&RefCell` em threads ao mesmo tempo). Dentro de uma
thread o `RefCell` continua válido; compartilhando entre threads, o par é
`Arc<Mutex<_>>` ou `Arc<RwLock<_>>`, o próprio compilador sugere `RwLock`.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e rodei os snippets interativos das aulas e o inicial do laboratório;
- [ ] entendi por que E0373 pede `move` num caso e `thread::scope` noutro;
- [ ] sei fechar uma fila: todos os `Sender` com `drop`, consumidores
  saindo pelo `Err` do `recv`;
- [ ] montei (ou li com atenção) o pool com `Arc<Mutex<Receiver>>` sem
  segurar o guard no processamento;
- [ ] sei quando `RwLock` compensa, e quando é `Mutex` e pronto;
- [ ] decido poisoning conscientemente, sem `unwrap()` automático;
- [ ] escolho `Ordering` pelo que o atomic publica, não por hábito;
- [ ] completei o laboratório `importador-produtos` (opcional) com a saída
  exata nas múltiplas execuções.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| E0373 em `spawn` | `'static` exigido: `move` ou `thread::scope` |
| E0597 | empréstimo querendo sobreviver ao dono |
| `sending on a closed channel` | receptor caiu; trate o `SendError` |
| trava silenciosa no fim | `Sender` esquecido sem `drop` |
| E0277 `Rc`/`RefCell`/`MutexGuard` | troque o par de tipos; guard se pega na thread que o usa |
| deadlock com canal cheio | produtor e consumidor na mesma thread, ou guard segurado em I/O |
| flag `true`, dado velho | `Relaxed` onde precisava `Release`/`Acquire` |

`rustc --explain E0277` mostra a explicação oficial quando a mensagem não
bastar.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo
em PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-middle-module-1"
    moduleName="Módulo 01: Threads e sincronização"
/>

## O que vem depois

O [Módulo 02: Async e Tokio avançados](../rust-module-2/index.md) já está
disponível: runtime, tasks, cancelamento, timeouts/retries/backoff, canais do
Tokio e futures `!Send`, sempre evoluindo o `catalogo-api`. Os módulos seguintes
aparecem na sidebar assim que forem publicados. Enquanto isso, revise a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md), e aplique o pool de
workers ao `catalogo-api` do Módulo 10 do básico.

Até a próxima! 🦀
