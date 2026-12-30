---
sidebar_position: 7
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 09

Você começou com um `HashMap` local e terminou com um cache Redis de verdade,
com chaves versionadas, TTL com jitter, invalidação na escrita, circuit
breaker, bulkhead, fallback para o Postgres, métricas e testes contra Redis
real. O mais importante não foi a velocidade: foi manter a API no ar quando o
cache falhou.

## O que você aprendeu

- Cache é uma cópia descartável. O Postgres continua sendo a fonte de verdade;
  se o Redis for apagado, a API só fica mais lenta.
- Cache-aside é o padrão base: leia do cache, no miss busque na fonte e grave;
  na escrita, faça commit e depois apague a chave.
- TTL limita o dado velho e libera memória. Jitter espalha as expirações e evita
  picos no banco.
- Invalide depois do commit. A remoção dentro da transação não participa do
  rollback e apagar antes do commit pode repopular valor antigo.
- Cache stampede se combate com jitter, single-flight e, entre réplicas, lock
  com `SET NX PX`.
- Cache negativo é um valor explícito com TTL curto; erro transitório nunca
  vira ausência cacheada.
- Redis é um servidor de estruturas em memória. `SET ... EX` define valor e
  TTL juntos; `INCR` é atômico; `HSET/HGETALL` guarda campos; `DEL` informa se
  removeu.
- Pipeline reduz idas e voltas, mas só é transação com `.atomic()`. Para
  read-modify-write, Lua roda atômico no servidor; chaves vão em `KEYS` e
  valores em `ARGV`.
- Chaves têm namespace, versão do formato, tipo, identificador normalizado e
  TTL. `v1` para `v2` é a migração simples de cache.
- Listagens usam TTL curto ou chave de versão do catálogo; filtros entram por
  allowlist e em ordem canônica.
- A falha do cache vira miss ou fallback, nunca `500`. Timeout curto protege o
  orçamento da requisição.
- Circuit breaker tem três estados, limite de falhas e tempo de espera. O lock
  do estado não atravessa `.await`.
- Bulkhead com `Semaphore` limita chamadas simultâneas e evita que uma
  dependência lenta consuma todos os recursos.
- Liveness é local; readiness exige o essencial. Redis opcional fora do ar não
  deve tirar a instância do balanceador.
- Métricas de cache usam hits, misses, erros, fallbacks e latência com baixa
  cardinalidade; SKU e payload ficam para log ou trace.
- Testes de cache rodam contra Redis real com prefixo único, limpam apenas o
  que criaram e cobrem também o caminho de falha.
- Redis precisa de `maxmemory` e `maxmemory-policy` explícitos. Persistência
  não transforma cache em fonte de verdade.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Por que a API não deve retornar erro quando o Redis está fora?</summary>

Porque o cache é uma dependência opcional para a correção. O Postgres continua
tendo a verdade e a leitura pode ir direto ao banco. Se cada leitura propagar
o erro do Redis com `?`, um cache criado para acelerar vira ponto único de
falha e derruba o serviço inteiro.

</details>

<details>
<summary>2. Qual a ordem correta na escrita com cache-aside?</summary>

Gravar no Postgres, fazer commit e depois apagar a chave no Redis. Se a
remoção falhar, registre o erro e deixe o TTL limitar a desatualização. Apagar
antes do commit permite que outra leitura grave o valor antigo no cache depois
da remoção.

</details>

<details>
<summary>3. Por que adicionar jitter ao TTL?</summary>

Para impedir que milhares de chaves criadas no mesmo instante expirem juntas e
provocar uma rajada de misses no banco. O jitter espalha as expirações em uma
janela pequena, mantendo o TTL médio próximo do desejado.

</details>

<details>
<summary>4. Qual a diferença entre um pipeline comum e `.atomic()`?</summary>

O pipeline comum envia vários comandos em uma ida e volta, mas outros clientes
podem intercalar comandos no servidor. `.atomic()` envolve o bloco em
`MULTI/EXEC`, garantindo que o grupo execute sem intercalação. Ainda assim, erro
de um comando não faz rollback dos anteriores; para read-modify-write, prefira
Lua.

</details>

<details>
<summary>5. Quando o circuit breaker passa de aberto para meio aberto?</summary>

