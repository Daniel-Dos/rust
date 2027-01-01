---
sidebar_position: 2
sidebar_label: 2. Atomics, CAS e spinlock
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Atomics, CAS, ABA e spinlock

## Objetivo

- escolher entre `fetch_*`, `swap` e compare-and-swap conforme a atualização;
- escrever um laço CAS correto com `compare_exchange_weak`;
- reconhecer o problema ABA e a solução de versão junto ao índice;
- implementar um spinlock mínimo e explicar por que ele raramente é a escolha
  de produção;
- ligar essas ferramentas ao contrato do `armazem`.

<LessonFigure
    name="seguranca"
    alt="Ferris segurando um cadeado com uma chave, representando o contrato de exclusão mútua de um spinlock."
    caption="Um spinlock é um contrato de ownership: o guard existe para que ninguém esqueça de liberar."
    size="small"
    align="right"
/>

Um contador com `fetch_add` resolve atualizações aditivas. Mas nem toda
mudança é “some 1”: às vezes o novo valor depende do valor atual (`limite - uso`,
próximo índice livre, troca de ponteiro na cabeça de uma fila). Para isso
existe **compare-and-swap** (CAS): “se o valor ainda for `atual`, troque por
`novo`; caso contrário, diga qual é o valor agora”. O laço que repete a
tentativa é o coração de quase toda estrutura lock-free.

## Atomics sem CAS: `fetch_*`

Os tipos `AtomicBool`, `AtomicUsize`, `AtomicU64` e companhia são a base. As
operações mais simples são:

| Operação | Uso típico |
| --- | --- |
| `load` / `store` | ler/escrever um valor sem atualização dependente do anterior |
| `swap` | trocar o valor devolvendo o anterior |
| `fetch_add` / `fetch_sub` | contador, saldo, índice circular |
| `fetch_max` / `fetch_min` | acompanhar o maior/menor valor observado |
| `fetch_or` / `fetch_and` | flags e máscaras de bits |
| `try_update` | CAS encapsulado com closure que devolve `Some(novo)` ou `None` |

No Rust 1.100, o antigo `fetch_update` aparece como `try_update`; o compilador
marca `fetch_update` como método deprecated. Em ambos, a closure recebe o valor
atual e devolve `Some(novo_valor)` para tentar gravar ou `None` para desistir
sem modificar. O método repete o CAS internamente até conseguir ou até a
closure recusar.

## CAS na mão

`compare_exchange_weak(atual, novo, sucesso, falha)` tenta gravar `novo` apenas
se o valor for `atual`. Em sucesso devolve `Ok(anterior)`; em falha devolve
`Err(valor_observado)`, que normalmente alimenta a próxima iteração. A versão
`weak` pode falhar espontaneamente mesmo com o valor igual, por isso **precisa**
estar dentro de um laço. A versão `strong` só falha quando o valor realmente
mudou; em arquiteturas que não têm CAS nativo para o tipo, ela pode ser mais
custosa. Na prática: `weak` em laço, `strong` quando há uma única tentativa.

O exemplo abaixo soma 4.000 com `try_update` e depois faz uma única troca com
`compare_exchange_weak`:

<InteractiveCodeSnippet
    src="code/mod20/cas-contador.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
total=4000
cas=15
```

Repare em dois detalhes de ordem: no incremento de contador, `Relaxed` basta
porque só o próprio contador precisa ser coerente; no CAS manual que publica a
nova posse do valor, o sucesso usa `AcqRel` e a falha usa `Acquire`. As ordens
seguem o que a operação faz: publicar a escrita (sucesso) e enxergar o valor
que outra thread publicou (falha).

## O problema ABA

Um CAS só compara o valor atual com o esperado. Se uma thread lê `A`, outra
thread troca `A` por `B` e depois de volta para `A`, o primeiro CAS vê `A`,
conclui que nada mudou e grava, mas o estado intermediário importou. Em uma
lista ou pilha lock-free, o nó `A` pode ter sido removido e realocado para outro
lugar enquanto o ponteiro continua com o mesmo endereço.

O entrelaçamento abaixo mostra o problema passo a passo:

| Passo | Thread 1 | Thread 2 | Estado (versão, topo) |
| --- | --- | --- | --- |
| 1 | lê topo = `A` | | `(versão 0, A)` |
| 2 | | remove `A`, empurra `B` | `(versão 1, B)` |
| 3 | | remove `B`, empurra um novo `A` | `(versão 2, A)` |
| 4 | CAS esperando só `A` | | vê `A` e vence, escondendo as trocas 2 e 3 |

Com versão junto ao índice, o CAS do passo 4 espera `(0, A)` e encontra
`(2, A)`: a troca falha e o laço recomeça com o estado novo.

Uma solução sem `unsafe` é empacotar **versão + índice** em um inteiro largo:
cada CAS tenta trocar o par; se o índice voltar ao valor antigo, a versão já
avançou e o CAS falha. O exemplo usa `u32` de versão nos bits altos e `u32` de
índice nos bits baixos de um `AtomicU64`:

<InteractiveCodeSnippet
    src="code/mod20/tagged-aba.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
troca 1: versao=1 indice_anterior=0
troca 2: versao=2 indice_anterior=7
troca 3: versao=3 indice_anterior=3
final: versao=3 indice=9
```

Tagged pointers de verdade aproveitam bits livres do alinhamento de um
ponteiro (`*mut T`) e são construídos com `unsafe`; aqui o índice já ocupa os
bits baixos, então a versão mora nos altos. A técnica é a mesma: o CAS precisa
comparar **identidade lógica + geração**, não só o identificador. O tratamento
completo de ponteiros e `unsafe` fica para o Módulo 06.

