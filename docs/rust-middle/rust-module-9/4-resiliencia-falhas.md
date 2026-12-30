---
sidebar_position: 4
sidebar_label: 4. Resiliência e degradação
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Resiliência e degradação

## Objetivo

- tratar o cache e as dependências externas como falhas previsíveis;
- aplicar timeout curto e orçamento de tempo antes de consultar o fallback;
- implementar circuit breaker com estados fechado, aberto e meio aberto;
- limitar concorrência com bulkhead e escolher o fallback certo;
- separar liveness de readiness para o Redis fora do ar não derrubar a API.

<LessonFigure
    name="seguranca"
    alt="Ferris segurando um escudo entre a API e um servidor Redis instável, protegendo a consulta ao banco."
    caption="Dependência instável precisa de fronteira: timeout, breaker e fallback."
    size="small"
    align="right"
/>

Um cache é uma dependência externa. Toda dependência externa falha: a rede
oscila, o container reinicia, a senha expira, o servidor fica lento. Se cada
leitura do `catalogo-api` fizer `redis.get(...).await?`, o Redis se torna um
ponto único de falha e um cache pensado para acelerar acaba derrubando o
serviço. Resiliência aqui é aceitar que a dependência pode falhar e continuar
respondendo.

O Módulo 02 já cobriu timeout por tentativa, retry com limite, backoff e
jitter. Este módulo não repete a teoria de retry: aplica aquelas peças ao cache,
adicionando circuit breaker, bulkhead e fallback.

## Timeout antes de tudo

A primeira defesa é não esperar para sempre. Configure timeouts curtos no
próprio cliente Redis e envolva a chamada em um `tokio::time::timeout` com o
orçamento da operação:

```rust showLineNumbers
use std::time::Duration;

let config = redis::aio::ConnectionManagerConfig::new()
    .set_connection_timeout(Some(Duration::from_millis(200)))
    .set_response_timeout(Some(Duration::from_millis(100)));

let client = redis::Client::open(url)?;
let con = client.get_connection_manager_with_config(config).await?;
```

Escolha o prazo pelo custo de fallback. Se o banco responde em 10 ms, esperar
2 segundos pelo cache é pior do que ir direto ao banco. Um orçamento típico de
cache fica entre 20 e 100 ms, ajustado com medição real do Módulo 08. O timeout
total da requisição HTTP precisa ser maior que a soma de cache e banco; senão
o cliente vê erro antes de o fallback terminar.

## Retry com critério

Retry no cache só faz sentido para erro transitório e com limite. Um `GET` é
idempotente, então repetir uma vez após alguns milissegundos pode ajudar em
uma reconexão. Já um script Lua que incrementa contador não deve ser repetido
às cegas: se o servidor executou e a resposta se perdeu, repetir pode contar
duas vezes. Para operações que não podem duplicar efeito, use idempotência no
valor ou no identificador, como no Módulo 06.

Quando o Redis está sobrecarregado, retry imediato piora a fila. Prefira
circuito aberto e fallback a insistir na dependência doente.

## Circuit breaker

O circuit breaker para de chamar uma dependência que está falhando, dando tempo
para ela se recuperar e evitando que cada requisição pague o timeout. Os três
estados são:

- **fechado:** chamadas passam; falhas consecutivas são contadas;
- **aberto:** chamadas são recusadas na hora durante um tempo de espera;
- **meio aberto:** depois do tempo de espera, uma chamada de teste é
  permitida; se der certo, o circuito fecha; se falhar, volta a abrir.

O limite e o tempo de espera são configurações de operação, não constantes
mágicas. Comece com algo como 5 falhas e 30 segundos, meça e ajuste. Também
vale logar a transição de estado e expor o estado atual como métrica: a aula 5
faz isso.

O exemplo abaixo implementa o breaker com `Mutex` e `Instant`, sem crate
externa, para o mecanismo ficar visível:

<InteractiveCodeSnippet
    src="code/mod29/circuit-breaker.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
