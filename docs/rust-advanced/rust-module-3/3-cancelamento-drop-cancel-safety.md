---
sidebar_position: 3
sidebar_label: 3. Cancelamento e cancel-safety
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Cancelamento, `Drop` e cancel-safety

## Objetivo

- explicar por que cancelar um future em `async` significa dropá-lo;
- reconhecer quando um `Drop` limpa recursos e quando efeitos já aconteceram;
- diferenciar operação cancel-safe de operação que perde progresso ao ser
  cancelada;
- entender como `select`/`timeout` cancelam o perdedor;
- aplicar cancelamento ao timeout e ao shutdown das conexões do `armazem`.

<LessonFigure
    name="seguranca"
    alt="Ferris segurando uma chave e um escudo, representando limpeza de recursos via Drop quando um future é cancelado."
    caption="Cancelar não é interromper no meio de uma instrução: é largar o future e deixar o Drop limpar o que foi alocado."
    size="small"
    align="right"
/>

No Módulo 02, `Drop` aparecia como limpeza de `MutexGuard` e de `TcpStream` em
código síncrono. Em `async`, `Drop` vira o mecanismo central de cancelamento:
quando um `select!`, um `timeout` ou o fim do executor descarta um future
`Pending`, o Rust roda os `Drop` dos valores vivos naquele ponto de suspensão.
Não existe uma “thread” para matar; existe uma máquina de estados que deixa de
ser pollada e é destruída.

## Cancelar é dropar

Um future pode ser dropado em qualquer ponto entre dois `poll`s, inclusive
depois de ter feito efeitos colaterais. O `Drop` limpa o que ainda está
possuído, mas **não desfaz** o que já aconteceu:

- um `Vec` é liberado, um arquivo é fechado, um guard é solto;
- uma linha já escrita no socket continua escrita;
- um `insert` já concluído no store continua no store;
- um byte já lido do buffer do sistema não volta para a fila do kernel.

O snippet abaixo mostra um future que nunca chega a `Ready`. Quando ele é
dropado, a marca de `Drop` incrementa o contador, mesmo sem nenhum `await`
ter sido concluído.

<InteractiveCodeSnippet
    src="code/mod21/cancelamento-drop.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
antes do drop: drops=0
depois do drop: drops=1
```

Em um `select`/`Selecionar`, o future perdedor é dropado assim que o vencedor
resolve:

```mermaid
sequenceDiagram
    accTitle: Cancelamento em uma corrida de futures
    accDescr: O combinador polla A e B. A devolve Pending e guarda o waker; B devolve Ready. O combinador devolve o resultado de B e dropa A, executando os Drops do estado interno de A.
    participant C as Combinador
    participant A as Future A
    participant B as Future B
    C->>A: poll(cx) = Pending
    C->>B: poll(cx) = Ready(valor)
    C-->>C: drop(A)
    Note over A: Drops dos valores vivos em A
    C-->>C: Ready(valor de B)
