---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 02

Você começou com o `armazem` funcional do Módulo 01 — um único `Mutex` em volta
de um `BTreeMap` — e terminou com um store particionado em shards, métricas
atômicas, um ator de importação com fila limitada, CLI preservando o contrato e
uma suíte de testes que combina invariantes, `loom` e estresse.

## O que você aprendeu

- **Atomicidade não é visibilidade.** `AtomicUsize` protege a própria variável;
  publicar dados ao redor exige um par `Release`/`Acquire` ou um tipo como
  `Mutex`/`OnceLock`. Data race é UB; corrida lógica é contrato.
- **`Relaxed` é uma decisão, não preguiça.** Contadores independentes podem usar
  `fetch_add(Relaxed)` sem perder incrementos. O snapshot entre contadores não
  é atômico entre si, e isso é documentado.
- **CAS tem custo e contrato.** `compare_exchange_weak` vive em laço; a ordem de
  sucesso publica e a de falha observa. ABA se resolve com geração/versão junto
  ao valor, e tagged pointers de verdade ficam para `unsafe`.
- **Spinlock é didático.** O guard com `Drop`, `UnsafeCell` e
  `Acquire`/`Release` mostra o contrato de exclusão; produção usa `Mutex` ou
  structures com bloqueio por parking quando a seção não é minúscula.
- **Fila limitada é política.** `sync_channel` bloqueia, `ArrayQueue::push`
  recusa, `flume` atende MPMC e `arc_swap` publica snapshots — cada crate resolve
  um padrão de acesso diferente. Lock-free é progresso do sistema, não
  atomicidade de operações de negócio.
- **Sharding reduz disputa do lock.** Hash estável, um `Mutex` por shard e
  `listar` sem snapshot global; contenção de cache e false sharing entram como
  hipótese a medir, não como bônus automático.
- **Ator é dono da fila e do ritmo.** Fila limitada com confirmação por item,
  `importar` bloqueante, `tentar_importar` com `Sobrecarga`, `encerrar` que drena
  e `Drop` que não deixa thread pendurada. Estado confirmado mora fora do worker
  para sobreviver a um panic supervisionado.
- **Teste concorrente precisa de invariante.** `Barrier` + contagem final +
  ordem de `listar` cobrem o store real; `loom::model` explora entrelaçamentos
  de um algoritmo pequeno, mas só vê tipos do `loom` e não modela todo o
  `Relaxed`.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que dois contadores de métricas podem usar <code>Ordering::Relaxed</code>, mas uma flag que publica um <code>Vec</code> não pode?</summary>

Porque cada contador só depende de si mesmo: `fetch_add(Relaxed)` garante que
nenhum incremento é perdido e que o valor final é coerente. A flag, porém,
precisa ordenar a escrita do `Vec` não atômico antes da escrita da flag; com
`Relaxed` dos dois lados não há `happens-before` e o leitor pode ver a flag
ligada e dados antigos. A solução é `store(Release)` depois de escrever os dados
e `load(Acquire)` antes de lê-los (ou usar um `Mutex`/`OnceLock`).

</details>

<details>
<summary>2. Qual a diferença entre <code>compare_exchange_weak</code> e <code>compare_exchange</code>, e por que a versão weak precisa de laço?</summary>

`compare_exchange_weak` pode falhar espontaneamente mesmo quando o valor ainda
é igual ao esperado; isso permite implementações mais baratas em arquiteturas
como LL/SC. Por isso a chamada precisa estar dentro de um laço que tenta de
novo. A versão `strong` só falha se o valor realmente mudou, ao custo de poder
gerar um laço interno em plataformas sem CAS nativo. Em retry, use `weak`; em
tentativa única, `strong`.

</details>

<details>
<summary>3. O que é o problema ABA e como o exemplo de <code>AtomicU64</code> o evita?</summary>

Em ABA, uma thread lê `A`, outra troca `A` por `B` e depois volta para `A`, e o
primeiro CAS conclui que nada mudou. No exemplo, o `AtomicU64` empacota versão
nos bits altos e índice nos baixos; cada troca incrementa a versão, então o
valor nunca volta a ser bit a bit igual. Um CAS que comparava só o índice
aceitaria a troca antiga; comparando versão + índice, ele falha e relê.

</details>

<details>
<summary>4. Por que o ator de importação do laboratório usa <code>sync_channel</code> em vez de <code>ArrayQueue</code>?</summary>

Porque o ator tem um único consumidor e já serializa o processamento; não há
ganho em uma fila lock-free. O `sync_channel` da std oferece a política que
queremos: `send` bloqueia na fila cheia, `try_send` devolve `Full` para virar
`Sobrecarga`, fechar os `Sender` sinaliza o fim e `join` garante o dreno. A
`ArrayQueue` seria útil com vários produtores que não podem bloquear ou se
precisássemos de MPMC sem bloqueio.

</details>

<details>
<summary>5. Por que o teste de estresse não substitui o <code>loom</code>, e por que o <code>loom</code> não substitui o estresse?</summary>

O estresse executa o código real com `std` sob paralelismo, mas depende do
escalonador: um raro entrelaçamento pode nunca aparecer. O `loom` explora
sistematicamente entrelaçamentos de um modelo pequeno, porém só intercepta seus
próprios tipos, não modela todo o `Relaxed` e sofre explosão combinatória. Um
cobre integração e corrupção no código real; o outro cobre o algoritmo atômico
sob ordens difíceis. Os dois juntos (mais contrato e revisão) é que dão
confiança.

</details>

## Próximos passos

O `armazem` agora tem concorrência de baixo nível no store e um ator de
importação com backpressure. O próximo módulo entra na mecânica de `async`:
[Internals de `async` — `Future`, `Pin`, runtime e reactor](../rust-module-3/index.md),
construindo um executor mínimo, um reactor `mio` e um servidor TCP. Consulte a
[estrutura da trilha](../estrutura.md), a [ementa completa](../conteudo.md) e o
repositório de códigos
[`lets-rust-codigo/avancado/mod20`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod20).

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-advanced-module-2"
    moduleName="Módulo 02: Concorrência avançada — memória, lock-free e atores"
/>

## O que vem depois

O [Módulo 03](../rust-module-3/index.md) troca o runtime do Tokio por um
executor e um reactor próprios, mantendo o `armazem` como projeto condutor. A
trilha avançada tem 10 módulos; o projeto final integra todos os estágios no
`armazem` completo.

Até a próxima!
