---
sidebar_position: 5
sidebar_label: 5. Observabilidade e testes
---

import LessonFigure from '@site/src/components/LessonFigure';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';

# Observabilidade e testes

## Objetivo

- medir hits, misses, erros, fallbacks e estado do circuit breaker;
- usar `tracing` no cache sem vazar valor, segredo ou PII;
- separar liveness de readiness e explicar a degradação ao operador;
- testar cache e fallback contra Redis real com prefixo isolado;
- operar o Redis com `maxmemory-policy`, monitoramento de eviction e limites.

<LessonFigure
    name="quadro-negro"
    alt="Ferris diante de um painel com contadores de acerto, erro e fallback do cache, anotando métricas para operar o serviço."
    caption="O que não é medido não é operado: hit, miss e erro precisam aparecer."
    size="small"
    align="right"
/>

Um cache pode melhorar a latência e, ao mesmo tempo, esconder um problema: se
o hit ratio caiu de 90% para 20%, o banco está recebendo muito mais carga e a
API piora sem devolver erro. Se o circuit breaker abre e ninguém percebe, a
operação fica degradada por horas. Observabilidade aqui é transformar esses
estados em números e logs úteis.

## O que medir

Para cada operação de cache, conte pelo menos:

- **hits** e **misses**, para calcular o hit ratio;
- **erros** de conexão, timeout ou serialização;
- **fallbacks** para o banco ou cache local;
- **latência** do Redis em milissegundos, separada da latência do banco;
- **evictions** do Redis, que indicam memória pequena ou TTL longo demais;
- **estado do circuit breaker**, aberto/fechado/meio aberto.

Métricas em Prometheus ou em um endpoint `/metrics`, como no Módulo 10 do
básico, usam labels de baixa cardinalidade. Nunca coloque o SKU ou a chave
completa em um label: milhões de valores explodem a memória do sistema de
métricas. Se precisa investigar um SKU específico, use log estruturado ou
trace, não métrica.

O exemplo abaixo mede hits, misses, erros e fallbacks e simula o Redis fora do
ar com timeout curto:

<InteractiveCodeSnippet
    src="code/mod29/cache-metricas.rs"
    allowExecute={false}
    allowEdit={false} />

Saída:

```text
1a busca: miss, veio do banco
2a busca: hit, preco=12990
redis indisponivel: fallback no banco
metricas: hits=1 misses=1 erros=1 fallbacks=1
```

O hit ratio desse exemplo é `1 / (1 + 1) = 50%`. Em produção, alerte quando o
hit ratio de uma chave quente cair muito em relação à linha de base e quando a
taxa de erros ou o tempo em circuito aberto subir. Compare sempre com a carga
do banco: um hit ratio menor pode ser esperado logo após um deploy ou uma
importação em massa que versionou as chaves.

## Logs e tracing sem vazamento

O log do cache deve responder qual operação, qual resultado e quanto tempo
levou, sem registrar o valor inteiro. No Módulo 07 você aprendeu a usar
`#[instrument(skip(...))]` e campos explícitos; aqui o cuidado é o mesmo:

```rust showLineNumbers
tracing::info!(
    chave = %sku,
    resultado = if hit { "hit" } else { "miss" },
    duracao_ms = elapsed.as_millis() as u64,
    "cache de produto"
);
```

Um valor JSON completo pode conter PII ou dado que muda de formato; não
coloque o payload no log. Em caso de erro do Redis, registre o tipo do erro e
a chave sem senha. Se a URL de conexão aparecer em algum log, mascare a senha
como no Módulo 07.

## Health checks de novo

O Módulo 10 do básico já trouxe `/health` e o Módulo 06 mostrou prontidão e
encerramento. A regra para o cache é:

- **liveness** continua local e barato, sem dependência externa;
- **readiness** verifica o Postgres, que é essencial, e pode informar o estado
  do Redis como detalhe opcional;
- o Redis fora do ar não torna a instância `not ready`, porque a API consegue
  atender com fallback;
- exponha `cache: degraded` ou uma métrica de breaker aberto para o operador.

Assim um incidente no Redis gera alerta e carga maior no Postgres, mas não tira
todas as réplicas do balanceador.

## Testes com Redis real

Mock de Redis esconde exatamente o que mais falha: TTL, serialização, chaves
erradas, reconexão e comportamento quando a porta está fechada. Teste contra um
Redis real em container, como o laboratório do Módulo 06 faz com SQS e
Postgres. Quatro regras tornam os testes seguros e repetíveis:

