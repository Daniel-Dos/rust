---
sidebar_position: 4
sidebar_label: Atomics e coordenação
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Atomics e coordenação

## Objetivo

Ao final desta aula, você será capaz de:

- contar progresso com `AtomicUsize::fetch_add` sem lock;
- usar um `AtomicBool` como flag de parada entre threads;
- explicar por que um `bool` comum não pode ser compartilhado;
- escolher `Ordering` pelo que a operação precisa publicar: nada
  (`Relaxed`), um dado junto (`Acquire`/`Release`/`AcqRel`) ou ordem total
  simples (`SeqCst`).

## O problema: um contador não precisa de fila

Um worker pool sabe quantos itens já processou? Um `Arc<Mutex<usize>>`
funciona, mas cada incremento vira fila de lock por um trabalho de um
nanossegundo. Para inteiros e booleanos existe a primitiva certa:
**atomics**: operações de leitura/escrita/incremento sobre um valor
primitivo que são indivisíveis entre threads, sem lock nenhum.

O primeiro obstáculo é descobrir por que o óbvio não compila:

```rust showLineNumbers
use std::thread;

fn main() {
    let mut parar = false;

    // ERRO de propósito: `bool` comum não pode ser lido por outra thread.
    let worker = thread::spawn(|| {
        while !parar {
            // espera o sinal da main
        }
    });

    parar = true;
    let _ = worker.join();
}
```

