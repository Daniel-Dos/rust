---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: worker pool `importador-produtos`

<div className="row">
<div className="col">

**Objetivo:** construir um pool de workers que importa produtos brutos do
catálogo em paralelo, fila limitada, N workers, contagens exatas via
atomics e resultado ordenado e determinístico.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado do módulo. Ele junta as
aulas 2 a 4 num programa só; faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco e óculos de proteção em um laboratório, representando a construção do worker pool de importação."
    caption="Mão na massa: canais, locks e atomics num programa só."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Canais e backpressure](./2-canais-backpressure.md): `sync_channel`, clone de `Sender` e `Arc<Mutex<Receiver>>`;
- [Estado compartilhado](./3-estado-compartilhado.md): escopo curto do guard do `Mutex`;
- [Atomics e coordenação](./4-atomics-coordenacao.md): `fetch_add` com `Ordering::Relaxed`.

Este laboratório **não** continua a API REST do básico (`catalogo-api` com
axum e SQLite), sem HTTP, rota ou banco aqui. 

O problema é importar uma planilha de produtos antes de ela virar catálogo, validando linha por linha.

Você vai paralelizar esse importador com 3 workers, só com `std`, **sem
mudar a saída** da versão sequencial abaixo. A validação já vem pronta
(`validar`, `Bruto`, `Produto`): não altere essas partes.

<InteractiveCodeSnippet src="code/mod11/importador-inicial.rs" allowExecute={true} allowEdit={true} />

```text
processados: 8
rejeitados: 3
SKU-001: 3 x 1000 = 3000 centavos
SKU-003: 2 x 1500 = 3000 centavos
SKU-004: 1 x 2500 = 2500 centavos
SKU-006: 2 x 700 = 1400 centavos
SKU-007: 5 x 300 = 1500 centavos
```

## Exercícios
<Tabs className="lab-tabs" groupId="laboratorio-intermediario-modulo-1" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Referência" default>
  Rode o código inicial sobre uma cópia editável do arquivo; cada passo troca um pedaço dela, sem reescrever `validar` nem a impressão.

  **Tarefas:**

  1. Execute o código inicial e compare com o bloco `text` da Preparação.
  2. Confirme `processados: 8`, `rejeitados: 3` e as cinco linhas em ordem de SKU.

  **Pronto quando:** a saída executada é idêntica à referência, linha por linha.
  </TabItem>
  <TabItem value="passo-2" label="2 · Fila e workers">
  **Tarefas:**

  1. Crie a fila limitada com `mpsc::sync_channel::<Bruto>(2)`: a `main` produz e envia cada
     `Bruto`; se os workers atrasarem, ela bloqueia em vez de empilhar a importação inteira na memória.
  2. Compartilhe o `Receiver` único com `Arc<Mutex<Receiver<Bruto>>>`, pois `Receiver` não é clonável.
  3. Suba 3 workers com `thread::spawn`. Cada um clona o `Arc` do receptor e chama `recv()`
     dentro de um bloco `{}` que restringe o guard a essa chamada.
  4. Em `Err(_)`, saia do loop com `break` (a fila fechou, não há item para
     descartar); ao fim do envio, `drop(tx_tarefas)` e `join` nos handles.

  ```rust showLineNumbers
  const WORKERS: usize = 3;
  let (tx_tarefas, rx_tarefas) = mpsc::sync_channel::<Bruto>(2);
  let receptor = Arc::new(Mutex::new(rx_tarefas));
  ```

  ```rust showLineNumbers
  let item = {
      let rx = receptor.lock().unwrap();
      rx.recv()
  }; // guard morre aqui, antes de qualquer outro trabalho
  ```

  :::tip[Que peças entram agora]
  A ordem é: `main` produz, fila limitada distribui, `Arc<Mutex<Receiver>>` reparte entre os 3 workers. Validação e contadores vêm no próximo passo.
  :::

  **Pronto quando:** compila e termina sem travar em execuções repetidas, ainda sem validar
  nem imprimir no formato final.
  </TabItem>
  <TabItem value="passo-3" label="3 · Validação e contadores">
  **Tarefas:**

  1. Crie o canal de resultados e os contadores; cada worker clona receptor, contadores e `tx_produtos`.
  2. Ao receber `Ok(bruto)`, incremente `processados` com `fetch_add(1, Ordering::Relaxed)`.
  3. Valide com `validar`: `Some(produto)` vai ao canal de resultados; `None` faz `fetch_add(1, Ordering::Relaxed)` em `rejeitados`.
  4. Provisoriamente, após o `join`, imprima só os contadores com `load(Ordering::Relaxed)`; não colete resultados ainda.

  ```rust showLineNumbers
  let (tx_produtos, rx_produtos) = mpsc::channel::<Produto>();
  let processados = Arc::new(AtomicUsize::new(0));
  let rejeitados = Arc::new(AtomicUsize::new(0));
  ```

  ```rust showLineNumbers
  let bruto = match item {
      Ok(bruto) => bruto,
      Err(_) => break, // fila fechou: todos os Sender de tarefas caíram
  };
  processados.fetch_add(1, Ordering::Relaxed);
  match validar(&bruto) {
      Some(produto) => tx_produtos.send(produto).unwrap(), // receptor vivo na main até a coleta
      None => {
          rejeitados.fetch_add(1, Ordering::Relaxed);
      }
  }
  ```

  :::tip[O miolo do worker]
  Só válidos entram no canal de resultados, que pode ser ilimitado (`channel`): como a `main`
  ainda não o lê neste passo, ninguém bloqueia ao enviar.
  :::

  **Pronto quando:** em execuções repetidas, imprime sempre `processados: 8` e `rejeitados: 3`.
  </TabItem>
  <TabItem value="passo-4" label="4 · Fechamento e saída">
  **Tarefas:**

  1. Feche as pontas em ordem: `drop(tx_produtos)` assim que os workers subirem (eles ficam
     com os clones); `drop(tx_tarefas)` só depois de enviar o último `Bruto`.
  2. Colete de `rx_produtos` e ordene por SKU (a ordem de chegada não é determinística).
  3. Faça `join` de todos os handles.
  4. Só então leia os contadores com `load(Ordering::Relaxed)` e imprima o formato exato do inicial, com preço unitário `total_centavos / quantidade`.

  ```rust showLineNumbers
  drop(tx_produtos); // original: os workers guardam os clones
  // ... envio de todos os Bruto ...
  drop(tx_tarefas); // fecha a fila: os workers saem do recv() com Err
  let mut validos: Vec<Produto> = rx_produtos.iter().collect();
  validos.sort_by(|a, b| a.sku.cmp(&b.sku));
  ```

  :::tip[Ordem de fechamento]
  Um `Sender` sem `drop` trava o fim sem erro (a coleta espera o canal fechar; os workers
  esperam a fila fechar), e `load` antes do `join` pode ler um contador atrasado.
  :::

  **Pronto quando:** a saída é igual à referência, byte a byte, em 10 execuções seguidas.
  </TabItem>