1. leia `REDIS_URL` do ambiente, com padrão local;
2. use um **prefixo único** por teste ou por processo, por exemplo
   `teste:{pid}:...`, para não colidir com outros testes nem com dados reais;
3. apague apenas as chaves criadas pelo teste, nunca `FLUSHDB`;
4. teste também o caminho de falha com uma porta fechada e timeout curto.

O teste abaixo cobre hit/miss/invalidação e o caminho de Redis fora do ar:

<InteractiveCodeSnippet
    src="code/mod29/redis-teste.rs"
    allowExecute={false}
    allowEdit={false} />

Rode com:

```bash showLineNumbers
REDIS_URL=redis://127.0.0.1:6379/ cargo test --test redis-teste
```

Saída esperada:

```text
running 2 tests
test redis_fora_vira_erro_tratado ... ok
test cache_hit_miss_e_invalidacao ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

Para testar TTL de verdade, use um TTL de 1 segundo, aguarde um pouco mais que
isso e confirme o `None`. Evite sleeps longos: TTL em produção pode ser largo,
mas o teste de expiração precisa de um valor curto e determinístico. Em CI,
suba o Redis como serviço do workflow ou use `testcontainers`, sempre com
prefixos únicos por job.

## Operação do Redis

O Redis é memória. Sem política de memória, ao encher ele recusa escritas e o
cache passa a falhar. Configure um limite e uma política explícita:

```bash showLineNumbers
redis-cli CONFIG GET maxmemory maxmemory-policy
redis-cli CONFIG SET maxmemory-policy allkeys-lru
```

- **`maxmemory`** limita a memória do processo; acompanhe `used_memory` e
  `mem_fragmentation_ratio` em `INFO memory`;
- **`allkeys-lru`** remove qualquer chave pela recência; **`volatile-lru`** só
  remove chaves com TTL. Se todo cache tem TTL, as duas funcionam; escolha uma
  e documente;
- **`evicted_keys`** em `INFO stats` mostra quantas chaves saíram por falta de
  memória. Eviction alta com hit ratio baixo indica cache pequeno ou chaves
  demais;
- **persistência** (`RDB`/`AOF`) é para o Redis como banco, não transforma o
  cache em fonte de verdade. Se o volume reiniciar vazio, a API precisa apenas
  ficar mais lenta;
- **não use Redis como fila durável** neste curso. Para mensageria, use
  RabbitMQ ou SQS do Módulo 06.

Monitore também conexões (`connected_clients`), latência e `blocked_clients`.
Um script Lua longo ou `KEYS *` aparece como pico de latência e bloqueio.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| métrica com milhares de labels | SKU virou label | use label de operação/resultado e log para detalhe |
| hit ratio não aparece | só contou hits ou só misses | conte os dois na mesma operação |
| valor sensível no log | payload inteiro registrado | logue chave, resultado e duração |
| teste apaga dados de outro teste | `FLUSHDB` ou prefixo genérico | prefixo único e `DEL` apenas do que criou |
| teste de TTL lento | TTL de produção no teste | use TTL curto e espere só o necessário |
| CI falha sem Redis | serviço não subiu no workflow | configure o container/serviço e `REDIS_URL` |
| Redis recusa escrita sob carga | `maxmemory` atingido sem política | configure `maxmemory-policy` e monitore eviction |
| API sai do ar com Redis cheio | erro de cache propagado como `500` | trate erro como miss/fallback |
| alerta dispara em todo deploy | hit ratio cai por chaves versionadas | compare com a linha de base e aguarde warm-up |

## Resumo

- Meça hits, misses, erros, fallbacks, latência, evictions e estado do breaker.
- Labels de métrica têm baixa cardinalidade; SKU e payload ficam para log ou
  trace.
- Liveness é local; readiness exige o essencial e trata o Redis como opcional.
- Testes de cache usam Redis real, prefixo único, limpeza pontual e caminho de
  falha.
- Opere o Redis com `maxmemory`, política de eviction explícita e monitoramento
  de memória; o cache nunca é fonte de verdade.

Agora é hora de juntar tudo em um laboratório executável:
[Laboratório](./6-laboratorio.md).

<LessonComplete
    moduleId="rust-middle-module-9"
    lessonId="5-observabilidade-testes"
/>