```text
error[E0373]: closure may outlive the current function, but it borrows `parar`, which is owned by the current function
  |
7 |     let worker = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `parar`
8 |     while !parar {
  |            ----- `parar` is borrowed here
  |
note: function requires argument type to outlive `'static`
```

E mesmo se o compilador deixasse passar, um `bool` comum lido/escrito por
duas threads sem sincronização é **data race**, no modelo de Rust, isso é
comportamento indefinido, não só um valor possivelmente velho. Em Java um
`volatile boolean` resolve a visibilidade; em Rust o equivalente é
`AtomicBool`. O `move` que a mensagem sugere só troca o problema: a closure
seria dona de uma cópia que a `main` não consegue mais sinalizar.

## Contador de progresso: `fetch_add`

`AtomicUsize::fetch_add(1, ordenação)` incrementa e devolve o valor
**anterior**, atomicamente, sem janela entre ler e escrever. Mil threads
incrementando em paralelo produzem o total exato, porque não existe o
"ler, somar, gravar" em três passos separados para outra thread pisar no
meio (o bug clássico do contador sem proteção).

## Flag de parada: `AtomicBool`

`store(true, ...)` sinaliza; `load(...)` pergunta; o worker confere a flag
**entre** itens (nunca no meio de um item, para não deixar trabalho pela
metade) e sai do loop. Com `thread::scope`, os atomics nem precisam de
`Arc`: basta emprestar `&AtomicUsize`, que é `Sync` por construção.

<InteractiveCodeSnippet
    src="code/mod11/atomics.rs"
    allowExecute={true}
    allowEdit={true} />

```text
processados: 40
itens após a parada: 0
```

O segundo cenário é determinístico de propósito: a flag já está `true`
quando os workers começam, então eles conferem, veem o sinal e não
processam nada. (Um exemplo com "a main sinaliza no meio" teria contagem
dependente do escalonador, inútil como saída de aula.)

## `Ordering`: a regra prática

Toda operação atômica pede um `Ordering`: em linguagem simples, ele decide
**o que mais fica visível junto** quando você lê ou escreve o atomic. Para
este módulo, três casos bastam:

| Seu caso | O que usar | Por quê, em uma frase |
| --- | --- | --- |
| Só um número independente (contador, estatística) | `Relaxed` | ninguém usa esse valor para liberar outro dado |
| O atomic sinaliza "pode usar o dado X" | escrita com `Release`, leitura com `Acquire` | o sinal publica o que foi escrito antes dele |
| Você não quer raciocinar sobre o par agora | `SeqCst` nos dois lados | default seguro; o custo extra é pequeno para flag e contador |

A regra em uma frase: **`Relaxed` só quando o atomic é um número solto. Se
ele *significa* outra coisa ("pode ler o buffer", "pode confiar no
estado"), use o par `Release`/`Acquire` ou `SeqCst`.**

O contador do exemplo é o caso `Relaxed` legítimo: o total não publica
nenhuma outra memória, e quem lê o contador depois do `join` já tem a
sincronização do `join`. Já uma flag que libera a leitura de um dado é o
caso que pede o par:

```rust showLineNumbers
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // (pronto, mensagem): a flag guarda a mensagem.
    let estado = Arc::new((AtomicBool::new(false), Mutex::new(String::new())));

    let produtor = Arc::clone(&estado);
    let escritor = thread::spawn(move || {
        *produtor.1.lock().unwrap() = "mensagem pronta".to_owned();
        // Release: tudo escrito antes (a mensagem) fica visível junto.
        produtor.0.store(true, Ordering::Release);
    });
    escritor.join().unwrap();

    if estado.0.load(Ordering::Acquire) {
        // Se a flag está true, a escrita anterior ao store Release
        // é garantidamente visível aqui.
        println!("{}", estado.1.lock().unwrap());
    }
}
```

```text
mensagem pronta
```

Neste exemplo o dado também está atrás de um `Mutex`, que já sincroniza;
o que o par mostra é a *forma* do sinal: escreve o dado, publica com
`Release`; lê com `Acquire` antes de tocar no dado. A regra que fica é a
da tabela: quando o atomic é o único aviso entre escrever um dado e ler
esse dado em outra thread, `Relaxed` não publica as escritas anteriores
junto com o sinal. Nessa hora, par `Release`/`Acquire` ou `SeqCst`.

:::info[Nuances que você não precisa dominar agora]
Existe ainda o `AcqRel` (`Acquire` e `Release` juntos), para operações que
leem e escrevem ao mesmo tempo, como um `fetch_add` que também sinaliza
algo. Como contador puro, `fetch_add` com `Relaxed` já basta. `SeqCst`
também impõe uma ordem total entre todas as operações `SeqCst`, o que o
torna um pouco mais caro em algumas arquiteturas; para contador e flag, a
diferença é irrelevante perto do custo de uma thread. O formalismo completo
está no Nomicon; aqui bastam a tabela e a regra prática acima.
:::

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| `bool` comum entre threads | E0373 no `spawn`; no `scope`, a `main` só escreve depois do `join`, tarde demais para sinalizar | `AtomicBool` |
| `Relaxed` na flag que publica dado | outra thread pode ver a flag e ler dado velho | par `Release`/`Acquire` (ou `SeqCst`) |
| Checar e agir como se fosse lock | entre o `load` e o uso, a flag pode mudar (TOCTOU) | atomic coordena leitura; dado junto vai atrás de lock |
| Incrementar com `load` + `store` manual | duas threads leem o mesmo valor, um incremento se perde | `fetch_add` (operação única) |
| Esquecer o `Ordering` | o compilador exige: atomic sem ordering não existe | escolha pela tabela acima |

</div>
<div className="col col--5">

<LessonFigure
    name="rapido"
    alt="Ferris correndo dentro de um túnel com o rótulo 0-Cost, representando o contador atômico sem lock."
    caption="Contador independente não precisa de lock: `fetch_add` resolve."
    size="medium"
/>

</div>
</div>

## Resumo

- `AtomicUsize`/`AtomicBool` dão leitura, escrita e incremento indivisíveis
  entre threads, sem lock.
- `fetch_add` é a operação de contador correta: retornar o anterior faz
  parte do pacote.
- `bool`/`usize` comuns não são compartilháveis entre threads, data race
  em Rust é erro de compilação primeiro e UB se forçado depois.
- `Ordering` decide o que mais é publicado junto: `Relaxed` para números
  independentes; par `Release`/`Acquire` (ou `SeqCst`) quando o atomic
  sinaliza um dado.

<LessonComplete
    moduleId="rust-middle-module-1"
    lessonId="4-atomics-coordenacao"
/>

Resta a pergunta por trás de tudo: por que o compilador aceita uns tipos
entre threads e recusa outros? Próxima aula:
[`Send`, `Sync` e paralelismo](./5-send-sync-paralelismo.md).
