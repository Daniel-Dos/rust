---
sidebar_position: 3
sidebar_label: 3. Abstrações seguras e Send/Sync
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Abstrações seguras e `Send`/`Sync`

## Objetivo

- usar `UnsafeCell` para mutar um valor através de `&self` e explicar por que
  ela é a única forma legal de fazer isso;
- coordenar escrita e leitura entre threads com uma máquina de estados em
  `AtomicU8` e ordens `Acquire`/`Release`;
- escrever `unsafe impl Send` e `unsafe impl Sync` com um argumento de
  segurança que cubra todas as operações expostas;
- implementar `Drop` que libera o conteúdo apenas quando ele foi inicializado
  e ainda não foi consumido.

## `Send`, `Sync` e `UnsafeCell`

<LessonFigure
    name="corrida"
    alt="Ferris no centro de uma pista com duas raias, uma enviando uma caixa e outra recebendo, representando Send, Sync e a sincronização de uma célula compartilhada entre threads."
    caption="Send diz que o valor pode mudar de thread; Sync diz que referências a ele podem ser compartilhadas. UnsafeCell é o que permite mutação com &self."
    size="small"
    align="right"
/>

`Send` e `Sync` são traits de marcação ("auto traits") que o compilador
deriva a partir dos campos:

- `T: Send` significa que um valor `T` pode ser movido para outra thread.
- `T: Sync` significa que `&T` pode ser compartilhada entre threads, ou
  seja, operações chamadas por várias threads simultaneamente precisam ser
  seguras.

Tipos que contêm `Rc<T>` não são `Send` nem `Sync`; tipos que contêm
`Cell<T>` e `RefCell<T>` são `Send` (se `T: Send`) mas não são `Sync`, porque
a mutação interna deles não é segura sob referências compartilhadas.
`UnsafeCell<T>` é o bloco de construção por baixo de `Cell` e `RefCell`: é a
única maneira sancionada de obter um ponteiro mutável a partir de `&self`, e
ela própria não é `Sync`. Se você implementa `Send`/`Sync` para um tipo que
guarda `UnsafeCell`, está prometendo ao compilador que a sincronização
manual (atomics, locks, invariantes de uso único) cobre todos os acessos.

O exemplo implementa `CelulaUnica<T>`, uma célula que aceita **um** valor de
uma thread e permite que outra o retire, sem lock. A sincronização usa um
`AtomicU8` com quatro estados e `UnsafeCell<MaybeUninit<T>>` como
armazenamento. As duas `unsafe impl` só são válidas porque:

1. o CAS de `VAZIO` para `ESCREVENDO` garante que no máximo uma thread escreve
   no slot;
2. a escrita é publicada com `store(CHEIO, Release)` e o consumo vence um CAS
   `CHEIO -> CONSUMIDO` com `Acquire`, formando um par happens-before;
3. só a vencedora desse CAS chama `assume_init_read`, que move o `T` para
   fora uma única vez;
4. o `Drop` só chama `assume_init_drop` quando o estado é `CHEIO`, isto é,
   valor inicializado e não consumido.

`T: Send` é suficiente nas duas implementações: o valor é *movido* de uma
thread para outra, nunca acessado por referência compartilhada velha. Se o
tipo guardasse um `&T` compartilhado entre threads, aí sim precisaria de
`T: Sync`.

O recorte das duas operações mostra onde cada garantia entra:

```rust showLineNumbers
// guardar (recorte de CelulaUnica::guardar)
if self
    .estado
    .compare_exchange(VAZIO, ESCREVENDO, Ordering::Acquire, Ordering::Relaxed)
    .is_err()
{
    return Err(valor);
}
// SAFETY: o CAS venceu; nenhuma outra thread toca no slot até publicar CHEIO.
unsafe { (*self.valor.get()).write(valor) };
self.estado.store(CHEIO, Ordering::Release);
Ok(())

// tomar (recorte de CelulaUnica::tomar)
if self
    .estado
    .compare_exchange(CHEIO, CONSUMIDO, Ordering::Acquire, Ordering::Relaxed)
    .is_err()
{
    return None;
}
// SAFETY: só a vencedora do CAS lê o valor publicado com Release.
Some(unsafe { (*self.valor.get()).assume_init_read() })
```

