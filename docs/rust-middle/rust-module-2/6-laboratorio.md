---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: `importador-async`

<div className="row">
<div className="col">

**Objetivo:** montar um importador assíncrono com fila limitada, consumidores
concorrentes, busca de preço com timeout e retry, limite de concorrência e
parada coordenada, sempre no Playground e com saída determinística.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele combina as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, representando a montagem do importador assíncrono com fila, tasks e semáforo."
    caption="Uma peça por aba, sem sair do Playground."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Runtime e tasks](./1-runtime-tasks.md): `spawn`, `JoinSet` e `spawn_blocking`;
- [Cancelamento](./2-cancelamento.md): `select!` e parada cooperativa;
- [Timeouts, retries e backoff](./3-timeouts-retries-backoff.md): o wrapper de
  uma tentativa e o laço com teto;
- [Canais do Tokio](./4-canais-tokio.md): `mpsc`, `watch` e `Semaphore`.

A `main` começa sequencial e cada aba troca **uma** peça. Da aba 1 à 4 os
arquivos são cumulativos: a solução de uma aba é o ponto de partida da próxima.
A aba 5 isola a parada num programa mínimo, para a saída ser determinística.
Validação, dados e formato de saída não mudam no meio do caminho.

Você também pode rodar localmente com `cargo new importador-async` e colar cada
passo em `src/main.rs`. O Playground já tem o Tokio; localmente, adicione
`tokio = { version = "1", features = ["full"] }` ao `Cargo.toml`.

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-intermediario-modulo-2" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Fila limitada" default>

  **Tarefas:**

  1. Troque o laço sequencial por `tokio::sync::mpsc::channel(2)`.
  2. Produza os quatro `Bruto` em uma task e consuma com `recv().await` até
     `None`.
  3. Confirme que o programa termina sozinho quando o `Sender` cai.

  **Dica:** `mpsc::channel` do Tokio é limitado; quem produz espera quando a
  fila enche. Não use `channel(0)`.

  <InteractiveCodeSnippet
      src="code/mod12/lab/passo-1-fila.rs"
      allowExecute={true}
      allowEdit={true} />

  **Saída esperada:**

  ```text
  consumidos: 4
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod12/lab/passo-1-fila-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>
  </TabItem>

  <TabItem value="passo-2" label="2 · Consumidores">

  **Tarefas:**

  1. Suba dois workers com `tokio::spawn`.
  2. Compartilhe o `Receiver` com `Arc<tokio::sync::Mutex<_>>` e pegue o lock
     só para o `recv().await`.
  3. Valide com `validar`, acumule `validos` e `rejeitados` em cada worker e
     devolva a tupla para a `main` juntar e ordenar.

  **Dica:** o `Receiver` não é clonável; o `Mutex` do Tokio tem guard `Send`,
  então o lock pode atravessar o `await` do `recv`. Mesmo assim, solte-o antes
  de validar.

  <InteractiveCodeSnippet
      src="code/mod12/lab/passo-2-workers.rs"
      allowExecute={true}
      allowEdit={true} />

  **Saída esperada:**

  ```text
  validos: ["SKU-001", "SKU-002", "SKU-004"]
  rejeitados: 1
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod12/lab/passo-2-workers-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>
  </TabItem>

  <TabItem value="passo-3" label="3 · Timeout e retry">

  **Tarefas:**

  1. Implemente `buscar_preco(sku, tentativa)`: o `SKU-002` falha nas duas
     primeiras tentativas; os demais respondem de primeira.
  2. Envolva cada tentativa em `tokio::time::timeout`.
  3. Faça no máximo 3 tentativas com espera que dobra (5 ms, 10 ms, 20 ms) e
     devolva o último erro.
  4. Imprima quantidade, preço unitário e total em centavos.

  **Dica:** o `timeout` devolve `Ok(Ok)`, `Ok(Err)` ou `Err`: trate os três.
  Não repita erro permanente; neste laboratório, toda falha de preço é
  transitória por construção.

  <InteractiveCodeSnippet
      src="code/mod12/lab/passo-3-timeout-retry.rs"
      allowExecute={true}
      allowEdit={true} />

  **Saída esperada:**

  ```text
  validos: 3
  rejeitados: 1
  SKU-001: 2 x 1000 = 2000 centavos
  SKU-002: 1 x 1500 = 1500 centavos
  SKU-004: 3 x 700 = 2100 centavos
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod12/lab/passo-3-timeout-retry-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>
  </TabItem>

  <TabItem value="passo-4" label="4 · Semáforo">

  **Tarefas:**

  1. Suba **três** workers, mas limite as buscas de preço com
     `Semaphore::new(2)`.
  2. Mantenha o permit vivo durante `preco_com_retry` (RAII).
  3. Meça o pico de buscas simultâneas com um `AtomicUsize` e imprima no fim.

  **Dica:** `fetch_max` atualiza o pico sem lock. Se o permit cair cedo demais,
  o pico sobe acima de 2 e o exercício mostra o bug.

  <InteractiveCodeSnippet
      src="code/mod12/lab/passo-4-semaphore.rs"
      allowExecute={true}
      allowEdit={true} />

  **Saída esperada:**

  ```text
  validos: 3
  rejeitados: 1
  SKU-001: 2 x 1000 = 2000 centavos
  SKU-002: 1 x 1500 = 1500 centavos
  SKU-004: 3 x 700 = 2100 centavos
  pico de buscas simultâneas: 2
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod12/lab/passo-4-semaphore-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>
  </TabItem>

  <TabItem value="passo-5" label="5 · Parada">

  **Tarefas:**

  1. Crie `watch::channel(false)` para pedir a parada.
  2. No worker, use `tokio::select!` com `biased;`: o sinal de parada tem
     prioridade sobre o próximo item.
  3. A `main` espera o marco de **3 itens processados** (`Notify`) e publica
     `true`; o worker confirma e sai.
  4. Responda antes de codar: o que acontece com os itens que ainda estão na
     fila? Descartar ou drenar é uma decisão de produto.

  Para isolar o shutdown, este passo usa um contador simples e **um** worker;
  a saída é determinística de propósito. O padrão de `select!` é o mesmo para
  N workers.

  <InteractiveCodeSnippet
      src="code/mod12/lab/passo-5-shutdown.rs"
      allowExecute={true}
      allowEdit={true} />

  **Saída esperada:**

  ```text
  parada: sinal recebido
  processados: 3
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod12/lab/passo-5-shutdown-solucao.rs"
      allowExecute={true}
      allowEdit={true} />

  </details>
  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] Cada passo compila e roda no Playground sem warnings;
- [ ] a saída é **exatamente** a esperada da aba, em execuções repetidas;
- [ ] a fila é limitada (`mpsc::channel(2)`), não ilimitada;
- [ ] o guard do `Mutex` não envolve validação nem busca de preço;
- [ ] o retry tem limite, espera com teto e devolve o último erro;
- [ ] o permit do `Semaphore` vive por toda a operação limitada;
- [ ] o worker do passo 5 para pelo sinal e o programa não fica pendurado.

## Erros comuns

| Sintoma | Causa provável | Correção |
| --- | --- | --- |
| Programa nunca termina | `Sender` esquecido, fila nunca fecha | `drop(tx)` depois de enviar |
| `validos` fora de ordem | ordem de chegada dos workers | colete e ordene por SKU |
| `pico` acima do limite | permit dropado antes do trabalho | mantenha o `_permit` vivo |
| Retry demora demais | espera sem teto | `.min(...)` no backoff |
| `select!` ignora a parada | falta `biased;` ou sinal não muda | `biased;` e `send(true)` |
| Panic `Cannot start a runtime...` | `block_on` dentro de async | use `.await` |

## Aplicando no `catalogo-api`

No serviço, a mesma ideia vira um limite de importações simultâneas e um
`watch` de shutdown guardado no estado. `Semaphore::try_acquire_owned` recusa na
hora quando já há duas importações rodando:

```rust showLineNumbers
use std::sync::Arc;
use axum::{extract::State, http::StatusCode};
use tokio::sync::Semaphore;