</Tabs>

## Critérios de aceite gerais

- [ ] Compila sem warnings com `rustc --edition 2024` (ou `cargo run` num projeto edition 2024);
- [ ] A saída é **exatamente** a da Preparação nas 10 execuções seguidas (nenhum `sleep`, nenhuma ordem de chegada vazando);
- [ ] `processados: 8` e `rejeitados: 3` vêm de atomics, não de contagem pós-coleta;
- [ ] A fila de tarefas é limitada (`sync_channel(2)`), não `channel()`;
- [ ] O guard do `Mutex<Receiver>` não envolve a validação;
- [ ] Todos os `Sender` têm `drop` explícito no caminho certo.

## Solução comentada

<details>
<summary>Solução completa (abra só depois de tentar)</summary>

```rust showLineNumbers
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

/// Linha bruta do arquivo de importação do catálogo.
#[derive(Debug, Clone)]
struct Bruto {
    sku: String,
    quantidade: i32,
    preco_centavos: i64,
}

/// Produto já validado, pronto para entrar no catálogo.
#[derive(Debug, Clone)]
struct Produto {
    sku: String,
    quantidade: i32,
    total_centavos: i64,
}

fn validar(bruto: &Bruto) -> Option<Produto> {
    if bruto.sku.is_empty() || bruto.quantidade <= 0 || bruto.preco_centavos <= 0 {
        return None;
    }
    Some(Produto {
        sku: bruto.sku.clone(),
        quantidade: bruto.quantidade,
        total_centavos: i64::from(bruto.quantidade) * bruto.preco_centavos,
    })
}

fn main() {
    let brutos = vec![
        Bruto { sku: "SKU-003".to_owned(), quantidade: 2, preco_centavos: 1500 },
        Bruto { sku: "SKU-001".to_owned(), quantidade: 3, preco_centavos: 1000 },
        Bruto { sku: "SKU-002".to_owned(), quantidade: 0, preco_centavos: 500 },
        Bruto { sku: "SKU-004".to_owned(), quantidade: 1, preco_centavos: 2500 },
        Bruto { sku: String::new(), quantidade: 1, preco_centavos: 100 },
        Bruto { sku: "SKU-005".to_owned(), quantidade: 4, preco_centavos: 0 },
        Bruto { sku: "SKU-006".to_owned(), quantidade: 2, preco_centavos: 700 },
        Bruto { sku: "SKU-007".to_owned(), quantidade: 5, preco_centavos: 300 },
    ];

    const WORKERS: usize = 3;

    // Fila de tarefas limitada a 2 itens esperando: se os workers
    // atrasarem, quem produz bloqueia em vez de empilhar na memória.
    let (tx_tarefas, rx_tarefas) = mpsc::sync_channel::<Bruto>(2);
    // `Receiver` é único: os workers o compartilham via `Arc<Mutex<_>>`.
    let receptor = Arc::new(Mutex::new(rx_tarefas));

    let (tx_produtos, rx_produtos) = mpsc::channel::<Produto>();
    let processados = Arc::new(AtomicUsize::new(0));
    let rejeitados = Arc::new(AtomicUsize::new(0));

    let mut handles = Vec::new();
    for _ in 0..WORKERS {
        let receptor = Arc::clone(&receptor);
        let tx_produtos = tx_produtos.clone();
        let processados = Arc::clone(&processados);
        let rejeitados = Arc::clone(&rejeitados);
        handles.push(thread::spawn(move || {
            loop {
                // Lock só para tirar o próximo item; o guard cai antes
                // de validar, para não serializar os outros workers.
                let item = {
                    let rx = receptor.lock().unwrap();
                    rx.recv()
                };
                let bruto = match item {
                    Ok(bruto) => bruto,
                    Err(_) => break, // fila fechou: todos os Sender caíram
                };
                processados.fetch_add(1, Ordering::Relaxed);
                match validar(&bruto) {
                    // unwrap: o receptor de resultados vive na main até a coleta abaixo.
                    Some(produto) => tx_produtos.send(produto).unwrap(),
                    None => {
                        rejeitados.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        }));
    }
    drop(tx_produtos);

    // unwrap: os workers estão rodando e o receptor vive no Arc até o fim.
    for bruto in brutos {
        tx_tarefas.send(bruto).unwrap();
    }
    drop(tx_tarefas); // fecha a fila: os workers saem do `recv` com Err

    // A ordem de chegada depende de quem termina primeiro; ordene.
    let mut validos: Vec<Produto> = rx_produtos.iter().collect();
    validos.sort_by(|a, b| a.sku.cmp(&b.sku));

    for handle in handles {
        handle.join().unwrap();
    }

    println!("processados: {}", processados.load(Ordering::Relaxed));
    println!("rejeitados: {}", rejeitados.load(Ordering::Relaxed));
    for produto in &validos {
        println!(
            "{}: {} x {} = {} centavos",
            produto.sku,
            produto.quantidade,
            produto.total_centavos / i64::from(produto.quantidade),
            produto.total_centavos
        );
    }
}
```
</details>

