---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: cache com degradação graciosa em quatro etapas

<div className="row">
<div className="col">

**Objetivo:** construir um cache de catálogo em memória e depois no Redis,
invalidar na escrita, sobreviver à queda do Redis com circuit breaker e
fallback, e fechar com métricas e isolamento de testes em quatro etapas
cumulativas.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco anotando acertos e erros de cache em um quadro, ao lado de um servidor Redis e de um banco Postgres."
    caption="Quatro etapas: memória, Redis, resiliência e observabilidade."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Fundamentos de cache](./1-cache-fundamentos.md);
- [Redis na prática](./2-redis-comandos.md);
- [Cache distribuído no catálogo](./3-cache-distribuido.md);
- [Resiliência e degradação](./4-resiliencia-falhas.md);
- [Observabilidade e testes](./5-observabilidade-testes.md).

Suba o Redis 8 em container e exporte a URL:

```bash showLineNumbers
docker run --name catalogo-redis -d -p 6379:6379 redis:8-alpine
export REDIS_URL=redis://127.0.0.1:6379/
```

Se o container já existir, use `docker start catalogo-redis`. O passo 1 e o
passo 3 não usam Redis; o passo 2 e o passo 4 usam. Confira o servidor com
`docker exec catalogo-redis redis-cli ping`.

Crie a crate de exercício:

```bash showLineNumbers
cargo new mod9-lab --bin
cd mod9-lab
```

Substitua o `Cargo.toml` gerado por:

```toml showLineNumbers
[package]
name = "mod9-lab"
version = "0.1.0"
edition = "2024"

[dependencies]
tokio = { version = "1", features = [
    "macros", "rt-multi-thread", "sync", "time",
] }
redis = { version = "1.8", features = [
    "tokio-comp", "connection-manager",
] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

Crie `src/bin` e copie cada código inicial para `src/bin/passo-N.rs`, resolva
e rode:

```bash showLineNumbers
cargo run --bin passo-1
cargo run --bin passo-2
cargo run --bin passo-3
cargo run --bin passo-4
```

Os passos 2 e 4 apagam apenas as chaves que criaram, então podem rodar várias
vezes com a mesma saída. O fluxo das quatro etapas:

```mermaid
flowchart LR
    M["1. Cache em memoria com TTL"] --> R["2. Redis cache-aside em JSON"]
    R --> F["3. Timeout, breaker, bulkhead e fallback"]
    F --> O["4. Metricas e isolamento de testes"]
    O --> OK["Concluido"]