```

## Cancel-safety

Uma operação é **cancel-safe** quando cancelá-la entre dois `poll`s não faz
o chamador perder dados nem deixar o estado inconsistente. Isso não é uma
propriedade do tipo `Future`; é uma propriedade do **estado que vive fora do
future**.

O exemplo compara o que acontece quando o buffer parcial vive no future
(perde-se ao cancelar) versus quando vive em um `Leitor` externo. O future
`LerLinha` só move bytes para `leitor.buffer`, que pertence ao `Leitor`; quando
o future é dropado no meio da linha, os bytes já lidos continuam lá e uma nova
tentativa retoma do ponto onde parou.

<InteractiveCodeSnippet
    src="code/mod21/cancel-safety.rs"
    allowExecute={true}
    allowEdit={true} />

Saída esperada:

```text
futuro cancelado no meio da linha
parcial preservado="ab" posicao=2
linha=abc
```

Se o buffer fosse um `Vec<u8>` local dentro do future, ele seria dropado junto
com o future e os bytes `"ab"` já consumidos da fonte sumiriam. Em um servidor
real, isso viraria uma linha perdida ou corrompida. A regra prática é: **o
progresso que precisa sobreviver ao cancelamento mora no dono do recurso, não
no future**.

| Situação | Cancel-safe? | Como garantir |
| --- | --- | --- |
| `inserir` já concluiu no store | sim: o efeito já aconteceu e não há estado parcial para desfazer | trate a operação como idempotente quando houver retry |
| leitura de linha com buffer local | não | mantenha o buffer no objeto persistente da conexão |
| `timeout` em torno de uma gravação parcial | depende | grave até o fim com estado próprio ou aceite repetir idempotente |
| `Sleep`/timer | sim | o timer é removido no `Drop` do `Sleep` |
| conexão TCP ociosa em shutdown | sim, se a conexão for do dono da task | `Drop` do `TcpStream` fecha o socket |

## `Timeout` e cancelamento

O `Timeout<F>` do runtime tem dois futures pinados: o interno e o `Sleep`.
A cada `poll`, ele tenta o interno primeiro; se ainda está pendente, tenta o
timer. Quando o timer vence, `Timeout` devolve `Err(TempoEsgotado)` e o future
interno é dropado: cancelamento implícito.

```rust showLineNumbers
impl<F: Future> Future for Timeout<F> {
    type Output = Result<F::Output, TempoEsgotado>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if let Poll::Ready(valor) = this.interno.as_mut().poll(cx) {
            return Poll::Ready(Ok(valor));
        }
        if this.sleep.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Err(TempoEsgotado));
        }
        Poll::Pending
    }
}
```

O detalhe importante é a ordem: se o interno completar no mesmo instante em
que o timer vence, o interno ganha. O `Sleep` também cancela o timer no
`Drop`, então timeout vencido ou interno concluído não deixam lixo no heap.

## No `armazem`: timeout e shutdown de conexões

No laboratório, cada conexão atendida pelo `armazem-server` combina três
futures:

- `stream.ler(&mut buffer)` enquanto há dados chegando;
- `reator.timeout(timeout, ...)` em volta da leitura e das escritas;
- `shutdown.esperar()` para derrubar a conexão quando o servidor encerra.

O laço usa `Reactor::selecionar` entre a leitura com timeout e o sinal de
shutdown. Se o cliente ficar ocioso além do limite, o `Timeout` vence e o
handler responde `erro: timeout\n` e fecha. Se outra conexão enviar
`encerrar`, o `Sinal` é disparado; o laço raiz para de aceitar e o `Executor`
é dropado, derrubando as conexões pendentes e rodando seus `Drop`s (o
`TcpStream` fecha o socket).

Os testes do servidor exercitam os dois caminhos:

- `timeout_responde_e_fecha_conexao` abre uma conexão que não envia nada e lê
  `erro: timeout`;
- `encerrar_cancela_conexao_ociosa` mantém uma conexão ativa, encerra por
  outra conexão e verifica que a ociosa recebe EOF em vez de ficar pendurada.

O `Sinal` é um future de uso único: `disparar()` marca o flag e acorda o waker;
`esperar()` verifica o flag antes de guardar o waker, então um disparo que
aconteça entre dois `poll`s não se perde. Guardar o flag **antes** de dormir é
a mesma disciplina de `happens-before` da Aula 1 do Módulo 02, agora em
código `async`.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| achar que cancelar interrompe no meio de uma instrução | efeitos parciais inesperados | pense no que já foi confirmado antes do `await` |
| guardar buffer parcial dentro de um future que pode ser cancelado | dados perdidos | mova o estado persistente para o dono do recurso |
| repetir operação não idempotente após timeout | efeito duplicado | use chave de idempotência ou estado de progresso |
| esquecer de limpar timer/registro no `Drop` | timer fantasma e wake tardio | cancele no `Drop` (como `Sleep::drop`) |
| guardar waker sem checar o flag já disparado | perde o evento se ele chegou antes | cheque o estado antes de dormir (`Sinal::esperar`) |
| assumir que `select` garante rollback | só há `Drop`, não transação | projete estado consistente ou transações no domínio |

## Resumo

- Cancelar um future em `async` é dropá-lo; o `Drop` limpa recursos, mas não
  desfaz efeitos já executados.
- Cancel-safety é propriedade do progresso: buffers e offsets precisam morar
  fora do future cancelável.
- `select`/`Selecionar` dropa o perdedor; `Timeout` dropa o future interno
  quando o timer vence.
- `Sleep` cancela o timer no `Drop`; `Sinal` checa o flag antes de guardar o
  waker para não perder o aviso.
- No `armazem-server`, timeout de ociosidade e shutdown usam `Selecionar`,
  `Timeout` e `Sinal`, com testes para conexão ociosa e encerramento.

<LessonComplete
    moduleId="rust-advanced-module-3"
    lessonId="3-cancelamento-drop-cancel-safety"
/>

Cancelamento depende de alguém acordar o executor quando o I/O ou o timer
ficam prontos: [Reactor com `mio` e timers](./4-reactor-mio-timers.md).