Quando o tempo de espera configurado (`aberto_ate`) vence. Nesse momento uma
chamada de teste é permitida. Se ela der certo, o circuito volta a fechado; se
falhar, volta a aberto por mais um período de espera.

</details>

<details>
<summary>6. Por que uma leitura de produto pode cair para o banco, mas o login não pode ter fallback para o cache?</summary>

Porque a leitura de produto tem uma fonte de verdade completa no Postgres, que
é o fallback seguro. Já a autenticação depende do banco para verificar
credencial e emitir token; não existe cópia segura no cache do catálogo. Se o
banco de autenticação falhar, a resposta correta é `503`, não um cache
possivelmente velho.

</details>

<details>
<summary>7. Por que o readiness não deve exigir o Redis opcional?</summary>

Porque readiness controla se a instância recebe tráfego. Se o Redis opcional
falhar e todas as réplicas saírem do balanceador, o serviço cai de verdade,
mesmo com o fallback no Postgres funcionando. O Redis fora deve gerar métrica e
alerta de degradação, não remover a instância do ar.

</details>

<details>
<summary>8. Como testar cache sem apagar dados de outros testes?</summary>

Use um prefixo único por teste ou processo, por exemplo `teste:{pid}:...`, crie
e remova apenas as chaves desse prefixo com `DEL`, e nunca use `FLUSHDB` ou
`KEYS *`. Para o caminho de falha, use uma porta fechada com timeout curto.

</details>

## Checklist do módulo

- [ ] li as aulas 1 a 5 e rodei os exemplos;
- [ ] escolho entre cache-aside, read-through, write-through e write-behind;
- [ ] defino TTL com jitter e invalido depois do commit;
- [ ] uso chaves com namespace, versão, tipo e identificador normalizado;
- [ ] trato listagens com TTL curto ou versão do catálogo;
- [ ] cache negativo tem TTL curto e não grava erro transitório;
- [ ] conecto ao Redis com `ConnectionManager` e uso comandos, pipeline e Lua;
- [ ] aplico timeout, circuit breaker, bulkhead e fallback;
- [ ] falha do cache vira miss ou fallback, nunca `500`;
- [ ] meço hits, misses, erros e fallbacks com baixa cardinalidade;
- [ ] testes usam Redis real com prefixo único e limpam o que criaram;
- [ ] completo o laboratório (opcional) com as saídas esperadas.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| produto antigo volta após `PUT` | invalidação antes do commit ou corrida leitor/escritor; invalide depois e limite com TTL |
| API devolve `500` com Redis fora | cache tratado como obrigatório; converta falha em miss ou fallback |
| requisição travada por segundos | sem timeout no cliente ou na chamada; configure `ConnectionManagerConfig` |
| circuit breaker nunca fecha | meio aberto sem chamada de teste ou estado preso; use `Instant` e transição correta |
| `future is not Send` | `MutexGuard` vivo durante `.await` no breaker; solte o lock antes |
| hit ratio baixo após deploy | chaves versionadas ainda frias; aguarde warm-up e compare com a linha de base |
| memória do Redis estourando | sem `maxmemory-policy` ou TTL longo demais; configure política e revise TTL |
| teste falha em CI | serviço Redis não subiu ou `REDIS_URL` ausente; configure o container no workflow |
| teste apaga dados de outro teste | `FLUSHDB` ou prefixo genérico; use prefixo único e `DEL` seletivo |
| payload sensível no log | valor JSON inteiro registrado; logue chave, resultado e duração |
| Redis usado como fila | perda de mensagem e falta de ack; use RabbitMQ ou SQS do Módulo 06 |
| lock nunca liberado | chave sem `PX` ou liberada por outro dono; use valor de dono e compare-and-delete |

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-middle-module-9"
    moduleName="Módulo 09: Cache, Redis e resiliência"
/>

## O que vem depois

O Módulo 10: Testes avançados e entrega contínua está disponível (veja o
[índice do módulo](../rust-module-10/index.md)) e fecha a trilha intermediária,
usando o cache e a resiliência deste módulo nos testes de integração e na
entrega. O [projeto final opcional](../projeto-final.md) integra tudo em um
serviço em produção, com Postgres, segurança, mensageria, cache e performance
medida, e não bloqueia o certificado. Consulte também a
[ementa](../conteudo.md), a [estrutura da trilha](../estrutura.md) e o
[certificado do curso intermediário](../certificado.md).

Até a próxima!