chamada 1: falhou (timeout) -> fallback banco
chamada 2: falhou (timeout) -> fallback banco
circuito apos 2 falhas: Aberto
chamada 3: circuito aberto -> fallback banco
chamada 4 (meio aberto): Some("cache ok")
circuito apos sucesso: Fechado
bulkhead: 2 vagas ocupadas, terceira permitida=false
```

O lock do `Mutex` é segurado apenas para ler e mudar o estado. Ele nunca
atravessa o `.await`, regra que o Módulo 08 também reforça. Se o breaker for
compartilhado entre tasks, `Arc<CircuitBreaker>` resolve. Em produção, o
ecossistema oferece camadas de Tower como `tower-resilience`, mas entender o
estado e os limiares continua sendo necessário para configurar e observar a
biblioteca.

## Bulkhead

Bulkhead é a divisória do navio: um compartimento inundando não afunda os
outros. Em código, um `Semaphore` limita quantas chamadas simultâneas podem
entrar em uma dependência. Sem esse limite, uma lentidão no Redis faz todas as
tasks ficarem presas nele, esgotam o pool do banco usado pelo fallback e o
processo inteiro para.

Use `try_acquire_owned` quando preferir falhar rápido para o fallback, ou
`acquire` com timeout quando quiser esperar uma vaga por um curto período.
Dimensione as vagas pelo que a dependência aguenta e pelo número de workers do
runtime. O exemplo usa 2 vagas; a terceira chamada simultânea é recusada.

## Fallback e degradação graciosa

O fallback precisa ser decidido por operação:

| Operação | Dependência fora | Resposta |
| --- | --- | --- |
| Leitura de produto | Redis fora | busca no Postgres e responde normal |
| Leitura de listagem | Redis fora | busca no Postgres ou cache local curto |
| Escrita de produto | Redis fora | grava no Postgres; invalidação falha e TTL cobre |
| Login e autorização | Postgres fora | erro `503`, não há fallback seguro |
| Métricas e logs | coletor fora | não bloquear a requisição principal |

A regra é nunca deixar uma dependência opcional derrubar uma operação
essencial. O cache é opcional para a correção, então a falha dele vira um miss
ou um caminho alternativo. Segurança e banco não são opcionais: se o Postgres
cai, a API responde `503` com Problem Details, sem vazar o erro interno.

Degradação também pode ser **servir um cache local** por alguns segundos
quando o Redis está fora. Isso reduz a carga no banco e aceita mais
desatualização. Se escolher esse caminho, documente o TTL local e nunca o use
para invalidar o Redis.

## Health checks

Os dois checks têm papéis diferentes:

- **liveness:** o processo está vivo? Use só sinais locais, sem chamar o
  Redis nem o Postgres. Se falhar, o orquestrador reinicia o container.
- **readiness:** o processo consegue atender? Pode verificar Postgres. O Redis
  só deve entrar se a API não consegue operar sem ele. Como aqui ele é
  opcional, o Redis fora do ar não deveria deixar a instância `not ready`:
  senão todos os pods saem do balanceador e o serviço cai de verdade.

Exponha o estado do circuit breaker e a taxa de erros como métricas, não como
dependência do health check. Assim o alerta dispara, mas a API continua
servindo com degradação.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| requisição demora segundos quando Redis cai | sem timeout curto | configure `ConnectionManagerConfig` e `tokio::time::timeout` |
| Redis lento derruba todo o serviço | sem bulkhead | limite chamadas simultâneas com `Semaphore` |
| circuit breaker nunca reabre | estado meio aberto preso | use `Instant`, uma chamada de teste e transição de volta a aberto |
| `future is not Send` no breaker | `MutexGuard` atravessou `.await` | solte o lock antes de esperar a operação |
| retry piora a sobrecarga | retry imediato e sem limite | use backoff com jitter do Módulo 02 e abra o circuito |
| API não fica pronta com Redis fora | readiness exigindo Redis opcional | remova Redis do readiness; alerte por métrica |
| login devolve `200` com banco fora | fallback aplicado a operação essencial | só cache tem fallback; banco e auth falham com `503` |
| falha do cache vira erro `500` | `?` no adapter de cache | trate como miss e busque no banco |

## Resumo

- Cache é dependência opcional: falha dele vira miss ou fallback, não erro da
  API.
- Timeout curto e explícito protege o orçamento da requisição.
- Retry só para erro transitório e idempotente, com limite; o Módulo 02 já
  ensinou backoff e jitter.
- Circuit breaker tem três estados e recusa chamadas durante o tempo de espera.
- Bulkhead limita concorrência e impede que uma dependência lenta consuma todos
  os recursos.
- Liveness não chama dependências; readiness só exige o que é essencial.

Falta enxergar o que está acontecendo e provar que a degradação funciona:
[Observabilidade e testes](./5-observabilidade-testes.md).

<LessonComplete
    moduleId="rust-middle-module-9"
    lessonId="4-resiliencia-falhas"
/>
