---
sidebar_position: 13
sidebar_label: Projeto final
---

import LessonFigure from '@site/src/components/LessonFigure';

# Projeto final (opcional)

:::info[Opcional]
Este projeto não é exigido para o certificado do curso e não entra na contagem
de aulas. Faça quando terminar os dez módulos, ou antes, se quiser praticar a
integração completa.
:::

No desafio final da [trilha básica](../rust-basic/objetivo.md) você construiu
uma API de biblioteca com autores, livros e empréstimos, em um workspace com
domínio separado, SQLite, observabilidade e Docker. Aqui o domínio é o mesmo,
mas o alvo muda: o serviço precisa operar em produção, com usuários e papéis,
auditoria, importação em lote, mensageria confiável, Postgres, cache opcional
com Redis, testes avançados e desempenho medido.

As duas soluções de referência vivem no mesmo repositório
[Daniel-Dos/desafio-final-rust](https://github.com/Daniel-Dos/desafio-final-rust),
separadas em duas pastas:

- `basico/`: a solução do desafio da trilha básica;
- `intermediario/`: a solução de referência deste projeto.

O workspace acumulativo do `catalogo-api` em
[`lets-rust-codigo/intermediario/catalogo-api`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/intermediario/catalogo-api)
é outro artefato: mostra o estado final enxuto do projeto condutor da trilha,
no domínio `catalogo` (`item`, `nome`, `precoCentavos`), depois dos dez
módulos. Ele serve para consultar como as peças se encaixam; a solução
completa deste projeto final continua sendo `intermediario/`, com o domínio
`biblioteca` e os recursos extras (autores, livros, empréstimos, auditoria,
importação CSV e relatório).

Você não precisa começar do repositório de referência nem copiá-lo. Faça o seu
próprio projeto e use a solução apenas para comparar depois.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## O problema

Uma biblioteca de bairro quer substituir a planilha de empréstimos por um
serviço HTTP que outras pessoas possam usar com segurança. O sistema controla
os mesmos três recursos do desafio básico:

- **autor(es)**: quem escreveu cada livro;
- **livros**: o acervo, identificado por ISBN;
- **empréstimos**: quem levou qual livro e quando devolveu.

Agora entram também **usuários**, **papéis**, **auditoria**, **importação de
livros por CSV** e **notificações** de eventos de empréstimo.

O interessante continua não sendo o CRUD. É o conjunto de garantias ao redor
dele:

- um livro não pode ter dois empréstimos ativos ao mesmo tempo;
- duas requisições simultâneas de empréstimo não podem ambas ter sucesso;
- um ISBN repetido precisa ser recusado, não sobrescrito;
- a requisição só pode usar o que o papel do usuário permite;
- um empréstimo confirmado e a notificação dele não podem divergir;
- um evento repetido pelo broker não pode duplicar a notificação;
- uma falha de processamento pode ir para a DLQ sem perder o evento
  silenciosamente;
- a importação de um lote grande não pode bloquear o runtime;
- quando o cache cai ou fica lento, a API continua respondendo pelo banco;
- testes precisam ser determinísticos, inclusive para tempo e propriedades;
- uma tag precisa gerar imagem versionada, com smoke test e rollback possível;
- timestamps, logs e métricas precisam contar a mesma história.

</div>
<div className="col col--5 text--center">

<LessonFigure
    name="cargo"
    alt="Ferris ao lado de uma caixa de ferramentas do Cargo, representando um workspace Rust organizado em crates e camadas."
    caption="O projeto cresce em camadas e crates, mas o domínio continua pequeno e puro."
    size="small"
/>

</div>
</div>

## Diferenças em relação ao desafio básico

| Aspecto | Básico | Intermediário |
| --- | --- | --- |
| Banco | SQLite | Postgres 17 |
| Banco e migrações | `sqlx` com SQLite, migrations simples | `sqlx` 0.9, pool, transações, migrations versionadas e índice único parcial |
| Domínio | `biblioteca-core` puro | `biblioteca-core` puro, com macro de validação e erros tipados |
| Configuração | variáveis simples lidas no `main` | configuração tipada, precedência de fontes e segredos com `secrecy` |
| Autenticação | nenhuma | login com Argon2id e JWT HS256 |
| Autorização | nenhuma | papéis `admin`, `bibliotecario` e `leitor`, com `401` e `403` |
| Auditoria | não há | tabela de auditoria consultável por admin |
| Empréstimo | transação local | transação no Postgres + outbox transacional |
| Mensageria | não há | RabbitMQ com publisher confirm, DLQ, retry e inbox idempotente |
| Importação | não há | `POST /livros/importar` com CSV e relatório |
| Performance | funcional | benchmark com `criterion`, profiling, `rayon` e release com LTO |
| Cache | não há | Redis opcional com cache-aside, TTL+jitter, invalidação e fallback |
| Resiliência | não há | timeout, circuit breaker, bulkhead e degradação para o Postgres |
| Testes | unitários e integração básicos | `proptest`, tempo pausado, integração com Redis real e isolamento |
| Entrega | Docker + compose | CI com matriz e cobertura, release no GHCR por tag, smoke test e rollback |
| Observabilidade | logs, métricas e health | logs JSON correlacionados ao request id, métricas Prometheus, health e auditoria |
| Segurança de dependências | auditoria básica | `cargo deny check` no CI |
| Deploy | Docker + compose com SQLite | Docker multi-stage non-root + compose com Postgres, RabbitMQ e Redis |

O domínio não muda de propósito. Você reaproveita as regras de negócio que
aprendeu no básico, mas precisa colocá-las em um serviço que aguenta falhas,
concorrência e operação real.

## Arquitetura em camadas e composição

O projeto continua sendo um workspace com dois crates: `biblioteca-core`
(domínio puro) e `biblioteca-api` (HTTP, banco, mensageria e operação). A
diferença é que a API agora tem mais adaptadores, e a composição fica explícita
na borda.

A dependência anda em uma direção: `main` conhece `app`, que conhece `routes`,
que conhece `service`, que conhece `repo`. O `core` não conhece nenhuma camada
da API. Ele não importa `axum`, `sqlx`, `tokio` nem `serde`; responde apenas
perguntas de domínio, como "este ISBN é válido?" e "este livro está
disponível?".

| Camada | Responsabilidade | Pode depender de |
| --- | --- | --- |
| `main` e composition root | ler configuração, criar pool, conectar broker, registrar telemetria, iniciar API e workers e encerrar com shutdown gracioso | todas as camadas, `tokio`, `sqlx`, `lapin`, `tracing` |
| `app` | montar o `Router`, registrar `State`, middlewares, CORS, headers e fallback | `routes`, `axum`, `tower` |
| `routes` | handlers, extractors, autenticação, status HTTP, `Location` e conversão de erros | `dto`, `service`, `axum` |
| `service` | regras de negócio, orquestração, limites de transação, outbox, idempotência e conflitos | `core`, `repo`, traits de portas |
| `repo` | SQL com `sqlx`, `FromRow`, binds, paginação, transações, locks e queries verificadas quando disponíveis | `sqlx`, `core` |
| `dto` | tipos de entrada e saída com `serde`, validação de formato e conversão para o core | `core`, `serde` |
| `core` | entidades, erros de domínio, macro de validação e invariantes puras | `thiserror`, `chrono` |
| `messaging` | publisher, consumer, relay do outbox, inbox idempotente, retry e DLQ | `lapin`, `tokio`, `serde`, `repo` |
| `cache` | cache-aside Redis opcional, DTOs JSON, chaves versionadas, TTL, invalidação, breaker, bulkhead e fallback | `redis`, `serde_json`, `tokio` |

Essa separação permite testar as regras sem subir servidor nem banco, trocar o
broker por outro atrás de um trait e explicar um `409` olhando um único
arquivo. A composição explícita também deixa claro quais dependências cada
worker recebe: o relay não deve conhecer rotas HTTP, e o handler não deve
conhecer detalhes do `lapin`.

```mermaid
flowchart LR
    Cliente["Cliente HTTP"] -->|"Bearer JWT"| API["API axum"]
    API --> Auth["Extractor Autenticado e papeis"]
    Auth --> Rotas["Routes e DTOs"]
    Rotas --> Service["Service"]
    Service --> Core["biblioteca-core puro"]
    Service --> Repo["Repo sqlx"]
    Repo --> PG[("Postgres 17")]
    Service -.->|"cache-aside opcional"| Redis[("Redis 8")]
    Service -->|"mesma transacao"| Outbox[("outbox")]
    Outbox --> Relay["Relay outbox"]
    Relay -->|"publisher confirm"| MQ["RabbitMQ"]
    MQ --> Worker["Consumidor"]
    Worker --> Inbox[("inbox e notificacoes")]
    Worker -->|"falha apos retries"| DLQ["DLQ"]
    API --> Obs["tracing, request id, metricas e health"]
    Worker --> Obs

    subgraph Workspace["Workspace em camadas"]
        API
        Auth
        Rotas
        Service
        Core
        Repo
    end
```

## Requisitos funcionais

### Recursos e regras

Os recursos do acervo e as regras principais do básico continuam valendo:

1. **ISBN único.** Normalize removendo hífens e espaços, aceite ISBN com 10 ou
   13 dígitos e recuse repetido com `409`.
2. **Autor existente.** Criar ou atualizar livro com `autorId` inexistente é
   `422` com o campo no corpo do erro; id inexistente no path é `404`.
3. **Disponibilidade derivada.** Um livro está disponível quando não tem
   empréstimo ativo. Não guarde um booleano que possa divergir do histórico.
4. **Um empréstimo ativo por livro.** O segundo empréstimo ativo do mesmo livro
   devolve `409`, inclusive sob concorrência, garantido por índice único
   parcial no banco.
5. **Regras do empréstimo.** O livro precisa existir (`404`) e estar disponível
   (`409`). `leitor` é obrigatório, com espaços removidos e no máximo 120
   caracteres. `devolucaoPrevista` precisa estar no futuro e no máximo 60 dias
   à frente; fora disso, `422`.
6. **Devolução.** Só existe para empréstimo ativo e preenche `devolvido_em` com
   o instante UTC. Devolver um empréstimo já devolvido devolve `409`.
7. **Remoção com dependência.** Autor com livros e livro com qualquer
   empréstimo, ativo ou devolvido, devolvem `409`.
8. **Validação.** Campos vazios, tamanho máximo, ano fora da faixa, ISBN
   inválido, `leitor` vazio e data inválida geram `422` com a lista de campos
   problemáticos.
9. **Erros padronizados.** Todas as falhas de API usam
   `application/problem+json` (RFC 9457), com `type`, `title`, `status`,
   `detail`, `instance` opcional e `errors` para validação. Nunca exponha SQL,
   stack trace ou detalhe interno.

Entram agora três grupos de requisitos:

- **Autenticação e usuários.** `POST /auth/login` valida credenciais com
  Argon2id e devolve um JWT HS256 assinado com `jsonwebtoken` 12 e a feature
  `rust_crypto`. `POST /usuarios` e `GET /usuarios` são exclusivos de admin. O
  token carrega apenas dados necessários, como `sub`, `papel`, `iss`, `aud` e
  `exp`, e nunca contém senha ou PII desnecessária.
- **Papéis e proteção de rotas.** Existem os papéis `admin`, `bibliotecario` e
  `leitor`. Todas as rotas da biblioteca exigem `Authorization: Bearer`; o
  extractor `Autenticado` transforma token ausente, inválido ou expirado em
  `401`, e usuário autenticado sem permissão em `403`. As únicas rotas
  públicas são `POST /auth/login`, `/health/live` e `/health/ready`. `/metrics`
  exige admin.
- **Auditoria e importação.** `GET /auditoria` (admin) lista a trilha de
  auditoria com ator, ação, recurso, resultado e timestamp. `POST
  /livros/importar` recebe no **corpo da requisição** (`Content-Type:
  text/csv`) um CSV com cabeçalho `titulo,isbn,ano,autorId`, aplica as mesmas
  regras do cadastro e devolve um relatório com `importados`, `rejeitados` e
  `erros` (linha e motivo). Linhas inválidas ou duplicadas não derrubam o lote
  inteiro. O serviço lê o CSV em memória; não é preciso criar nem ler um arquivo
  `.csv` em disco.

### Permissões por rota

| Rota | Acesso | Sucesso |
| --- | --- | --- |
| `POST /auth/login` | público | 200 com token |
| `GET /health/live` | público | 200 |
| `GET /health/ready` | público | 200 ou 503 |
| `POST /autores`, `DELETE /autores/{id}` | admin ou bibliotecario | 201, 204 |
| `POST /livros`, `PUT /livros/{id}`, `DELETE /livros/{id}` | admin ou bibliotecario | 201, 200, 204 |
| `POST /livros/importar` | admin ou bibliotecario | 200 com relatório |
| `POST /emprestimos`, `POST /emprestimos/{id}/devolucao` | admin ou bibliotecario | 201, 200 |
| `GET /autores`, `GET /autores/{id}`, `GET /livros`, `GET /livros/{id}`, `GET /emprestimos`, `GET /emprestimos/{id}` | qualquer papel autenticado | 200 |
| `POST /usuarios`, `GET /usuarios`, `GET /usuarios/{id}`, `GET /auditoria` | admin | 201, 200, 200, 200 |
| `GET /metrics` | admin | 200 |

### Endpoints do acervo

| Método | Rota | O que faz | Sucesso |
| --- | --- | --- | --- |
| `GET` | `/autores` | lista autores com paginação | 200 |
| `POST` | `/autores` | cria autor | 201 |
| `GET` | `/autores/{id}` | busca autor por id | 200 |
| `DELETE` | `/autores/{id}` | remove autor sem livros | 204 |
| `GET` | `/livros` | lista livros com filtros de autor, disponibilidade e busca | 200 |
| `POST` | `/livros` | cria livro | 201 |
| `GET` | `/livros/{id}` | busca livro por id | 200 |
| `PUT` | `/livros/{id}` | atualiza livro | 200 |
| `DELETE` | `/livros/{id}` | remove livro sem empréstimos | 204 |
| `GET` | `/emprestimos` | lista empréstimos por status e livro | 200 |
| `POST` | `/emprestimos` | registra empréstimo de livro disponível | 201 |
| `GET` | `/emprestimos/{id}` | busca empréstimo por id | 200 |
| `POST` | `/emprestimos/{id}/devolucao` | registra devolução | 200 |

Os filtros continuam os do contrato JSON: `GET
/livros?autorId=&disponivel=&q=&limite=&offset=` e `GET
/emprestimos?status=ativo|devolvido&livroId=&limite=&offset=`. Listagens
paginadas devolvem array JSON, sem envelope; `limite` tem padrão 20 e máximo
100, `offset` tem padrão 0, e query inválida devolve `400`, não `422`.

### Status HTTP

| Status | Quando |
| --- | --- |
| 200 | leitura, atualização, devolução, login, importação e health ok |
| 201 | autor, livro, empréstimo ou usuário criado, com `Location` quando há recurso |
| 204 | remoção concluída |
| 400 | JSON sintaticamente inválido, path ou query com tipo errado, CSV vazio ou com cabeçalho inválido |
| 401 | token ausente, inválido, expirado ou credenciais inválidas no login |
| 403 | autenticado sem papel ou permissão para a rota |
| 404 | id inexistente no path |
| 409 | ISBN duplicado, livro indisponível, segundo empréstimo ativo, devolução repetida ou remoção com dependência |
| 415 | `Content-Type` incompatível com o endpoint |
| 422 | JSON válido que viola uma regra de domínio |
| 500 | falha inesperada, sem detalhe interno na resposta |
| 503 | readiness falhando por dependência indisponível |

## Requisitos técnicos por módulo

| Módulo da trilha | O que entra no projeto final |
| --- | --- |
| 01: Threads e sincronização | filas limitadas e backpressure no processamento em lote e nos workers; estado compartilhado com sincronização correta e sem bloquear o runtime |
| 02: Async e Tokio avançados | runtime multi-thread, `spawn`, `JoinSet`, `select!`, timeouts por tentativa, retry com backoff e jitter, canais do Tokio, semáforo para concorrência e `CancellationToken` no shutdown |
| 03: Macros | macro declarativa de validação no `biblioteca-core`, acumulando erros de campos antes de tocar no repositório |
| 04: Persistência avançada | Postgres 17 com `sqlx` 0.9, migrations versionadas, pool configurado, transações e isolamento, índice único parcial, `RETURNING`, mapeamento de SQLSTATE; queries verificadas em compilação são bem-vindas, com cache `.sqlx` ou banco no build |
| 05: Arquitetura e serde | domínio puro, camadas com responsabilidade clara, composition root, portas e adaptadores, DTOs com `serde`, configuração tipada com precedência e segredos com `secrecy`, erros por camada e Problem Details |
| 06: Mensageria | outbox transacional, relay com publisher confirm, RabbitMQ durável, DLQ, retry com backoff, inbox idempotente, `correlation_id`, poison message e shutdown gracioso |
| 07: Segurança | Argon2id, JWT HS256 com `jsonwebtoken` 12 e `rust_crypto`, extractor `Autenticado`, papéis, `401` e `403`, CORS por allowlist, headers de segurança, role de banco sem DDL, auditoria separada, logs sem PII, `cargo deny check` no CI |
| 08: Performance | importação CSV processada com `rayon` dentro de `spawn_blocking`, benchmark com `criterion`, perfil de alocações e clones, release com LTO, `codegen-units` e validação pós-otimização |
| 09: Cache, Redis e resiliência | cache-aside no catálogo com Redis opcional, chaves versionadas, JSON, TTL com jitter, invalidação depois do commit, listagens versionadas, timeout, circuit breaker, bulkhead, fallback para o Postgres, métricas de baixa cardinalidade e testes com Redis real |
| 10: Testes avançados e entrega contínua | `proptest` no domínio, testes com tempo pausado, integração com Postgres, RabbitMQ e Redis reais e isolamento por prefixo, CI com matriz, `cargo llvm-cov` e `cargo deny`, release por tag no GHCR com digest, OIDC, smoke test e rollback |

### Configuração e segredos

Leia a configuração por ambiente em uma struct própria, validada no startup.
Valores como `APP_ADDR`, `DATABASE_URL`, `RABBITMQ_URL`, `JWT_SECRET`,
`RUST_LOG` e origens de CORS devem ter padrões seguros quando fizer sentido, e
o processo precisa falhar cedo quando um segredo obrigatório estiver ausente.

`JWT_SECRET` e credenciais do banco ficam em `SecretBox` do `secrecy`: o tipo
protege `Debug` e zera a memória no drop. Lembre que `expose_secret()` continua
entregando o valor a quem chamar; não logue o retorno dele.

### Observabilidade

- Logs estruturados em JSON com `tracing`, span por requisição, `x-request-id`
  propagado ou gerado e campos explícitos; nunca inclua senha, token, cookie ou
  PII em log.
- Métricas Prometheus em `/metrics`, com contador, histograma e erros por rota
  usando `MatchedPath` para não estourar cardinalidade.
- `/health/live` não consulta dependências; `/health/ready` verifica as
  dependências configuradas e devolve `503` quando alguma falha.
- Auditoria em tabela própria, separada de log: ator, ação, recurso, resultado
  e timestamp, consultável por admin.

## Cache opcional e degradação graciosa

O catálogo é lido com mais frequência do que escrito. O cache entra só nas
leituras, com o Postgres como fonte de verdade:

- `GET /livros/{id}` e `GET /autores/{id}` usam cache-aside com chave
  versionada, como `biblioteca:v1:livro:{id}`, JSON e TTL base mais jitter;
- `GET /livros` e `GET /autores` usam a versão do catálogo na chave e TTL
  curto, para que uma escrita invalide as listagens sem enumerar chaves;
- criar, atualizar, remover, importar, emprestar e devolver invalidam depois
  do `COMMIT`, nunca antes;
- Redis é opcional: sem `REDIS_URL` o serviço usa só o Postgres. Com Redis
  lento ou fora do ar, timeout curto, circuit breaker, bulkhead e fallback
  consultam o banco e mantêm a API respondendo;
- `/health/ready` verifica Postgres e RabbitMQ, não Redis: um cache opcional
  fora do ar não deve tirar a instância da rotação;
- usuários, senhas e tokens nunca são cacheados, e logs de falha não expõem
  URL nem valor.

```mermaid
flowchart LR
    GET["GET /livros/:id"] --> ATIVO{"cache ativo?"}
    ATIVO -->|"sim"| R[("Redis")]
    ATIVO -->|"nao"| PG[("Postgres")]
    R -->|"hit"| OK["200 do cache"]
    R -->|"miss"| PG
    PG -->|"grava JSON com TTL e jitter"| R
    PG --> OK
    R -->|"timeout, breaker aberto ou erro"| PG
    ESCRITA["escrita ou emprestimo"] -->|"depois do COMMIT"| INV["DEL da chave + INCR da versao"]
    INV --> R
```

## Testes confiáveis e entrega contínua

O projeto não termina quando os testes passam uma vez na sua máquina. O que
separa uma demo de um serviço é conseguir repetir o resultado em CI e reverter
uma entrega com segurança:

- **Testes determinísticos**: relógio injetado, dados únicos por execução e
  isolamento. No Postgres, schema ou transação próprios; no Redis, prefixo
  único por execução e `DEL` seletivo, nunca `FLUSHDB`.
- **Propriedades**: `proptest` cobre normalização e tamanho de ISBN, limite de
  nome, título/ano e janela de prazo de empréstimo, com shrinking para
  contraexemplo mínimo.
- **Tempo pausado**: `#[tokio::test(start_paused = true)]` com a feature
  `test-util` testa circuit breaker, timeout e retry sem `sleep` real.
- **Integração real**: os testes de API e cache rodam contra Postgres,
  RabbitMQ e Redis reais quando as variáveis de ambiente existem; sem elas,
  são ignorados para que `cargo test --workspace` continue rápido.
- **Pipeline**: `fmt --check`, `clippy -D warnings`, testes em matriz de
  toolchain com serviços em health check, build de release, `cargo deny check`
  e cobertura com `cargo llvm-cov` publicada como artifact, com cache e
  permissões mínimas.
- **Entrega**: tag `intermediario-v*` gera imagem no GHCR com digest,
  provenance e SBOM. O deploy usa environment protegido, secrets e OIDC,
  aplica migração compatível, roda smoke test de readiness e aciona rollback
  para o digest anterior em falha. O que depende do ambiente de destino fica
  documentado como exemplo/manual.

## Fluxo de empréstimo com outbox e inbox

O caminho crítico é o empréstimo. Verificar disponibilidade em uma query e
inserir em outra transação abre uma janela para duas requisições simultâneas
terem sucesso. A correção combina transação no Postgres, índice único parcial
e outbox gravado no mesmo commit.

```mermaid
sequenceDiagram
    autonumber
    participant Cliente
    participant API as API axum
    participant DB as Postgres
    participant Relay as Relay outbox
    participant MQ as RabbitMQ
    participant Worker as Consumidor
    participant Inbox as Inbox e notificacoes

    Cliente->>API: POST /emprestimos com Bearer
    API->>API: valida JWT, papel, DTO e regra de dominio
    API->>DB: BEGIN
    API->>DB: INSERT emprestimo ativo
    API->>DB: INSERT outbox emprestimo.criado
    API->>DB: COMMIT
    API-->>Cliente: 201 Created com Location
    loop polling ou aviso de novo evento
        Relay->>DB: SELECT outbox pendente com lock
        Relay->>MQ: publish com publisher confirm
        MQ-->>Relay: confirmacao do broker
        Relay->>DB: marca outbox como publicado
    end
    MQ->>Worker: entrega emprestimo.criado
    Worker->>Inbox: INSERT inbox com event_id unico
    alt event_id novo
        Worker->>Inbox: grava notificacao na mesma transacao
        Worker-->>MQ: ack
    else event_id repetido
        Worker-->>MQ: ack sem duplicar notificacao
    end
    Note over MQ,Worker: falha apos N tentativas vai para a DLQ
```

O ponto importante é que o commit do empréstimo e o registro do evento são
atômicos: ou ambos existem, ou nenhum existe. Se o relay cair depois do commit
e antes do publish, o evento continua pendente na tabela e será publicado
quando o relay voltar. Se o broker entregar o mesmo evento duas vezes, o
`event_id` único no inbox faz o consumidor reconhecer a repetição e não criar
outra notificação. O `ack` só acontece depois do commit no banco; falhas
transitórias voltam para retry com backoff, e falhas persistentes vão para a
DLQ em vez de bloquear a fila principal.

## Requisitos de entrega

- **README.md** com problema, arquitetura, decisões, variáveis de ambiente,
  como rodar localmente e com Docker, endpoints, exemplos de `curl`, exemplos
  de login e limitações conhecidas.
- **ADRs** em `docs/adr/` registrando as decisões principais: banco, camadas,
  transação do empréstimo, outbox e inbox, autenticação, cache e resiliência,
  e deploy.
- **Documentação** em `docs/`: visão de arquitetura, requisitos, relatório de
  performance com baseline e resultado final, entrega contínua com o que é
  real e o que é exemplo/manual, e rubrica de autoavaliação.
- **Tag** `intermediario-v1.0` ou equivalente apontando para um commit com CI
  verde. Se usar outro nome, registre no README.
- **CI verde** rodando `cargo fmt --all -- --check`, `cargo clippy
  --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`
  e, quando viável, cobertura com `cargo llvm-cov`.
- **Release** por tag gerando imagem no GHCR ou registro equivalente, com
  referência por digest; deploy em ambiente protegido com smoke test e roteiro
  de rollback documentado.
- **Docker** multi-stage, imagem final sem toolchain, usuário non-root,
  `HEALTHCHECK` e `compose.yaml` com Postgres 17, RabbitMQ, Redis, volumes e
  health checks.

## Milestones

Não tente entregar tudo de uma vez. Cada milestone termina com o projeto
compilando, testado e documentado. Se parar no 3, já tem um serviço com
segurança e mensageria apresentável.

### 1. Fundação, Postgres e camadas

- [ ] criar o workspace com `edition = "2024"`, `resolver = "3"`,
      `rust-version = "1.100"` e toolchain fixada;
- [ ] criar `biblioteca-core` e `biblioteca-api`, com o core sem `axum`,
      `sqlx`, `tokio` nem `serde`;
- [ ] escrever as migrations de autores, livros, empréstimos, usuários,
      auditoria, outbox, inbox e notificações, com chaves estrangeiras e
      índices;
- [ ] criar o índice único parcial que impede dois empréstimos ativos para o
      mesmo livro;
- [ ] ler configuração tipada por ambiente, com `SecretBox` para segredos e
      falha rápida quando faltar valor obrigatório;
- [ ] configurar o pool do Postgres e aplicar migrations no startup ou no
      deploy, separando role migrador e role da aplicação;
- [ ] implementar a macro de validação no core e os DTOs com conversão para o
      domínio;
- [ ] montar `AppState`, composition root, `Router`, erro em Problem Details e
      as rotas de health.

**Pronto quando:** um banco vazio sobe com as migrations rodando duas vezes sem
erro, o core compila sem depender de HTTP nem banco, os health checks respondem
e a configuração recusa subir sem os segredos obrigatórios.

### 2. Segurança, CRUD e auditoria

- [ ] criar usuários com senha em hash Argon2id e papéis `admin`,
      `bibliotecario` e `leitor`;
- [ ] implementar `POST /auth/login` com JWT HS256, `jsonwebtoken` 12 e
      feature `rust_crypto`, validando `exp`, `iss`, `aud` e assinatura;
- [ ] implementar o extractor `Autenticado` e a autorização por papel,
      devolvendo `401` para token inválido e `403` para falta de permissão;
- [ ] proteger todas as rotas da biblioteca, deixar só login e health públicos
      e exigir admin em `/metrics`, `/usuarios` e `/auditoria`;
- [ ] implementar o CRUD de autores, livros, empréstimos e devolução com as
      mesmas regras e status do básico;
- [ ] implementar `POST /usuarios`, `GET /usuarios` e `GET /auditoria`;
- [ ] registrar auditoria de ações sensíveis, separada dos logs;
- [ ] configurar CORS por allowlist, headers de segurança, limite de corpo,
      binds em valores e role de banco sem DDL;
- [ ] garantir logs sem senha, token, cookie ou PII;
- [ ] cobrir os principais fluxos e os erros com testes de integração,
      incluindo ISBN duplicado, empréstimo concorrente, `401`, `403` e
      autorização de rotas.

**Pronto quando:** todas as rotas protegidas respeitam papéis, os status da
tabela estão cobertos por teste, a auditoria registra ator e ação sem vazar
PII, e o role da aplicação recebe `42501` ao tentar DDL.

### 3. Empréstimos transacionais e mensageria

- [ ] gravar empréstimo e evento de outbox na mesma transação, usando o índice
      único parcial para resolver concorrência;
- [ ] implementar o relay do outbox com polling ou aviso, lock para evitar
      publicação duplicada simultânea e marcação de publicado somente após o
      publisher confirm;
- [ ] configurar RabbitMQ com troca e fila duráveis, mensagens persistentes,
      prefetch, DLX e DLQ;
- [ ] implementar o consumidor com inbox idempotente: `event_id` único,
      notificação gravada na mesma transação e `ack` somente depois do commit;
- [ ] implementar retry com backoff e jitter para falhas transitórias e
      encaminhamento para DLQ após o limite;
- [ ] implementar shutdown gracioso da API, do relay e do consumidor com
      `CancellationToken`, drenando mensagens em voo e fechando pool e conexão;
- [ ] testar publicação repetida sem duplicar notificação, falha do broker
      sem perder outbox pendente, poison message na DLQ e encerramento limpo.

**Pronto quando:** o commit do empréstimo e o evento de outbox são atômicos,
uma repetição do broker não duplica notificação, nenhum evento pendente se
perde quando o relay reinicia e o shutdown não deixa mensagem em voo sem
tratamento.

### 4. Importação, performance e benchmark

- [ ] implementar `POST /livros/importar` para receber, no corpo da requisição
      (`Content-Type: text/csv`), um CSV com cabeçalho
      `titulo,isbn,ano,autorId`, aplicando as mesmas regras do cadastro sem
      ler nem gravar arquivo `.csv` em disco;
- [ ] devolver relatório com `importados`, `rejeitados` e `erros` por linha e
      motivo, sem abortar o lote inteiro por uma linha inválida;
- [ ] mover parse, validação e transformação CPU-bound para
      `spawn_blocking`, usando `rayon` somente onde o trabalho compensa;
- [ ] gravar os livros aceitos sem segurar transação durante o parse e sem
      bloquear workers do Tokio;
- [ ] criar benchmark com `criterion` para o pipeline de importação e salvar
      uma baseline;
- [ ] diagnosticar alocações e clones, trocar `String` por empréstimos, `Cow`
      ou capacidade quando fizer sentido, e medir de novo;
- [ ] configurar perfil de release com LTO adequado, `codegen-units` e
      `strip`, e um perfil de profiling com símbolos quando investigar;
- [ ] validar que total, rejeitados, checksum e conteúdo importado são iguais
      antes e depois da otimização.

**Pronto quando:** o benchmark é reproduzível e comparado com a baseline, a
importação devolve o relatório correto para lotes mistos, o resultado funcional
é idêntico depois da otimização e o release foi validado com medição.

### 5. Produção, observabilidade, Docker e documentação

- [ ] configurar `tracing` com logs JSON, span por requisição e `x-request-id`
      propagado ou gerado;
- [ ] instrumentar contador, histograma e erros por rota com `MatchedPath`;
- [ ] separar `/health/live` de `/health/ready`, com `503` quando dependência
      crítica falhar sem expor detalhe interno;
- [ ] escrever `Dockerfile` multi-stage, imagem final sem toolchain, usuário
      non-root e `HEALTHCHECK`;
- [ ] escrever `compose.yaml` com Postgres 17, RabbitMQ, volumes e health
      checks;
- [ ] escrever o README, os ADRs e os documentos de arquitetura, requisitos e
      performance com números do benchmark;
- [ ] documentar variáveis, limitações conhecidas e o que depende do ambiente.

**Pronto quando:** `docker compose up` deixa Postgres, RabbitMQ e API
healthy, o container não roda como root, os documentos permitem rodar e
entender o projeto sem perguntar nada a quem escreveu.

### 6. Cache, Redis e resiliência

- [ ] adicionar Redis ao compose com healthcheck e `REDIS_URL` opcional na
      configuração;
- [ ] implementar cache-aside em `GET /livros/{id}` e `GET /autores/{id}` com
      chave versionada, JSON e TTL base com jitter;
- [ ] versionar listagens e invalidar detalhe e listas depois do `COMMIT` em
      criar, atualizar, remover, importar, emprestar e devolver;
- [ ] aplicar timeout curto, circuit breaker, bulkhead e fallback para o
      Postgres em toda operação de cache;
- [ ] manter `/health/ready` sem Redis e registrar métricas de hits, misses,
      erros, fallbacks e estado do breaker sem vazar segredo;
- [ ] testar com Redis real e prefixo isolado, incluindo hit, miss,
      invalidação e fallback com Redis indisponível;
- [ ] registrar a decisão em um ADR de cache e resiliência.

**Pronto quando:** o serviço opera com e sem Redis, desligar o Redis não gera
`500` nem derruba o readiness, e as escritas nunca deixam leitura invalidada
por cache antigo.

### 7. Testes avançados, CI e entrega contínua

- [ ] adicionar `proptest` ao domínio para ISBN, validação e prazos;
- [ ] testar tempo simulado com `#[tokio::test(start_paused = true)]` e a
      feature `test-util` em circuit breaker, TTL ou timeouts;
- [ ] estruturar CI com jobs de `fmt`, `clippy`, testes em matriz e serviços
      reais de Postgres, RabbitMQ e Redis, com cache e permissões mínimas;
- [ ] rodar `cargo deny check` e publicar cobertura com `cargo llvm-cov` como
      artifact quando viável;
- [ ] criar workflow de release por tag que gere imagem no GHCR com digest,
      provenance e SBOM;
- [ ] configurar deploy de exemplo com environment, secrets e OIDC, smoke
      test de `/health/live` e `/health/ready` e rollback para o digest
      anterior;
- [ ] documentar o pipeline real, o que é exemplo/manual e o roteiro de
      rollback;
- [ ] criar a tag `intermediario-v1.0` em um commit com CI verde.

**Pronto quando:** `cargo test --workspace` passa sem serviços, os testes de
integração passam contra os serviços reais, a tag publica a imagem e o
rollback está documentado e testado no pipeline.

## Critérios de aceite

- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`
      e `cargo test --workspace` passam;
- [ ] `cargo deny check` passa no CI com `Cargo.lock` versionado;
- [ ] todos os endpoints e status combinados existem, com `Location` nas
      criações;
- [ ] listagens usam `limite` e `offset`, devolvem array JSON e recusam query
      inválida com `400`;
- [ ] ISBN duplicado é recusado pelo banco, não apenas por uma checagem em
      Rust;
- [ ] dois empréstimos concorrentes do mesmo livro resultam em um `201` e um
      `409`;
- [ ] o `core` não importa `axum`, `sqlx`, `tokio` nem `serde`;
- [ ] papéis e rotas respeitam a tabela de permissões, com `401` e `403`
      distintos;
- [ ] senhas usam Argon2id com salt aleatório e nunca aparecem em resposta ou
      log;
- [ ] JWT é HS256 com segredo forte, algoritmo fixo e validação de `exp`,
      `iss`, `aud` e `sub`;
- [ ] logs, auditoria e métricas são separados, e nenhum log contém senha,
      token, cookie ou PII;
- [ ] empréstimo e outbox são gravados na mesma transação, e o relay só marca
      publicado após publisher confirm;
- [ ] consumidor é idempotente por `event_id`, grava a notificação na mesma
      transação do inbox e só faz `ack` depois do commit;
- [ ] falhas persistentes chegam à DLQ e não travam a fila principal;
- [ ] shutdown gracioso drena API, relay e consumidor sem perder mensagem em
      voo;
- [ ] `POST /livros/importar` devolve `importados`, `rejeitados` e `erros` por
      linha, sem bloquear o runtime;
- [ ] benchmark com `criterion` tem baseline salva e comparação documentada;
- [ ] otimização mantém o resultado funcional e reduz o custo medido;
- [ ] `/health/live` não depende de banco nem broker, e `/health/ready`
      devolve `503` quando dependência crítica cai;
- [ ] imagem Docker roda como usuário sem privilégios e passa no healthcheck;
- [ ] cache é opcional: sem Redis ou com Redis fora do ar a API responde pelo
      Postgres, sem `500` e sem derrubar o readiness;
- [ ] escritas invalidam o cache somente depois do `COMMIT`, incluindo
      empréstimo e devolução;
- [ ] métricas de cache e breaker têm baixa cardinalidade e logs não expõem
      URL nem valor;
- [ ] `proptest` e um teste com tempo pausado passam sem relógio real;
- [ ] CI roda matrix com serviços reais, `cargo deny check` e cobertura
      publicada, e o release por tag publica a imagem com digest;
- [ ] smoke test e rollback estão documentados e ligados ao deploy de exemplo;
- [ ] README, ADRs e documentos de arquitetura, requisitos, performance e
      entrega estão no repositório;
- [ ] a tag `intermediario-v1.0` aponta para um commit com CI verde.

## Rubrica de autoavaliação

Dê 0, 1 ou 2 em cada critério, multiplique pelo peso e some. O máximo é 40.
Seja honesto: a rubrica serve para decidir o que revisar, não para ganhar
ponto.

| Critério | Peso | 0 | 1 | 2 |
| --- | --- | --- | --- | --- |
| Funcionalidade | 3 | faltam rotas ou regras do acervo | rotas principais funcionam | todos os fluxos, filtros e status funcionam |
| Autenticação e autorização | 2 | rotas abertas ou token sem validação | login e JWT funcionam, mas papéis vazam | `401`/`403` corretos, papéis aplicados e segredos protegidos |
| Arquitetura e domínio | 2 | lógica em `main.rs` | camadas existem, mas vazam | cada camada e recurso têm responsabilidade clara e core puro |
| Banco e consistência | 2 | sem constraints ou transação | constraints parciais | FK, índice parcial, transações e role sem DDL garantem as regras |
| Mensageria e idempotência | 2 | sem outbox ou evento fora da transação | publica, mas pode perder ou duplicar | outbox transacional, confirm, DLQ, retry e inbox idempotente |
| Performance | 1 | sem medição ou otimização sem baseline | benchmark existe, mas não foi comparado | baseline, profiling, `rayon` e release validados com resultado igual |
| Cache e resiliência | 2 | sem cache ou cache obrigatório que derruba a API | cache existe, mas falha em invalidação ou fallback | cache opcional com TTL, invalidação pós-commit, breaker, bulkhead e fallback |
| Testes avançados | 2 | só exemplos fixos e relógio real | tem propriedades ou tempo pausado, não ambos | `proptest`, tempo pausado, integração real isolada e determinística |
| Observabilidade e deploy | 1 | sem logs estruturados ou container | logs ou container, não ambos | traces, métricas, health, Docker non-root, compose, CI e release com rollback |
| Documentação | 1 | README mínimo | como rodar | decisões, ADRs, endpoints, exemplos, performance e limitações |

**Como ler a nota:**

- **0 a 19:** volte aos milestones 1 e 2. O problema é base, não polimento.
- **20 a 29:** projeto adequado. Revise os critérios com nota 0 e 1.
- **30 a 36:** bom domínio do conteúdo. Consolide mensageria, cache e testes.
- **37 a 40:** pronto para usar como portfólio e para ajudar outras pessoas.

## Como entregar

1. Crie um repositório próprio com a estrutura descrita nesta página e
   implemente os milestones. A solução de referência serve para comparar
   depois, não para começar.
2. Escreva o README: problema, decisões de arquitetura, variáveis de ambiente,
   como rodar, endpoints com exemplos de `curl` e limitações conhecidas.
3. Registre as decisões principais em `docs/adr/` e os documentos de
   arquitetura, requisitos e performance em `docs/`.
4. Garanta que o CI está verde, configure o release por tag (GHCR ou
   equivalente) e marque a entrega com a tag `intermediario-v1.0` ou nome
   documentado no README.
5. Opcional: publique o link na
   [Discussion do repositório do curso](https://github.com/Daniel-Dos/rust/discussions)
   ou abra uma [issue](https://github.com/Daniel-Dos/rust/issues) com o título
   `Projeto final intermediário: seu nome`. Não cole o código inteiro; link e
   um resumo bastam.

Não existe prazo nem envio obrigatório. O projeto é seu.

## Solução de referência

:::warning[Spoiler]
Tente chegar pelo menos ao milestone 3 antes de abrir a solução. Ler a
arquitetura pronta antes de modelar tira justamente a parte que ensina.
:::

- Repositório: [Daniel-Dos/desafio-final-rust](https://github.com/Daniel-Dos/desafio-final-rust)
- Pasta deste projeto:
  [intermediario](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario)
- Documentação da solução:
  - [README](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/intermediario/README.md)
  - [arquitetura](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/intermediario/docs/arquitetura.md)
  - [requisitos](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/intermediario/docs/requisitos.md)
  - [performance](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/intermediario/docs/performance.md)
  - [entrega contínua](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/intermediario/docs/entrega.md)
  - [rubrica](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/intermediario/docs/rubrica.md)
  - [decisões (ADRs)](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/intermediario/docs/adr)
- A solução do desafio básico fica na pasta
  [basico](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/basico).

<details>
<summary>O que a solução de referência mostra</summary>

A solução completa usa o mesmo workspace de dois crates com domínio puro,
camadas e composition root, Postgres 17 com `sqlx` e migrations, índice único
parcial para empréstimo ativo, login com Argon2id e JWT HS256, papéis e
auditoria, importação CSV com relatório, outbox transacional, relay com
publisher confirm, RabbitMQ com DLQ, consumidor com inbox idempotente e
retry, benchmark com `criterion`, release com LTO, cache Redis opcional com
circuit breaker e fallback, testes de propriedade e tempo pausado, CI com
matriz, `cargo llvm-cov` e `cargo deny`, logs JSON, métricas Prometheus,
health checks, Docker non-root, compose com Postgres/RabbitMQ/Redis, release
por tag no GHCR e roteiro de smoke test e rollback. Use como comparação depois
de implementar, não como ponto de partida.

</details>

## Extras opcionais

Escolha um ou dois, sem quebrar o que já funciona:

- adaptador SQS via Floci atrás do mesmo trait de publisher, mantendo o fluxo
  outbox e inbox;
- documentação OpenAPI com `utoipa` e Swagger UI em `/docs`;
- teste de carga com `k6` ou `oha`, com números e gargalos no README;
- rate limit por IP ou usuário com `tower` ou `tower-governor`;
- refresh token com rotação e revogação;
- read replica para consultas de leitura, com cuidado com consistência;
- tracing distribuído com exportação OTLP;
- exportação da auditoria em CSV e filtros adicionais na consulta;
- soft delete com histórico de remoções.

**Pronto quando:** o extra está documentado, testado e não altera o
comportamento dos milestones anteriores.

## Como continuar

Com o projeto concluído, você cobriu os dez módulos intermediários em um
serviço que junta concorrência, persistência, arquitetura, mensageria,
segurança, performance, testes e entrega contínua. O próximo passo é o
[certificado do curso intermediário](./certificado.md), que não depende deste
projeto.

Se quiser revisar o percurso, consulte a
[estrutura da trilha](./estrutura.md), a [ementa](./conteudo.md) e os módulos
[07](./rust-module-7/index.md), [08](./rust-module-8/index.md),
[09](./rust-module-9/index.md) e [10](./rust-module-10/index.md). O projeto final
opcional do básico continua disponível em
[desafio final da trilha básica](../rust-basic/objetivo.md) para comparar as
duas versões do mesmo domínio.

## FAQ

<details>
<summary>Preciso usar Postgres ou posso ficar no SQLite?</summary>

Postgres 17 é requisito deste projeto. Índice único parcial, SQLSTATE,
migrations e role sem DDL fazem parte do que os módulos intermediários
ensinam. SQLite foi o banco do desafio básico.

</details>

<details>
<summary>RabbitMQ é obrigatório?</summary>

Para o milestone 3 sim, porque o foco é outbox, publisher confirm, DLQ e inbox
idempotente com broker real. Se quiser trocar por SQS via Floci, faça isso
atrás de um trait de publisher e documente a decisão como extra.

</details>

<details>
<summary>Redis é obrigatório?</summary>

Não. O cache é uma dependência opcional: com `REDIS_URL` configurada, as
leituras usam cache-aside; sem ela, ou com Redis fora do ar, a API consulta o
Postgres e continua respondendo. O milestone 6 pede que você implemente e
teste esse caminho de degradação, porque é parte do que o módulo 09 ensina.

</details>

<details>
<summary>Preciso mesmo configurar deploy real no meu repositório?</summary>

Não. O que é avaliado é o pipeline e o roteiro: build de imagem por tag,
publicação em registro com digest, separação entre pipeline real e exemplo,
smoke test de readiness e rollback documentado. O deploy em um ambiente
específico depende de infraestrutura que você pode não ter; por isso o
exemplo pode ficar desligado até existir um environment com secrets.

</details>

<details>
<summary>Posso usar outro framework no lugar do axum?</summary>

Pode, mas o projeto foi desenhado para `axum` 0.8, que é o que o curso ensina.
Com outro framework, mantenha as camadas, os papéis e os critérios de aceite; a
solução de referência não vai bater arquivo a arquivo.

</details>

<details>
<summary>Docker é obrigatório?</summary>

Faz parte do milestone 5 e dos critérios de aceite. Se o ambiente não tiver
Docker, entregue o `Dockerfile` e o `compose.yaml` revisados e registre no
README que a execução foi validada fora do container. O projeto inteiro é
opcional de qualquer forma.

</details>

<details>
<summary>Quanto tempo leva?</summary>

Entre 80 e 120 horas para quem já terminou os dez módulos intermediários,
distribuídas em quatro a oito semanas. Os milestones 1 a 3 concentram a maior
parte do aprendizado; os milestones 4 a 7 cobrem performance, operação, cache
e entrega contínua.

</details>