```

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-intermediario-modulo-9" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Cache em memória" default>

  **Objetivo:** implementar cache-aside em memória com TTL, contagem de hit e
  miss e invalidação sobre um repositório falso do catálogo.

  **Tarefas:**

  1. Modele `Produto` com `sku` e `preco_centavos` e um `Repositorio` com
     `SKU-010` (12990), `SKU-020` (8990) e `SKU-030` (24990), contando cada
     consulta.
  2. Implemente `CacheMemoria` com TTL de 60 segundos, `HashMap` de entradas e
     contadores `hits` e `misses`.
  3. Busque `SKU-010` duas vezes: a primeira deve ser miss com `db=1`; a
     segunda, hit com `db=1`.
  4. Busque `SKU-020` (miss, `db=2`), invalide `SKU-010` e busque de novo
     (miss, `db=3`).
  5. Imprima o total de `hits` e `misses`.

  **Dica:** a entrada guarda o `Instant` de expiração; se estiver expirada,
  remova antes de buscar na fonte. A invalidação apaga a chave e a próxima
  busca repopula o cache.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod29/lab/passo-1-cache-memoria.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 1: cache em memoria
  SKU-010: miss preco=12990 db=1
  SKU-010: hit preco=12990 db=1
  SKU-020: miss preco=8990 db=2
  SKU-010 invalidado
  SKU-010: miss preco=12990 db=3
  hits=1 misses=3
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod29/lab/passo-1-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-2" label="2 · Redis e invalidação">

  **Objetivo:** trocar o cache local por Redis real, gravar o produto em JSON
  com TTL e provar que a escrita no repositório invalida a chave.

  **Tarefas:**

  1. Conecte com `Client::open` e `get_connection_manager`, lendo `REDIS_URL`
     com padrão `redis://127.0.0.1:6379/`.
  2. Use a chave `lab9:passo2:produto:{sku}` e `SET EX` com TTL de 120
     segundos.
  3. Busque `SKU-010` duas vezes: miss com `db=1`, depois hit com `db=1`.
  4. Atualize `SKU-010` no repositório para 14990, apague a chave com `DEL` e
     busque de novo: miss com `db=2` e preço 14990.
  5. Confirme que o `TTL` da chave está entre 1 e 120 e remova a chave no fim.

  **Dica:** o `DEL` devolve `usize`; imprima quantas chaves foram removidas.
  Não use `FLUSHDB`, porque o mesmo Redis pode ter outros dados.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod29/lab/passo-2-redis-cache.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 2: cache distribuido com redis
  SKU-010: miss preco=12990 db=1
  SKU-010: hit preco=12990 db=1
  update SKU-010 preco=14990, chave removida=1
  SKU-010: miss preco=14990 db=2
  ttl restante valido: true
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod29/lab/passo-2-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-3" label="3 · Resiliência">

  **Objetivo:** envolver a chamada ao cache com timeout, circuit breaker,
  bulkhead e fallback para o banco quando o cache falha.

  **Tarefas:**

  1. Implemente `CircuitBreaker` com estados `Fechado`, `Aberto` e
     `MeioAberto`, limite de 2 falhas e espera de 40 ms.
  2. Simule um `CacheInstavel` cujos dois primeiros `get` falham após 5 ms.
  3. Envolva o `get` em `tokio::time::timeout` de 20 ms; nas duas falhas,
     registre o fallback no banco (`db=1` e `db=2`).
  4. Na terceira chamada, o circuito deve estar aberto e recusar sem chamar o
     cache; o fallback vai ao banco (`db=3`).
  5. Aguarde 50 ms, faça a quarta chamada em meio aberto (sucesso) e confirme
     que o circuito voltou a fechado.
  6. Crie um `Semaphore` de 2 vagas, ocupe as duas e prove que a terceira
     tentativa é recusada.

  **Dica:** não segure o `Mutex` do estado enquanto executa a operação
  assíncrona. O `Instant` de abertura determina quando o estado pode passar a
  meio aberto; só uma chamada de teste deve ser permitida nesse estado.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod29/lab/passo-3-resiliencia.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 3: resiliencia
  chamada 1: erro no cache (timeout) -> fallback banco preco=12990 db=1
  chamada 2: erro no cache (timeout) -> fallback banco preco=12990 db=2
  chamada 3: circuito aberto -> fallback banco preco=12990 db=3
  chamada 4: meio aberto, cache ok preco=Some(12990)
  circuito final: Fechado
  bulkhead: 2 chamadas simultaneas permitidas, terceira=false
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod29/lab/passo-3-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>

  <TabItem value="passo-4" label="4 · Observabilidade e testes">

  **Objetivo:** medir hits, misses, erros e fallbacks, simular Redis fora do
  ar e isolar as chaves de teste com prefixo próprio.

  **Tarefas:**

  1. Implemente `MetricasCache` com contadores atômicos de hits, misses, erros
     e fallbacks.
  2. Faça uma busca miss de `SKU-030` no Redis, grave o produto no cache e faça
     uma segunda busca hit; confirme `hits=1`, `misses=1`.
  3. Tente conectar em `redis://127.0.0.1:1/` com timeout de 200 ms, registre
     erro e fallback e confirme os contadores.
  4. Use o prefixo `lab9:passo4:{pid}`, crie uma chave de teste, remova com
     `DEL` e confirme que apenas uma chave foi removida.
  5. Limpe as chaves criadas pelo processo no fim.

  **Dica:** o prefixo com `std::process::id()` evita colisão entre execuções.
  Métricas usam contadores `AtomicU64`; o detalhe do SKU fica no log, não no
  label da métrica.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod29/lab/passo-4-observabilidade.rs"
      allowExecute={false}
      allowEdit={false} />

  **Saída esperada:**

  ```text
  passo 4: observabilidade e isolamento
  SKU-030: miss preco=24990 db=1
  SKU-030: hit preco=24990 db=1
  redis indisponivel: erro=1 fallback=1
  metricas: hits=1 misses=1 erros=1 fallbacks=1
  chave de teste removida: 1
  ```

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod29/lab/passo-4-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>
  </TabItem>
</Tabs>

## Validação final

Rode a sequência completa com o Redis de pé:

```bash showLineNumbers
cargo run --bin passo-1
cargo run --bin passo-2
cargo run --bin passo-3
cargo run --bin passo-4
```

Confira:

- o passo 1 termina com `hits=1 misses=3`;
- o passo 2 mostra `chave removida=1`, preço novo 14990 e
  `ttl restante valido: true`;
- o passo 3 fecha o circuito após a quarta chamada e recusa a terceira vaga
  do bulkhead;