#[derive(Clone)]
struct AppState {
    importacoes: Arc<Semaphore>,
}

async fn iniciar_importacao(State(state): State<AppState>) -> StatusCode {
    let permit = match state.importacoes.clone().try_acquire_owned() {
        Ok(permit) => permit,
        Err(_) => return StatusCode::TOO_MANY_REQUESTS,
    };

    tokio::spawn(async move {
        let _permit = permit; // mantém a vaga até o fim da importação
        // importar com timeout, retry e backoff por item
    });

    StatusCode::ACCEPTED
}
```

O `axum` roda dentro do runtime do Tokio, então `tokio::spawn` é o mesmo
mecanismo das aulas. O `watch` de parada seria criado no `main`, guardado no
`AppState` e consultado pelo worker no `select!`.

## Desafio extra (opcional)

Troque o contador do passo 5 por uma importação de verdade: use a fila do passo
4, o retry do passo 3 e o semáforo do passo 4 juntos. Depois, responda por
escrito:

1. Se o sinal de parada chegar com 2 itens na fila e 1 em processamento, quais
   produtos entram no catálogo?
2. O que muda se a importação for idempotente por SKU?
3. Onde você colocaria o `watch` no `AppState` para que um `POST /shutdown`
   também conseguisse pedir a parada?

<LessonComplete
    moduleId="rust-middle-module-2"
    lessonId="6-laboratorio"
/>

Siga para a [conclusão](./7-conclusao.md), faça o quiz e gere seu certificado.