O `compare_exchange(VAZIO → ESCREVENDO)` é quem dá exclusividade à escrita; o
`store(CHEIO, Release)` publica o `T`; o `compare_exchange(CHEIO → CONSUMIDO)`
com `Acquire` dá exclusividade à leitura e enxerga o que foi publicado. Nenhum
desses passos é opcional: remover o estado intermediário ou trocar `Release`
por `Relaxed` quebra o argumento de segurança.

```mermaid
stateDiagram-v2
    accTitle: Maquina de estados da CelulaUnica
    accDescr: A celula comeca VAZIO. guardar faz CAS para ESCREVENDO, escreve o valor e publica CHEIO com Release. tomar faz CAS de CHEIO para CONSUMIDO com Acquire e move o valor. Se a celula for descartada em CHEIO, o Drop libera o valor; em VAZIO, ESCREVENDO ou CONSUMIDO nao ha valor vivo para liberar.
    [*] --> VAZIO
    VAZIO --> ESCREVENDO: guardar (CAS)
    ESCREVENDO --> CHEIO: write + store Release
    CHEIO --> CONSUMIDO: tomar (CAS Acquire)
    CHEIO --> [*]: Drop assume_init_drop
    VAZIO --> [*]: Drop sem valor
    ESCREVENDO --> [*]: Drop sem valor
    CONSUMIDO --> [*]: Drop sem valor
```

## Exemplo executável

<InteractiveCodeSnippet
    src="code/mod24/wrapper_seguro.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
recebido: "ola de outra thread"
segunda leitura: None
```

A thread produtora guarda a `String` e tenta guardar uma segunda; a rejeição
devolve `Err(valor)` sem tocar no slot. A thread principal fica em loop de
`tomar` com `spin_loop()` até receber o valor. Depois do consumo, uma nova
leitura devolve `None`; o `Drop` do `Arc` vê o estado `CONSUMIDO` e não libera
nada de novo.

## Erros comuns

- **Implementar `Send`/`Sync` "porque compilou".** `unsafe impl` é uma
  afirmação sobre todas as combinações de threads e ordens. Sem um argumento
  escrito (quais estados, quais CAS, quais ordens) é impossível revisar. Na
  dúvida, prefira `Mutex`, `Atomic*` ou canais prontos.
- **Usar `Ordering::Relaxed` na publicação.** Sem `Release` na escrita de
  `CHEIO` e `Acquire` no CAS de consumo, outra thread pode ver o estado `CHEIO`
  antes de enxergar os bytes do `T` escritos antes. `SeqCst` também funciona,
  mas é mais custoso do que o necessário aqui.
- **Criar `&mut T` a partir de `&self`.** A referência exclusiva tem que vir
  de `&mut self` ou de um ponteiro obtido de `UnsafeCell::get()`; espalhar
  `&mut` pelo tipo enquanto outras threads chamam `&self` viola aliasing.
- **Esquecer `Drop`.** `MaybeUninit<T>` não libera o `T`. Sem o `Drop`
  manual, uma célula descartada com valor vivo vaza memória; com `Drop` sem
  a checagem de `CHEIO`, libera lixo ou libera duas vezes.
- **Usar `assume_init_read` sem mover o estado.** Se duas threads pudessem
  chamar `tomar` com sucesso, o `T` seria movido duas vezes. O CAS de `CHEIO`
  para `CONSUMIDO` é o que garante exclusividade; por isso a ordem e o
  estado final importam tanto quanto o valor retornado.

## Resumo

`UnsafeCell` permite mutação através de `&self`, e quem a usa assume a
responsabilidade de sincronizar. `Send` e `Sync` podem ser implementados
manualmente para tipos que encapsulam essa mutação, desde que cada operação
respeite uma máquina de estados e as ordens de memória corretas. O par
`Release`/`Acquire` publica o valor antes de marcar `CHEIO` e garante que o
consumidor só o leia depois. `MaybeUninit` guarda espaço para o valor sem
inicializá-lo; `assume_init_read` o move uma vez; `Drop` libera somente se o
estado ainda tem valor. O `armazem` não precisa de lock-free para armazenar
valores, mas o mesmo raciocínio de auditoria se aplica a qualquer `unsafe
impl Send`/`Sync` que apareça no código.

<LessonComplete
    moduleId="rust-advanced-module-6"
    lessonId="3-abstracoes-seguras-send-sync"
/>