- o passo 4 imprime `hits=1 misses=1 erros=1 fallbacks=1` e remove a chave de
  teste;
- rode o passo 2 e o passo 4 duas vezes seguidas: a saída deve ser a mesma.

## Critérios de aceite

- [ ] os quatro passos compilam sem warnings e rodam sem intervenção;
- [ ] o passo 1 não consulta o repositório no hit e repopula após invalidar;
- [ ] o passo 2 grava JSON com TTL, invalida na escrita e limpa a chave;
- [ ] o passo 3 abre o circuito após duas falhas, testa em meio aberto e
      fecha no sucesso;
- [ ] o bulkhead recusa a terceira chamada simultânea;
- [ ] o passo 4 registra hit, miss, erro e fallback e usa prefixo único;
- [ ] nenhum teste usa `FLUSHDB` nem `KEYS *`.

## Erros comuns

| Sintoma | Causa | Correção |
| --- | --- | --- |
| passo 2 falha em conectar | Redis não subiu ou `REDIS_URL` errada | `docker start catalogo-redis` e confira `redis-cli ping` |
| `ttl restante valido: false` | chave sem `EX` ou já removida | use `set_ex` e confira o TTL antes do `DEL` |
| circuito não abre | falhas não chegam ao limite ou estado não é compartilhado | conte falhas no mesmo breaker e feche o lock antes do `.await` |
| quarta chamada continua rejeitada | tempo de espera não passou ou estado não virou meio aberto | aguarde mais que `espera` e teste `Instant::now() >= aberto_ate` |
| `Some(12990)` vira `None` no passo 3 | `CacheInstavel` não foi recuperado | dois primeiros `get` falham; os seguintes retornam o preço |
| métricas sempre zero | contadores não são compartilhados ou não são incrementados | use `Arc<MetricasCache>` e incremente em cada caminho |
| chave de teste removida=0 | prefixo diferente entre criar e apagar | monte a chave com `cache.chave()` nos dois lugares |
| saída muda entre execuções | sobrou chave antiga de teste | apague as chaves do prefixo no fim e evite `SET NX` sem limpeza |

## Aplicando no `catalogo-api`

No workspace real, o cache é um adapter fora do domínio, e a resiliência é uma
camada em volta do cliente Redis:

```text
catalogo/
└── crates/
    ├── catalogo-core/
    │   └── src/produto.rs          # dominio e porta ProdutoRepository
    └── catalogo-api/
        ├── src/
        │   ├── cache_produto.rs    # Redis: JSON, TTL, jitter e DEL
        │   ├── resiliencia.rs      # timeout, breaker, bulkhead
        │   ├── repositorio_pg.rs   # fonte de verdade e fallback
        │   └── main.rs             # composition root e metricas
        └── tests/
            └── cache_integracao.rs # Redis real, prefixo por teste
```

Checklist de integração:

- [ ] o domínio não importa `redis` nem conhece TTL;
- [ ] cache-aside com chave versionada e TTL com jitter;
- [ ] escrita grava no Postgres e invalida a chave depois do commit;
- [ ] timeout curto no cliente e na chamada do cache;
- [ ] circuit breaker com limite e espera configuráveis e estado observável;
- [ ] bulkhead limita chamadas simultâneas ao Redis;
- [ ] falha do cache vira miss ou fallback, nunca `500`;
- [ ] liveness e readiness não dependem do Redis opcional;
- [ ] métricas de hit, miss, erro e fallback com baixa cardinalidade;
- [ ] testes com Redis real, prefixo único e limpeza pontual;
- [ ] Redis com `maxmemory` e `maxmemory-policy` definidos e monitorados;
- [ ] nenhum segredo ou PII no valor cacheado nem nos logs.

## Desafio extra (opcional)

1. Implemente o cache negativo (`ValorCache::Ausente`) com TTL de 30 segundos
   e teste que um SKU inexistente não consulta o banco na segunda chamada, mas
   volta a consultar depois do TTL.
2. Troque o contador de versão das listagens por uma chave
   `catalogo:v1:versao` incrementada no `PUT` e meça o hit ratio antes e depois
   de uma importação em massa.
3. Adicione um teste de concorrência com `tokio::join!` em que duas buscas do
   mesmo SKU disparam ao mesmo tempo no miss e meça quantas vezes o
   repositório foi consultado; depois implemente single-flight com `SET NX PX`.

<LessonComplete
    moduleId="rust-middle-module-9"
    lessonId="6-laboratorio"
/>

O módulo fecha com revisão, quiz e certificado: [Conclusão](./7-conclusao.md).