## Erros comuns

| Sintoma | Causa provável | Correção |
| --- | --- | --- |
| Programa trava no fim, sem saída | `Sender` de tarefas (ou clone do de resultados) nunca dropado | `drop` explícito dos dois, na ordem certa |
| Saída muda de ordem entre execuções | imprimiu na ordem de chegada | colete tudo e ordene por SKU antes de imprimir |
| Contadores corretos na maioria das vezes, errados de vez em quando | `load`/`store` manual ou contador lido cedo demais | `fetch_add`; leia os atomics depois dos `join` |
| Workers não paralelizam (difícil de notar aqui) | guard do receiver envolvendo a validação | bloco `{}` só para o `recv()` |
| `sending on a closed channel` | `send` depois que o `Receiver` caiu (ex.: worker morreu) | trate o `SendError` e descubra por que o worker morreu (`join` devolve `Err`) |

## Desafio extra (opcional)

Troque a leitura dos contadores por um `AtomicBool` de parada: antes de enviar cada `Bruto`, a
`main` confere a flag; ao fim do envio, grava `true` com `Ordering::SeqCst`. Os workers conferem
a flag **antes** de cada `recv()` e param ali mesmo, sem tirar o próximo item. O que acontece
com os itens que já estavam esperando na fila e com os produtos já validados? Desenhe o
comportamento (descartar? drenar?) antes de codar: coordenação de parada em pool real é
exatamente esse tipo de decisão.

<LessonComplete
    moduleId="rust-middle-module-1"
    lessonId="6-laboratorio"
/>

Siga para a [conclusão](./7-conclusao.md), faça o quiz e gere seu certificado.
