---
sidebar_position: 2
sidebar_label: Cancelamento
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Cancelamento

## Objetivo

Ao final desta aula, você será capaz de:

- explicar por que cancelar um future é **cooperativo**, não um `kill` de thread;
- interromper uma task com `JoinHandle::abort` e ler o `JoinError` resultante;
- usar `select!` sabendo que os branches perdedores são cancelados;
- reconhecer operações *cancel-safe* e as que perdem dados se canceladas;
- estruturar um ponto de parada que não deixa trabalho pela metade.

## Cancelar é parar no próximo `await`

Em Java, `Thread.interrupt()` pede cooperação, mas um `sleep` ou I/O pode
escapar; em Go, não existe cancelamento de goroutine, só `context.Context` que
o código precisa respeitar. Em Rust, um future é uma máquina de estados que só
avança quando é pollado. **Dropar o future** interrompe a execução no próximo
ponto de suspensão, e os valores vivos são destruídos normalmente (`Drop` roda).

Não existe `kill`: se o código está num trecho síncrono longo, ele termina
aquele trecho antes de a task perceber o cancelamento. É por isso que
cancelamento em Rust é **cooperativo**.

Duas formas de disparar:

- `JoinHandle::abort()` sinaliza a task para parar assim que possível;
- `select!` espera vários futures e **dropa os perdedores** quando um vence.

Já vimos o segundo no básico. A diferença é que agora você precisa raciocinar
sobre o que acontece com o perdedor.

## `abort` e o `JoinError`

```rust showLineNumbers
let tarefa = tokio::spawn(trabalho_longo());
tarefa.abort();
match tarefa.await {
    Ok(valor) => println!("terminou: {valor:?}"),
    Err(erro) if erro.is_cancelled() => println!("cancelada"),
    Err(erro) => println!("falhou: {erro}"),
}
```

Três detalhes:

1. `abort()` não espera: ele apenas marca a task. O `await` é quem confirma o
   desfecho.
2. Se a task já tinha terminado, `abort()` não faz nada e o `await` devolve o
   valor normal.
3. `JoinError::is_cancelled()` distingue cancelamento de panic.

## `select!`: um vence, o outro é cancelado

```rust showLineNumbers
let vencedor = tokio::select! {
    total = contar() => format!("contar terminou com {total}"),
    _ = tokio::time::sleep(Duration::from_millis(30)) => "timer venceu".to_owned(),
};
```

`select!` polla os branches e executa **um** deles. O future do branch perdedor
é dropado no meio, o que é cancelamento na prática. Por padrão a escolha é
aleatória entre os prontos; `biased;` na primeira linha faz o `select!` testar
na ordem escrita, o que ajuda a priorizar um sinal de parada.

## Cancel-safety: o que pode ser dropado no meio

Um future é **cancel-safe** quando dropá-lo não perde nem corrompe nada:

| Operação | Cancel-safe? | Por quê |
| --- | --- | --- |
| `mpsc::Receiver::recv` | sim | ou entrega o item, ou não consumiu nada |
| `tokio::time::sleep` | sim | só controla tempo |
| `watch::Receiver::changed` | sim | o valor continua no canal |
| `AsyncReadExt::read_exact` | **não** | pode ter lido parte dos bytes |
| `AsyncWriteExt::write_all` | **não** | pode ter gravado parte do buffer |
| sequência “debita, publica, confirma” | **não** | parar no meio quebra o invariante |

Quando o branch perdedor não é cancel-safe, você tem duas saídas: manter o
future em uma variável e passar `&mut future` para o `select!` (assim ele
**retoma** em vez de reiniciar) ou isolar a parte crítica em um trecho sem
`await` cancelável, como uma transação com `commit` único.

## Exemplo: abort e select em ação

<InteractiveCodeSnippet
    src="code/mod12/cancelamento.rs"
    allowExecute={true}
    allowEdit={true} />

```text
abort: cancelada
select: timer venceu
```

O que observar:

- `abort` chega aos 12 ms, com a task ainda no segundo `sleep` de 10 ms; ela
  nunca chega ao terceiro item, e o `await` devolve `Err` cancelado;
- no `select!`, `contar` levaria 50 ms e o timer vence em 30 ms; o future de
  `contar` é dropado exatamente no ponto em que estava;
- a saída é determinística de propósito: os prazos têm folga suficiente para
  não depender do escalonador.

:::warning[Não use cancelamento como transação]
Cancelar no meio de uma escrita pode deixar o recurso em estado parcial. Se a
operação precisa ser atômica, ela não pode ter ponto de suspensão no meio (ou
precisa de um mecanismo de recuperação, como uma transação). Cancelar é para
**desistir**, não para desfazer.
:::

## Parada coordenada

`abort` é bom para emergência. Para parada graciosa (drenar o que já está em
andamento e só então sair), o padrão é um sinal observável: `watch`, `Notify`
ou um canal dedicado. O worker checa o sinal entre itens:

```rust showLineNumbers
loop {
    tokio::select! {
        biased;
        _ = parada.changed() => break,           // prioridade: parar
        item = receptor.recv() => match item {
            Some(item) => processar(item).await, // item atual termina
            None => break,                       // fila fechou
        },
    }
}
```

Com `biased`, o sinal de parada é testado antes do próximo item. Os itens que
ainda estão na fila ficam para quem os produziu: descartar ou drenar é uma
decisão explícita. O laboratório fecha com esse caso.

<div className="row">
<div className="col">

## Erros comuns

| Erro | O que acontece | Correção |
| --- | --- | --- |
| Achar que `abort` mata na hora | a task só para no próximo `await` | mantenha trechos síncronos curtos |
| `select!` em operação não cancel-safe | dados perdidos no branch perdedor | `&mut future` ou isolar a parte crítica |
| Esperar prioridade sem `biased` | escolha aleatória entre branches prontos | `biased;` na primeira linha |
| Ignorar `is_cancelled` | cancelamento tratado como panic | diferencie `JoinError` |
| Parar sem drenar | itens somem sem registro | decida descarte × drenagem e documente |
| `abort` em task já concluída | nenhum efeito | trate o `Ok` normalmente |

</div>
<div className="col col--5">

<LessonFigure
    name="corrida"
    alt="Ferris em uma corrida lado a lado, representando select entre um future e um timer."
    caption="No select, o primeiro que chega vence; o outro é cancelado."
    size="medium"
/>

</div>
</div>

## Resumo

- Cancelamento em Rust é cooperativo: dropar o future interrompe no próximo
  ponto de suspensão; `abort` apenas pede isso.
- `select!` cancela os branches perdedores e, com `biased;`, prioriza a ordem
  escrita.
- Só use `select!` com operações cancel-safe; caso contrário, retome com
  `&mut future` ou isole a parte crítica.
- Parada graciosa usa um sinal (`watch`/`Notify`) e um ponto de checagem entre
  itens.

<LessonComplete
    moduleId="rust-middle-module-2"
    lessonId="2-cancelamento"
/>

Agora que dá para parar, falta lidar com falhas transitórias. Próxima aula:
[Timeouts, retries e backoff](./3-timeouts-retries-backoff.md).
