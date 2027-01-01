---
sidebar_position: 1
sidebar_label: 1. Falhas, timeout e retry
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Falhas, timeout, retry e disjuntor

## Objetivo

- reconhecer modelos de falha diferentes (parada, reinício, omissão, lentidão
  e partição de rede);
- usar timeout e deadline com relógio monotônico, sabendo que timeout é uma
  suspeita e não uma prova de morte;
- repetir operações sem duplicar efeitos, usando chave de idempotência,
  backoff exponencial e jitter;
- implementar um circuit breaker com estados fechado, aberto e meio aberto;
- evitar os erros que transformam retry em tempestade de requisições.

## O que pode falhar

<LessonFigure
    name="erros"
    alt="Ferris ao lado de um relógio e de um disjuntor, observando requisições que falham, são repetidas e voltam a passar quando o serviço se recupera."
    caption="Uma operação remota pode falhar depois de ter sido executada; por isso retry sem idempotência é perigoso."
    size="small"
    align="right"
/>

Um **sistema distribuído** é um conjunto de nós em máquinas diferentes que
trocam mensagens pela rede, sem memória nem relógio compartilhados; cada nó
pode falhar de forma independente e a rede pode atrasar, duplicar ou descartar
mensagens. No Módulo 03 você usou `Timeout` e `Selecionar` dentro de um
processo; no Módulo 04, timeouts de I/O separavam handshake, ociosidade e
escrita. Agora o outro lado está em outra máquina, e a resposta pode não voltar
mesmo que a operação tenha sido aplicada. Antes de escolher a política de
retry, vale nomear o que pode acontecer:

| Modelo de falha | O que significa | Exemplo no `armazem` |
| --- | --- | --- |
| parada (crash-stop) | o nó para e não responde mais | processo morre, máquina desliga |
| reinício (crash-recovery) | o nó volta depois, com estado em memória perdido | servidor reinicia e recupera o WAL |
| omissão | a mensagem some sem aviso | pacote perdido ou fila cheia que descarta |
| lentidão | o nó responde, mas fora do prazo | GC longo, disco saturado ou congestionamento de rede |
| partição | os dois lados continuam vivos, mas não se ouvem | switch divide o cluster em dois grupos |
| bizantina | o nó mente ou envia dados inválidos | fora do escopo deste módulo |

O problema central é que **lentidão e morte são indistinguíveis por timeout**.
Se o cliente espera 200 ms e não recebe resposta, não sabe se o servidor não
recebeu o pedido, se recebeu e ainda está processando, ou se processou e a
resposta se perdeu. A única atitude segura diante dessa dúvida é:

1. não assumir que a operação falhou;
2. repetir apenas quando a repetição for segura (idempotente);
3. propagar um prazo total para que a requisição não fique presa para sempre.

## Timeout é uma suspeita; deadline é um orçamento

Um timeout de uma chamada é um limite local. Um **deadline** é um instante
absoluto (ou um prazo restante) que acompanha a requisição de ponta a ponta:
quem recebe a chamada desconta o tempo já gasto e não começa trabalho que não
cabe no orçamento. Em Rust, o relógio apropriado para medir intervalos e prazos
é `Instant`, monotônico, e não `SystemTime`, que pode andar para trás quando o
NTP ajusta o relógio da máquina:

```rust showLineNumbers
use std::time::{Duration, Instant};

let inicio = Instant::now();
let deadline = inicio + Duration::from_millis(250);
while Instant::now() < deadline {
    // tenta uma vez; o próximo passo precisa caber no tempo restante
    let restante = deadline.saturating_duration_since(Instant::now());
    if restante.is_zero() {
        break;
    }
}
```

Deadline não cancela trabalho remoto: o servidor pode continuar processando
depois que o cliente desistiu. Em `async`, `Timeout` dropa o future local, mas
o efeito no outro lado pode já ter acontecido; por isso o pedido precisa de
uma chave de idempotência, não só de um timeout.

## Retry idempotente, backoff e jitter

**At-least-once** significa que a operação pode ser tentada mais de uma vez;
**at-most-once** significa no máximo uma execução, ao custo de poder perder a
operação. Na prática, sistemas confiáveis usam tentativas **at-least-once com
efeito at-most-once**, garantido por uma chave de idempotência: o servidor
guarda o resultado associado à chave e devolve a mesma resposta quando a mesma
chave chega de novo, sem aplicar o efeito duas vezes.

Repetir na hora e sem limite piora a sobrecarga justamente quando o serviço
está doente. O backoff exponencial espaça as tentativas; o **jitter** (uma
variação aleatória no atraso) evita que mil clientes que falharam no mesmo
instante disparem a próxima tentativa todos juntos:

```rust showLineNumbers
fn atraso_ms(tentativa: u32, base_ms: u64, limite_ms: u64) -> u64 {
    let expoente = tentativa.saturating_sub(1).min(20);
    let teto = base_ms.saturating_mul(1u64 << expoente).min(limite_ms);
    // jitter entre metade do teto e o teto; em produção use um RNG
    let minimo = teto / 2;
    minimo + (teto - minimo) / 2
}
```

Além do atraso, limite o número de tentativas e o **orçamento de retry** (por
exemplo, no máximo 10% das requisições podem ser retentativas). Uma operação
que já passou do deadline não deve ganhar uma nova tentativa só porque o
laço ainda tem iterações.