## Spinlock mínimo

Um spinlock usa um `AtomicBool` como “ocupado” e um `UnsafeCell<T>` para o dado
que precisa de exclusão. `UnsafeCell<T>` é o wrapper que desliga a garantia de
que `&T` aponta para memória imutável: `get()` devolve `*mut T` a partir de
`&self`, e por isso o tipo não é `Sync`. Usá-lo entre threads só é válido
quando outro mecanismo (aqui o `AtomicBool`) garante que só quem tem o guard
acessa o interior. Nesta aula o `unsafe` aparece só para mostrar o contrato do
lock; o Módulo 06 destrincha `UnsafeCell`, aliasing e `unsafe impl Sync`.

```rust showLineNumbers
use std::cell::UnsafeCell;
use std::sync::atomic::AtomicBool;

struct SpinLock<T> {
    ocupado: AtomicBool,
    valor: UnsafeCell<T>,
}

// SAFETY: o CAS do lock garante acesso exclusivo a `valor`.
unsafe impl<T: Send> Sync for SpinLock<T> {}
```

<InteractiveCodeSnippet
    src="code/mod20/spinlock.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
total=2000
```

O contrato aparece em três pontos:

1. `lock` tenta `compare_exchange_weak(false, true, Acquire, Relaxed)` e fica em
   `spin_loop()` enquanto o lock está ocupado. O `Acquire` do sucesso
   sincroniza com o `Release` de quem liberou; o `Relaxed` da falha é aceitável
   porque o próximo CAS de sucesso fará a aquisição.
2. `SpinGuard` implementa `Deref`/`DerefMut` com `unsafe` interno. A segurança
   depende de o guard ser único: ele não pode ser clonado nem construído fora
   de `lock`.
3. `Drop` grava `false` com `Release`. Se o guard for esquecido com
   `std::mem::forget`, o lock fica preso para sempre; é por isso que o guard
   vive no escopo e o tipo não expõe o `AtomicBool`.

É didático, mas quase nunca é a escolha de produção. Um spinlock desperdiça
CPU quando a seção crítica é longa, quando há mais threads do que núcleos ou
quando quem está segurando o lock foi desescalonado pelo sistema operacional.
O `std::sync::Mutex` usa bloqueio por parking em boa parte das plataformas e
cede a CPU para outra thread em vez de girar. Use spinlock só quando a seção é
muito curta, a contenção é baixa e o perfil medido justificar; no resto, use
`Mutex` ou uma fila/ator.

## No `armazem`: quando o CAS aparece (e quando não)

O laboratório não troca `Mutex` por spinlock. O `ArmazemSharded` usa um `Mutex`
por shard, e as métricas usam `fetch_add(Relaxed)`. Essa é uma decisão de
projeto, não falta de assunto:

- o dado protegido por shard é um `BTreeMap`; um spinlock em volta de um mapa
  grande gasta CPU sem melhorar a operação;
- os contadores são aditivos, então `fetch_add` já resolve sem laço CAS;
- o contrato público `Armazem` continua o mesmo; adicionar variantes
  `Configuracao(String)` e `Sobrecarga` a `ErroArmazem` é compatível porque o
  enum já é `#[non_exhaustive]` desde o Módulo 01.

CAS entra no `armazem` quando uma futura estrutura lock-free precisar mudar um
ponteiro ou índice de forma condicional, por exemplo, a cabeça de uma fila de
importação sem canal ou um freelist de buffers. Nesse momento o teste de ABA e
o modelo com `loom` da Aula 5 passam a ser obrigatórios, não opcionais.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| usar `compare_exchange_weak` uma vez | falha espúria transforma sucesso em erro | sempre repetir em laço |
| CAS com `Relaxed` ao publicar estado | outras threads podem ver dados incompletos | sucesso `AcqRel`/`Release`, falha `Acquire` quando há leitura de publicação |
| esquecer `Drop` do guard ou liberar com `Relaxed` | lock preso ou escrita não visível | guard com `Drop` e `Release` no unlock |
| segurar spinlock durante I/O, sleep ou lock de outro tipo | desperdício de CPU e risco de deadlock/prioridade | seção curta; prefira `Mutex` ou ator |
| comparar só ponteiro/índice em CAS | ABA silencioso | versão junto ao valor (tagged) e testes de modelo |
| usar `unsafe impl Sync` sem um contrato de exclusão | UB | encapsular `unsafe` e documentar o invariante |

## Resumo

- `fetch_*` cobre operações independentes; CAS cobre atualizações que dependem
  do valor atual.
- `compare_exchange_weak` exige laço e ordens coerentes com o que é publicado.
- ABA se resolve comparando versão + valor; ponteiros marcados de verdade ficam
  para o módulo de `unsafe`.
- Spinlock é um contrato de guard + `UnsafeCell`, útil para entender locks e
  perigoso como escolha padrão.
- O `armazem` usa sharding com `Mutex` e contadores `fetch_add(Relaxed)`; CAS
  entra quando houver uma estrutura lock-free que realmente precise dele.

<LessonComplete
    moduleId="rust-advanced-module-2"
    lessonId="2-atomics-cas-aba-spinlock"
/>

Sabendo atualizar um valor atômico, a próxima pergunta é como enfileirar
trabalho com limite e backpressure: [Estruturas lock-free e filas limitadas](./3-lock-free-filas-limitadas.md).