## Circuit breaker: parar de bater na dependência doente

O circuit breaker é um pequeno estado por dependência. Enquanto as chamadas
funcionam, ele está **fechado** e deixa passar. Depois de N falhas
consecutivas, ele **abre** e passa a recusar chamadas na hora, sem pagar o
timeout de novo. Depois de um tempo de espera, ele entra em **meio aberto** e
permite uma única chamada de teste: se ela funcionar, volta a fechar; se
falhar, reabre por mais um período.

```mermaid
stateDiagram-v2
    accTitle: Estados do circuit breaker
    accDescr: No estado fechado as chamadas passam e as falhas sao contadas. Ao atingir o limite, o circuito abre e recusa chamadas rapidamente. Depois do tempo de espera, uma unica chamada de teste entra em meio aberto; sucesso fecha o circuito e falha reabre.
    [*] --> Fechado
    Fechado --> Fechado: sucesso zera falhas
    Fechado --> Aberto: falhas consecutivas >= limite
    Aberto --> MeioAberto: passou o tempo de espera
    MeioAberto --> Fechado: chamada de teste funcionou
    MeioAberto --> Aberto: chamada de teste falhou
```

O disjuntor precisa de um **fallback** explícito: usar cache, responder
degradado ou devolver erro rápido. Ele não corrige a dependência; ele impede
que a falha dela consuma todos os workers e derrube o resto do serviço. O
limite de falhas e o tempo de espera são configuração de operação, medidos e
ajustáveis, não constantes mágicas.

## Exemplo executável

O exemplo abaixo usa tempo virtual e um gerador determinístico para mostrar
retry com jitter, idempotência e os três estados do disjuntor:

<InteractiveCodeSnippet
    src="code/mod26/falhas_retry.rs"
    allowExecute={true}
    allowEdit={true} />

Saída:

```text
retry: resultado=Ok("sku-3") tentativas=3 atrasos_ms=[64, 164]
retry esgotado: resultado=Timeout tentativas=4 atrasos_ms=[64, 164, 206]
idempotente: primeira=ok:inserir sku-1 abc segunda=ok:inserir sku-1 abc (cache) chamadas=2 aplicacoes=1
disjuntor apos falhas: permitidas=[0, 1] estado=Aberto { reabre_em_ms: 500 }
durante aberto bloqueada=true; apos espera probe=true estado=MeioAberto
apos sucesso: estado=Fechado
```

O que observar:

- **Retry:** a primeira tentativa falha, a segunda falha e a terceira devolve
  `Ok("sku-3")`. Os atrasos `[64, 164]` são o backoff com jitter; a versão sem
  jitter daria valores fixos e sincronizaria clientes.
- **Esgotamento:** com `max_tentativas = 4`, o laço faz só três esperas
  (`[64, 164, 206]`) e devolve `Timeout`; não existe uma quarta espera inútil.
- **Idempotência:** o serviço recebeu duas chamadas com a mesma chave
  `req-77`, mas registrou **uma** aplicação (`aplicacoes=1`). A segunda
  devolveu a resposta em cache; é isso que torna o retry seguro.
- **Disjuntor:** as duas primeiras chamadas passam e contam falhas; depois de
  duas falhas o estado vira `Aberto { reabre_em_ms: 500 }`. Em `t=100` uma
  chamada é bloqueada sem tocar na dependência; em `t=500` o estado passa para
  `MeioAberto` e libera um probe; o sucesso volta para `Fechado`.

## Erros comuns

| Erro | Efeito | Correção |
| --- | --- | --- |
| retry cego de operação não idempotente | dois `PUT`/`DELETE` com efeito duplicado | chave de idempotência no servidor e no cliente |
| usar `SystemTime` para medir timeout | NTP ajusta o relógio e o prazo dispara ou congela | `Instant` para intervalos; `SystemTime` só para timestamp |
| retry imediato sem backoff | sobrecarga maior e tempestade de retries | backoff exponencial + jitter + limite de tentativas |
| timeout curto demais em toda operação | falsos positivos em picos normais | deadline por operação + prazo propagado |
| disjuntor sem fallback | erro rápido sem plano para o cliente | cache, degradação explícita ou resposta de erro clara |
| abrir o disjuntor para sempre | dependência se recupera e continua bloqueada | `MeioAberto` com um probe e reabertura por tempo |
| ignorar o resultado de retry | erro escondido e cliente sem saber | devolver o último erro ou o resultado confirmado |

## Resumo

- Timeout é suspeita, não prova de falha; use deadline com `Instant` e propague
  o orçamento de tempo.
- Retry seguro combina chave de idempotência, backoff exponencial, jitter,
  limite de tentativas e orçamento.
- Circuit breaker protege o sistema quando a dependência está falhando, mas
  precisa de fallback e de configuração medida.
- No `armazem`, cada operação de escrita do lab recebe um `idem` e o cluster
  simulado usa a mesma ideia para não reaplicar requisições duplicadas.

Na próxima aula, a dúvida sobre ordem e tempo fica mais profunda: como comparar
eventos em máquinas que não compartilham um relógio confiável?
[Relógios, Lamport e HLC](./2-relogios-lamport-hlc.md).

<LessonComplete
    moduleId="rust-advanced-module-8"
    lessonId="1-falhas-timeout-retry"
/>
