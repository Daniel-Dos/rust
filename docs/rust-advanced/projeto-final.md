---
sidebar_position: 13
sidebar_label: Projeto final
---

import LessonFigure from '@site/src/components/LessonFigure';

# Projeto final (opcional)

:::info[Opcional]
Este projeto não é exigido para o certificado do curso e não entra na
contagem de aulas. Faça quando terminar os dez módulos avançados, ou antes,
se quiser praticar a integração completa do `armazem`.
:::

No [projeto final da trilha intermediária](../rust-middle/projeto-final.md)
você construiu o `catalogo-api`, um serviço HTTP com Postgres, mensageria,
cache e operação. Aqui o alvo é outro: o **`armazem`**, um serviço de
chave-valor com motor de armazenamento próprio, protocolo binário, WAL com
`mmap` e FFI, performance medida, cluster replicado e observabilidade.

O `armazem` não começa do zero: ele é o fio condutor dos dez módulos da
trilha avançada. Cada módulo entregou uma crate ou uma camada do sistema, e o
projeto final é a oportunidade de integrar tudo em um workspace coerente,
com testes determinísticos, documentação e uma demonstração executável.

As soluções de referência ficam em
[Daniel-Dos/desafio-final-rust](https://github.com/Daniel-Dos/desafio-final-rust):

- `basico/`: solução do desafio da trilha básica;
- `intermediario/`: solução do projeto final intermediário;
- [`avancado/`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/avancado):
  solução de referência deste projeto.

O workspace do Módulo 10 em
[`static/code/mod28/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod28/projeto)
já termina com o `armazem` integrado: `armazem-service` é a camada de
aplicação compartilhada, CLI e servidor usam a mesma composição, `armazem-obs`
instrumenta as operações reais, `armazem-fast` é o perfil padrão do WAL e
`armazem-cluster` com `armazem-dist` roda em cluster TCP de três processos em
`localhost`. A solução `avancado/` do desafio final consolida esse mesmo
serviço como entregável de portfólio, com README, ADRs, requisitos,
arquitetura, performance, operação e rubrica próprios. Use-a como referência
de comparação depois de implementar o seu projeto.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## O problema

Você precisa entregar um **motor de armazenamento em rede** que:

- guarda valores binários por chave textual, com tipos validados e erros
  previsíveis;
- atende uma CLI e um servidor TCP com protocolo binário versionado;
- sobrevive a quedas com WAL, `fsync`, segmentos e snapshot atômico;
- usa `unsafe` apenas onde há necessidade real e com contrato auditável;
- é rápido no caminho quente, com baseline preservado e benchmark
  reproduzível;
- coordena réplicas com quórum, leases, fencing e log em estilo Raft;
- distribui chaves com consistent hashing e permite rebalanceamento;
- é observável e operável: traces, métricas, SLO, logs, flags, health,
  degradação, caos e runbooks.

O interessante não é a interface `inserir`/`obter`. É o conjunto de garantias
ao redor dela:

- uma chave inválida não existe em lugar nenhum do sistema;
- uma escrita confirmada só volta depois da durabilidade configurada;
- um quadro malformado não vira pânico nem alocação gigante;
- um arquivo truncado ou corrompido é detectado antes de virar estado;
- um nó atrasado é recuperado por entradas ou snapshot sem perder dados;
- um líder antigo não sobrescreve o novo, mesmo depois de uma pausa longa;
- uma operação lenta não derruba a fila nem o readiness;
- um experimento de caos tem hipótese, métrica e reversão.

</div>
<div className="col col--5 text--center">

<LessonFigure
    name="cargo"
    alt="Ferris ao lado de um workspace com crates de domínio, armazenamento, protocolo, WAL, runtime, cluster e observabilidade conectadas em camadas."
    caption="O projeto final integra todas as peças da trilha avançada em um único serviço."
    size="small"
/>

</div>
</div>

## O que muda em relação ao projeto intermediário

Os dois projetos usam Rust 1.100, edition 2024, workspace e camadas com
domínio puro. O tipo de problema e as garantias mudam bastante:

| Aspecto | Projeto intermediário (`catalogo-api`) | Projeto avançado (`armazem`) |
| --- | --- | --- |
| Domínio | catálogo de produtos em HTTP | armazenamento chave-valor com estado binário |
| Persistência | Postgres com `sqlx` | WAL próprio, snapshot atômico, índice LSM e `mmap` |
| Concorrência | threads, Tokio, locks e atores | sharding, atomics, `unsafe` encapsulado e runtime próprio |
| Rede | HTTP com `axum` | TCP com protocolo binário, framing, handshake e half-close |
| Baixo nível | integração com banco e serviços | FFI com C, layout, `MaybeUninit`, `mmap` e `SIGBUS` |
| Performance | benchmark de importação | CRC32C SSE4.2, parsing zero-copy, SoA e benchmark contra baseline |
| Distribuído | mensageria com RabbitMQ | quórum, leases, fencing, Raft, snapshot e consistent hashing |
| Observabilidade | logs, métricas e health HTTP | traces W3C, spans, SLO, logs correlacionados e auditoria |
| Operação e caos | Docker, cache Redis e resiliência | máquina de estados de saúde, degradação, carga e caos determinístico |
| Infraestrutura local | Docker com Postgres, RabbitMQ e Redis | apenas Rust, sem serviços externos obrigatórios |

A dependência externa diminui, mas a complexidade interna aumenta. Em vez de
delegar transação e consenso a serviços prontos, você precisa entender e
testar o próprio motor.

## Arquitetura do workspace

O workspace é um conjunto de crates com dependências acíclicas. O
`armazem-core` define tipos, erros, métricas e a porta `Armazem`; as crates de
borda e adapters apontam para dentro. `armazem-cli` e `armazem-server` são
composition roots.

```mermaid
flowchart LR
    CLI["armazem-cli<br/>CLI local e admin"] --> SERVICE["armazem-service<br/>aplicação e composição"]
    SERVIDOR["armazem-server<br/>protocolo e modo cluster"] --> SERVICE
    SERVIDOR --> PROTO["armazem-proto v2"]
    SERVIDOR --> RUNTIME["armazem-runtime"]
    CLIENTE["armazem-client"] --> PROTO
    SERVICE --> CORE["armazem-core"]
    SERVICE --> STORE["armazem-store"]
    SERVICE --> IMPORT["armazem-import"]
    SERVICE --> PERSIST["armazem-persist"]
    SERVICE --> OBS["armazem-obs"]
    SERVICE --> CLUSTER["armazem-cluster"]
    SERVICE --> WAL
    SERVICE --> DIST["armazem-dist"]
    CLUSTER --> DIST
    STORE --> CORE
    IMPORT --> CORE
    PERSIST --> WAL["armazem-wal"]
    PERSIST --> FAST["armazem-fast"]
    PERSIST --> FFI["armazem-ffi"]
    PERSIST --> MMAP["armazem-mmap"]
    FAST --> WAL
    WAL --> FFI
    MMAP --> WAL
    RUNTIME --> MIO["mio"]
```

A tabela abaixo resume o papel de cada crate no estado final, com uma coluna
para o que ela não deve fazer:

| Crate | O que é | Responsabilidade | Não deve conhecer |
| --- | --- | --- | --- |
| `armazem-core` | domínio e contrato | `Chave`, `Valor`, erros, métricas e trait `Armazem` | store, CLI, protocolo, disco |
| `armazem-store` | adapter em memória | sharding, `Mutex` por shard, contadores e listagem por prefixo | rede, arquivo, runtime |
| `armazem-import` | ator de importação | fila limitada, backpressure, confirmação e dreno | detalhes de rota ou socket |
| `armazem-service` | camada de aplicação | composição única, observabilidade, saúde, flags, caos e importação | detalhes de socket, terminal ou formato do protocolo |
| `armazem-cli` | composition root | configuração tipada, comandos locais e administrativos, pronta e shutdown gracioso | detalhes internos de locks e WAL |
| `armazem-runtime` | runtime próprio | executor single-thread, reactor `mio`, timers, TCP readiness e `Sinal` | regra de negócio |
| `armazem-wal` | log durável | registro com CRC32C, segmentos, `fsync` e leitura estrita | servidor e protocolo |
| `armazem-persist` | store persistente | WAL, snapshot atômico, replay idempotente, índice LSM, `mmap` e perfil rápido | rotas e framing |
| `armazem-ffi` | wrapper C seguro | CRC32C e RLE atrás de API Rust segura | `unsafe` na API pública |
| `armazem-mmap` | leitura mapeada | `ArquivoMapeado` e `SegmentoMapeado` somente leitura | escrita no arquivo mapeado |
| `armazem-proto` | codec sans-I/O | cabeçalho de 16 bytes, opcodes de dados e admin, handshake, trace e payloads | socket, runtime e store |
| `armazem-server` | servidor TCP | modo local e cluster, sessão, fila limitada, timeouts, admin v2, shutdown e handlers | regra de negócio fora de `armazem-service` |
| `armazem-client` | cliente binário | framing, correlação por `id`, operações, admin, trace e paginação | detalhes internos do servidor |
| `armazem-fast` | caminho rápido | CRC32C com SSE4.2/fallback, parsing zero-copy e índice SoA usados pelo `persist` | quebrar o contrato do baseline |
| `armazem-dist` | primitivas distribuídas | relógios, rede simulada, quórum, lease, fencing e falhas usados pelo cluster | Raft e protocolo de aplicação |
| `armazem-cluster` | coordenação de cluster | log replicado, Raft por nó, snapshot, RPC TCP e consistent hashing | detalhes de terminal ou protocolo de cliente |
| `armazem-obs` | observabilidade e operação | tracing, métricas/SLO, logs, flags, saúde, carga e caos ligados ao serviço | acoplamento a coletor externo |

## Código e comandos da solução

A solução de referência vive em
[`desafio-final-rust/avancado`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/avancado).
Ela não depende de Docker, Postgres, Redis nem broker; para validar, basta a
toolchain Rust 1.100.

```bash showLineNumbers
cd desafio-final-rust/avancado
cargo check --workspace --all-targets
cargo test --workspace
```

A CLI usa o mesmo serviço de aplicação do servidor e permite exercitar
domínio, observabilidade, operação e encerramento gracioso sem abrir socket:

```bash showLineNumbers
printf 'inserir sku-1 abc\nobter sku-1\nprometheus\npronto\nflags\ncaos iniciar\nobter sku-1\ncaos parar\nencerrar\n' \
  | cargo run -q -p armazem-cli
```

O servidor local usa protocolo binário v2, perfil rápido de WAL e
observabilidade no caminho real. O cliente v2 consulta saúde, métricas,
importação e caos:

```bash showLineNumbers
cargo run -q -p armazem-server -- \
  --endereco 127.0.0.1:7878 --perfil rapido --data-dir /tmp/armazem-local
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 health
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 put sku-1 abc
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 metrics
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 import sku-2 def
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 caos-iniciar
cargo run -q -p armazem-client -- --endereco 127.0.0.1:7878 caos-parar
```

No modo cluster, cada processo tem um endereço de cliente, um endereço de
peer e o mesmo mapa de membros. O `health` mostra o líder e o termo; quem não
é líder recusa escrita com `INDISPONIVEL`:

```bash showLineNumbers
cargo run -q -p armazem-server -- \
  --endereco 127.0.0.1:8000 --cluster-id 0 \
  --cluster-peer 127.0.0.1:7000 \
  --cluster-membros 127.0.0.1:7000,127.0.0.1:7001,127.0.0.1:7002 \
  --data-dir /tmp/armazem-no-0
# repita para os ids 1 e 2 com portas e diretórios próprios
cargo run -q -p armazem-client -- --endereco 127.0.0.1:8000 health
```

O benchmark de performance usa o baseline `armazem-wal` como oráculo; o mesmo
perfil rápido está ativo no `persist` por padrão:

```bash showLineNumbers
cargo run --release -q -p armazem-fast --bin armazem-bench
```

Um recorte do serviço mostra como a borda conhece os adapters, mas o restante
do código só conhece a porta:

```rust showLineNumbers
let servico = Servico::abrir(ConfigServico {
    modo: ModoArmazenamento::Arquivo(dir),
    perfil_wal: PerfilWal::Rapido,
    ..ConfigServico::default()
})?;
let contexto = servico.contexto(traceparent)?;
servico.inserir_ctx(&contexto, chave, valor)?;
let prometheus = servico.metricas_prometheus();
```

O tracing e o caos também são contratos de dados testáveis sem coletor
externo, agora ligados ao decorator do serviço:

```rust showLineNumbers
let contexto = servico.contexto(Some(traceparent))?;
servico.inserir_ctx(&contexto, chave, valor)?;
servico.iniciar_caos(cenario_caos_padrao(), 42);
let resultado = servico.finalizar_caos()?;
assert!(resultado.requisicoes > 0);
```

## Requisitos funcionais e garantias

Os requisitos abaixo consolidam o que os dez módulos construíram. Eles são a
base da rubrica e dos critérios de aceite.

### Serviço e integração

- `armazem-service` é o composition root compartilhado pela CLI e pelo
  servidor; os dois usam a mesma configuração, saúde, observabilidade e caos.
- A CLI opera em memória, em arquivo ou no modo administrativo; o servidor
  atende protocolo v2, modo local e modo cluster em processos separados.
- `armazem-cluster` tem uma máquina de consenso por nó, com mensagens
  explícitas e snapshot; `ClusterRuntime` conecta os nós por TCP, persiste o
  diário em `armazem-wal` e aplica comandos confirmados no armazenamento local.
- O líder usa lease e fencing token de `armazem-dist`; testes de consenso
  usam rede simulada e quórum de `armazem-dist`.
- `armazem-obs` instrumenta as operações reais e o protocolo expõe `HEALTH`,
  `READY`, `METRICS`, `IMPORT`, `CAOS_INICIAR` e `CAOS_PARAR`.

### Domínio e API

- `Chave::nova` rejeita vazio, espaços e mais de 32 bytes; `Valor::novo`
  rejeita mais de 4096 bytes.
- Erros são tipos nomeados com `Display` e `Error`; erros públicos de porta
  usam `#[non_exhaustive]`.
- A porta `Armazem: Send + Sync` expõe `inserir`, `obter`, `remover` e
  `listar(prefixo)`; nenhum lock guard atravessa a API.
- Handles clonáveis compartilham estado com `Arc`; a escrita move valores e a
  leitura empresta a chave.

### Concorrência, importação e operação

- `ArmazemSharded` usa hash estável, shard independente, `Mutex` por shard e
  contadores atômicos `Relaxed` quando independentes.
- `Importador` usa canal limitado, confirmação por item, caminho bloqueante e
  caminho não bloqueante com `Sobrecarga`, e drena no encerramento.
- CLI valida configuração, expõe `saude`, `metricas`, `verificar` e
  `encerrar`, rejeita comandos após shutdown e devolve códigos de saída
  adequados.

### Protocolo e servidor

- Cabeçalho de 16 bytes com magic `ARMZ`, versão, opcode, flags, `id` e
  tamanho; todos os inteiros em big-endian.
- `HELLO`/`WELCOME` negociam a maior versão em comum; versão sem interseção
  gera erro estruturado e fecha a conexão.
- Opcodes `GET`, `PUT`, `DELETE`, `SCAN`, `IMPORT`, `HEALTH`, `READY`,
  `METRICS`, `CAOS_INICIAR`, `CAOS_PARAR`, `OK`, `VALOR`, `PAGINA` e `ERRO`;
  `SCAN` pagina com limite entre 1 e 64; v2 propaga `traceparent` por flag.
- Decodificador incremental aceita qualquer fragmentação, valida tamanho antes
  de alocar, rejeita bytes sobrando e trata EOF com bytes pendentes como
  truncamento.
- Servidor usa runtime próprio, sessão com máquina de estados, fila de escrita
  limitada, timeout de handshake/ociosidade/escrita e half-close; shutdown
  drena respostas antes de fechar.
- Cliente v2 expõe `health`, `ready`, `metrics`, `import`, caos e
  `traceparent` opcional.

### Persistência, baixo nível e performance

- WAL com cabeçalho de 20 bytes, LSN crescente, CRC32C sobre cabeçalho e
  payload, segmentos rotativos, `sync_data`/`sync_all` configuráveis e leitura
  que separa cauda truncada de corrupção.
- Snapshot atômico com temporário, `sync_all`, `rename`, sincronização do
  diretório, `ultimo_lsn` e checksum; replay idempotente descarta registros já
  cobertos.
- Índice LSM com memtable, SSTable imutável, índice esparso, tombstones e
  compactação que só remove tombstone seguro.
- `armazem-ffi` compila C local com `cc`, expõe CRC32C e RLE sem `unsafe` na
  API pública, valida limites e testa contra a implementação Rust.
- `armazem-mmap` expõe apenas `&[u8]`, trata arquivo vazio, valida limites
  antes de ler cabeçalhos e documenta o contrato de imutabilidade e `SIGBUS`.
- `armazem-fast` mantém resultado idêntico ao baseline: CRC32C SSE4.2 com
  fallback, parsing zero-copy e índice SoA; o perfil rápido está ativo no
  `persist` por padrão, com `--perfil baseline` como fallback; benchmark com
  aquecimento, amostras, mediana e `black_box`.

### Sistemas distribuídos

- `armazem-dist`: relógios Lamport/HLC, relógio manual, rede simulada com
  partição/atraso/descarte/duplicação, quórum `W + R > N`, leases com
  expiração/renovação e fencing token monotônico por chave.
- `armazem-cluster`: log replicado líder-seguidor com `commit_index` e
  `applied_index`; Raft por nó com termos, voto condicionado ao log
  atualizado, log matching, commit por maioria, renúncia, snapshot com
  checksum, compactação, recuperação e instalação em seguidor atrasado;
  consistent hashing com nós virtuais e plano de migração ordenado; RPC TCP
  entre processos no modo cluster do servidor.

### Observabilidade e operação

- `armazem-obs`: `traceparent` W3C válido, spans com pai/filho e status,
  amostragem determinística; histogramas e contadores, RED, SLO, orçamento de
  erro e burn rate; logs JSON correlacionados com redação de PII; auditoria
  separada; feature flags com rollout, override e kill switch; saúde com
  liveness/readiness, modos de degradação, limite de carga, drenagem e
  experimento de caos com hipótese de estado estável. Todos os sinais são
  emitidos pelo serviço nas operações reais e administrativas.

## Milestones

Não tente fazer tudo de uma vez. Cada milestone deve terminar com o workspace
compilando, os testes passando e a documentação da decisão registrada.

### 1. Fundação, API e operação

- [ ] criar o workspace com `armazem-core`, `armazem-store` e `armazem-cli`;
- [ ] implementar `Chave`, `Valor`, erros nomeados, `#[non_exhaustive]` e a
      porta `Armazem: Send + Sync`;
- [ ] implementar o adapter em memória com `Arc<Mutex<BTreeMap>>` e testes de
      contrato;
- [ ] validar configuração na borda, expor `saude` e `encerrar` e registrar
      códigos de saída;
- [ ] escrever uma ADR sobre fronteiras de crates e API pública.

**Pronto quando:** o core compila sem conhecer CLI ou store, a CLI executa os
comandos em memória, a configuração inválida falha antes de qualquer efeito
colateral e o shutdown recusa comandos novos.

### 2. Concorrência, sharding e importação

- [ ] trocar o lock único por `ArmazemSharded` com hash estável e `Mutex` por
      shard;
- [ ] adicionar métricas atômicas e snapshot de métricas sem segurar lock;
- [ ] criar `armazem-import` com fila limitada, confirmação por item e dreno;
- [ ] adicionar comandos `importar` e `metricas` à CLI;
- [ ] testar partição de shards, contenção, backpressure e `Sobrecarga`.

**Pronto quando:** a porta `Armazem` continua intacta, dois escritores
concorrentes não corrompem estado e a fila cheia gera recusa explícita sem
crescer memória.

### 3. Runtime, servidor e protocolo binário

- [ ] implementar `armazem-runtime` com executor, reactor `mio`, timers,
      `Sinal` e rede TCP assíncrona;
- [ ] implementar `armazem-proto` com cabeçalho de 16 bytes, codec incremental,
      handshake de versão, sessão e opcodes de dados e resposta;
- [ ] implementar `armazem-server` com fila limitada, timeout de handshake,
      ociosidade e escrita, half-close e shutdown gracioso;
- [ ] implementar `armazem-client` com correlação por `id` e paginação;
- [ ] testar fragmentação em qualquer tamanho de pedaço, truncamento, magic
      inválido, limite de quadro e versão sem interseção.

**Pronto quando:** cliente e servidor trocam `GET`, `PUT`, `DELETE` e `SCAN`
por TCP em porta efêmera, os testes de fluxo simulado cobrem todos os cortes e
o shutdown não perde resposta em voo.

### 4. WAL, snapshot, LSM e testes de crash

- [ ] implementar WAL com CRC32C, segmentos e `fsync` configurável;
- [ ] implementar snapshot atômico, replay idempotente e descarte seguro de
      segmentos cobertos;
- [ ] implementar índice LSM com memtable, SSTable, índice esparso,
      tombstones e compactação;
- [ ] integrar persistência à CLI e ao servidor (`--data-dir`, `verificar`,
      `--fsync`);
- [ ] testar injetando queda entre `write` e `fsync`, corte em todo o último
      registro e corrupção no meio do log.

**Pronto quando:** uma escrita confirmada sobrevive à reabertura, um arquivo
truncado só é tolerado na cauda do último segmento, corrupção no meio falha
com offset e o snapshot reduz o replay sem perder operações.

### 5. `unsafe`, FFI e `mmap`

- [ ] criar `armazem-ffi` com C local compilado por `cc`, `SAFETY` e API
      pública sem `unsafe`;
- [ ] criar `armazem-mmap` com `ArquivoMapeado` e `SegmentoMapeado` somente
      leitura, tratando arquivo vazio e limites;
- [ ] validar snapshot e segmentos por `mmap` na verificação e na subida do
      servidor (`--mmap`) antes de abrir para escrita;
- [ ] testar FFI contra o CRC Rust, fluxo RLE inválido, limite de tamanho,
      arquivo vazio, corte de cabeçalho e corrupção.

**Pronto quando:** o resto do workspace não precisa de `unsafe` para usar as
crates de baixo nível, os testes provam o contrato e o `mmap` nunca expõe
`&mut [u8]` nem `Mmap`.

### 6. Performance medida

- [ ] manter `armazem-wal` como baseline e criar `armazem-fast` com o mesmo
      contrato;
- [ ] implementar CRC32C SSE4.2 com detecção em runtime e fallback escalar;
- [ ] implementar parsing zero-copy do WAL e índice compacto SoA com busca
      binária;
- [ ] criar `armazem-bench` com aquecimento, amostras, mediana e `black_box`,
      falhando se o resultado divergir do baseline;
- [ ] ativar o perfil rápido no `persist` por padrão, com fallback baseline e
      teste de equivalência no mesmo diretório;
- [ ] registrar números de referência e explicar o método; testar que a
      versão rápida mantém o resultado funcional.

**Pronto quando:** o benchmark roda em release, a equivalência com o baseline
é verificada antes dos tempos e a otimização não altera CRC, registros nem
consultas.

### 7. Sistemas distribuídos I

- [ ] implementar `armazem-dist` com relógio manual, Lamport/HLC e rede
      simulada com partição, atraso, descarte e duplicação;
- [ ] implementar quórum `W + R > N`, versão de valor, idempotência por
      requisição e leitura de maior versão;
- [ ] implementar leases com expiração/renovação e fencing token monotônico
      validado pelo armazenamento;
- [ ] montar testes de partição, retry idempotente, líder antigo rejeitado e
      determinismo de cenário;
- [ ] usar lease e fencing token no líder real do cluster.

**Pronto quando:** minoria não confirma escrita, um nó fora ainda permite
quórum, um líder atrasado é rejeitado por token obsoleto e o mesmo cenário
produz sempre a mesma saída.

### 8. Sistemas distribuídos II

- [ ] implementar log replicado líder-seguidor com `commit_index` e
      `applied_index`;
- [ ] implementar Raft com termos, eleição, voto por log atualizado, log
      matching, commit por maioria e renúncia;
- [ ] implementar snapshot com checksum, compactação, recuperação e envio de
      snapshot mais sufixo a seguidor atrasado;
- [ ] implementar consistent hashing com nós virtuais e plano de migração
      ordenado;
- [ ] criar a máquina de consenso por nó, o runtime de cluster com RPC TCP e
      o diário WAL do Raft, integrado ao servidor em modo cluster;
- [ ] testar candidato desatualizado, partição do líder, termo maior,
      snapshot fora do aplicado, movimentação mínima de chaves e três servidores
      TCP replicando escritas e leituras.

**Pronto quando:** há no máximo um líder por termo, entradas confirmadas
sobrevivem à troca de líder, seguidores atrasados convergem, adicionar ou
remover membro move apenas a fatia esperada de chaves e três processos em
`localhost` elegem líder, replicam e recusam escrita fora do líder.

### 9. Observabilidade e operação no serviço real

- [ ] criar `armazem-service` como camada de aplicação compartilhada por CLI e
      servidor;
- [ ] integrar `armazem-obs` ao decorator de operações: `traceparent` W3C,
      spans, métricas RED/histogramas, SLO, logs redigidos, auditoria, flags,
      saúde, degradação, limite de carga, drenagem e caos;
- [ ] expor `HEALTH`, `READY`, `METRICS`, `IMPORT`, `CAOS_INICIAR` e
      `CAOS_PARAR` no protocolo v2 e no cliente binário;
- [ ] propagar `traceparent` pelo cabeçalho e registrar operações
      administrativas;
- [ ] ligar o `Importador` ao protocolo e à CLI pelo mesmo serviço.

**Pronto quando:** CLI e servidor usam a mesma composição, as métricas e os
logs correspondem às operações reais, o caos mede requisições reais do
serviço e o experimento é reproduzível e reversível.

### 10. Integração ponta a ponta e entrega

- [ ] escrever README, ADRs, documentos de arquitetura, requisitos,
      performance, operação e rubrica;
- [ ] testar CLI, servidor, protocolo v2, importação, caos e persistência com
      o perfil rápido e o baseline;
- [ ] testar cluster TCP com três processos, eleição, replicação, leitura nos
      seguidores, recuperação pelo diário e recusa de escrita fora do líder;
- [ ] garantir CI local com `cargo fmt --all -- --check`, `cargo clippy
      --all-targets -- -D warnings` e `cargo test --workspace`;
- [ ] revisar o diagrama de arquitetura contra os `Cargo.toml` e remover
      qualquer promessa que o código não cumpra;
- [ ] marcar a entrega com uma tag, por exemplo `avancado-v1.0`.

**Pronto quando:** todos os testes passam sem serviços externos, cada crate da
trilha tem consumidor no serviço ou no fluxo de operação e teste, o README
permite rodar local e em cluster e os diagramas correspondem ao código.

## Testes, benchmark e operação

O projeto final não termina quando compila. Ele precisa provar que as
garantias continuam valendo quando o ambiente piora:

- **Testes unitários e de contrato:** domínio, erros, store em memória,
  sharding, importação e operação.
- **Testes de protocolo sans-I/O:** qualquer tamanho de pedaço, múltiplos
  quadros em um `read`, truncamento em qualquer byte, magic inválido e
  tamanho acima do limite.
- **Testes de persistência e crash:** disco simulado, corte de cauda, CRC
  errado, LSN fora de ordem, snapshot e replay idempotente.
- **Testes determinísticos de cluster:** quórum, lease, fencing, eleição,
  candidato desatualizado, snapshot e rebalanceamento sem `sleep`.
- **Testes de observabilidade:** parse de `traceparent`, histograma,
  cardinalidade, SLO, redação de log, flags, máquina de estados e caos no
  serviço real.
- **Testes de integração:** CLI com serviço, servidor v2 com admin/import/trace,
  configuração cluster com três servidores TCP, eleição, replicação, leitura nos
  seguidores e recusa de escrita fora do líder.
- **Benchmark:** `armazem-bench` em release contra o baseline, com oráculo
  antes do cronômetro e mediana com `black_box`.

```mermaid
flowchart TD
    accTitle: Verificacao de uma entrega do projeto final
    accDescr: O desenvolvedor roda fmt, clippy e cargo test no workspace. Testes de contrato, protocolo, persistencia, cluster e observabilidade precisam passar sem servicos externos. Depois o benchmark em release confere equivalencia com o baseline e mede a razao. Por fim README, ADRs, docs e tag de entrega sao revisados.
    FMT["cargo fmt --check"] --> CLIPPY["cargo clippy -D warnings"]
    CLIPPY --> TEST["cargo test --workspace"]
    TEST --> BENCH["cargo run --release<br/>armazem-bench"]
    BENCH --> DOCS["README, ADRs e docs"]
    DOCS --> TAG["Tag de entrega"]
```

## Requisitos de entrega

- **README.md** com problema, arquitetura, decisões, comandos para compilar,
  testar, rodar CLI, servidor e benchmark, e limitações conhecidas.
- **ADRs** em `docs/adr/` registrando pelo menos: workspace e camadas, WAL e
  durabilidade, `unsafe`/FFI/`mmap`, performance contra baseline, cluster e
  observabilidade/caos.
- **Documentação** em `docs/`: arquitetura, requisitos, performance,
  operação/caos e rubrica de autoavaliação.
- **CI local verde:** `cargo fmt --all -- --check`, `cargo clippy
  --all-targets -- -D warnings` e `cargo test --workspace`.
- **Tag** `avancado-v1.0` ou nome documentado no README apontando para um
  commit com CI verde.
- **Sem serviços externos obrigatórios:** o projeto compila e testa com a
  toolchain Rust; Docker e coletores podem existir como extras documentados.

## Critérios de aceite

- [ ] `cargo check --workspace --all-targets`, `cargo fmt --all -- --check`,
      `cargo clippy --all-targets -- -D warnings` e `cargo test --workspace`
      passam;
- [ ] o domínio `armazem-core` não conhece store, CLI, runtime, protocolo,
      disco nem socket;
- [ ] CLI e servidor usam `armazem-service` como composição compartilhada;
- [ ] `--perfil rapido` e `--perfil baseline` produzem o mesmo estado no
      mesmo diretório de dados;
- [ ] protocolo v2 valida admin, import, trace e erros de saúde e sobrecarga;
- [ ] chaves e valores inválidos são recusados no construtor e erros públicos
      são tipados;
- [ ] escrita confirmada sobrevive à reabertura quando existe política de
      durabilidade configurada;
- [ ] CRC32C, snapshot e LSN detectam corrupção, truncamento de cauda e replay
      idempotente;
- [ ] `unsafe` está confinado em wrappers pequenos, com `SAFETY` e testes
      contra referência segura;
- [ ] servidor binário valida magic, versão, tamanho, fragmentação,
      truncamento, timeouts e half-close;
- [ ] `armazem-fast` mantém resultado idêntico ao baseline e tem benchmark
      reproduzível em release;
- [ ] quórum, lease e fencing impedem confirmação de minoria e escrita de
      líder antigo;
- [ ] Raft tem no máximo um líder por termo, só elege log atualizado, nunca
      sobrescreve entrada confirmada e roda em três processos TCP em
      `localhost`, com escrita aceita apenas no líder;
- [ ] snapshot cobre apenas estado aplicado, recupera por snapshot mais sufixo
      e coloca seguidor atrasado em dia;
- [ ] consistent hashing usa nós virtuais e move apenas a fatia esperada ao
      adicionar ou remover membro;
- [ ] tracing W3C propaga `trace_id` e amostragem pelo protocolo, métricas
      controlam cardinalidade e SLO calcula orçamento/burn rate;
- [ ] logs redigem dados sensíveis, auditoria é separada e feature flag tem
      rollout determinístico e kill switch;
- [ ] liveness não depende de dependência externa, readiness cai quando
      dependência obrigatória falta e a drenagem espera requisições em voo;
- [ ] experimento de caos tem hipótese de estado estável, injeção controlada
      no serviço real, observação por SLO e reversão;
- [ ] README, ADRs e documentos de arquitetura, requisitos, performance,
      operação e rubrica estão presentes e coerentes com o código.

## Rubrica de autoavaliação

Dê 0, 1 ou 2 em cada critério, multiplique pelo peso e some. O máximo é 40.
A rubrica serve para decidir o que revisar, não para ganhar ponto.

| Critério | Peso | 0 | 1 | 2 |
| --- | --- | --- | --- | --- |
| Domínio e API | 2 | campos públicos ou validação ausente | tipos existem, mas regras vazam | tipos validados, erros tipados, `#[non_exhaustive]` e porta limpa |
| Concorrência e sharding | 2 | lock global ou corrida | sharding existe, mas sem testes de contenção | shards, atomics, fila limitada e testes determinísticos |
| Runtime e protocolo | 2 | protocolo textual acoplado ao socket | codec existe, mas sem versão ou limites | runtime próprio, framing binário, handshake, sessão e testes de fluxo |
| Persistência | 2 | dados só em memória | WAL existe, mas snapshot ou replay falha | WAL CRC, `fsync`, segmentos, snapshot atômico, replay idempotente e LSM |
| `unsafe`, FFI e `mmap` | 2 | `unsafe` solto | wrappers existem, mas vazam detalhes | FFI encapsulada, `SAFETY`, testes contra baseline, `mmap` somente leitura |
| Performance | 1 | sem baseline | benchmark existe, mas sem oráculo | SSE4.2 com fallback, parsing zero-copy, índice SoA e benchmark com mediana |
| Sistemas distribuídos I | 2 | sem quórum ou lease | quórum existe, mas fencing ausente | quórum `W+R>N`, lease, fencing, relógios lógicos e testes de partição |
| Sistemas distribuídos II | 2 | log sem eleição | eleição existe, mas segurança frágil | termos, voto com log atualizado, commit seguro, snapshot e rebalanceamento |
| Observabilidade e operação | 2 | sem sinais ou health confundido | logs ou métricas parciais | tracing W3C, RED/SLO, logs redigidos, auditoria, flags, health, degradação e caos |
| Integração e testes | 2 | crates soltas ou testes instáveis | algumas crates integradas, sem ponta a ponta | serviço único, CLI e servidor compartilhados, cluster TCP, observabilidade real, testes ponta a ponta e benchmark com oráculo |
| Documentação e entrega | 1 | README mínimo | como rodar e poucos docs | README, ADRs, arquitetura, requisitos, performance, operação, rubrica e tag |

### Como ler a nota

- **0 a 19:** volte aos fundamentos de arquitetura, persistência e testes. O
  problema é base, não polimento.
- **20 a 29:** projeto funcional. Revise os critérios com nota 0 ou 1.
- **30 a 36:** bom domínio do conteúdo. Consolide cluster, observabilidade e
  documentação.
- **37 a 40:** pronto para portfólio e para orientar outras pessoas.

## Como entregar

1. Crie um repositório próprio e implemente os milestones no seu ritmo. Use a
   solução de referência apenas para comparar depois.
2. Escreva o README com problema, decisões, comandos, exemplos de execução e
   limitações conhecidas.
3. Registre as decisões em `docs/adr/` e os documentos de arquitetura,
   requisitos, performance, operação e rubrica em `docs/`.
4. Garanta `fmt`, `clippy` e `cargo test --workspace` verdes, rode o
   benchmark em release e crie a tag `avancado-v1.0` ou nome documentado.
5. Opcional: publique o link na
   [Discussion do repositório do curso](https://github.com/Daniel-Dos/rust/discussions)
   ou abra uma [issue](https://github.com/Daniel-Dos/rust/issues) com o título
   `Projeto final avançado: seu nome`. Não cole o código inteiro; link e um
   resumo bastam.

Não existe prazo nem envio obrigatório. O projeto é seu.

## FAQ

<details>
<summary>Preciso de Docker, Postgres ou broker?</summary>

Não. O projeto avançado foi desenhado para rodar com Rust puro, testes
determinísticos e cluster TCP entre processos no `localhost`. Docker,
Prometheus, OpenTelemetry Collector ou brokers podem entrar como extras
documentados, mas não são requisitos para compilar nem rodar os testes.

</details>

<details>
<summary>Posso usar Tokio no lugar do runtime próprio?</summary>

Para aprender o conteúdo do Módulo 03, o ideal é construir e depurar o
runtime próprio, o reactor e o protocolo. Se você trocar Tokio no seu projeto
pessoal, mantenha os contratos de timeout, cancelamento, protocolo e testes e
documente a decisão como ADR.

</details>

<details>
<summary>Preciso implementar Raft de produção ou posso usar uma crate?</summary>

O objetivo didático é entender termos, eleição, log matching, commit e
snapshot implementando uma versão pequena com testes. Em um projeto de
produção, use uma crate consolidada de consenso e registre a decisão. No seu
projeto final, escolha um caminho e seja coerente com a rubrica.

</details>

<details>
<summary>O cluster precisa rodar em máquinas diferentes ou em localhost?</summary>

A solução de referência roda três processos em `localhost` com RPC TCP entre
peers, além dos testes determinísticos de consenso em memória. Em máquinas
diferentes o desenho é o mesmo, mas são necessários TLS, autenticação entre
peers e configuração real de rede; isso fica como extra documentado. O
importante é manter timeouts, eleição e recuperação testados.

</details>

<details>
<summary>Quanto tempo leva o projeto?</summary>

Entre 100 e 160 horas para quem concluiu os dez módulos avançados,
distribuídas em cinco a dez semanas. Os milestones 1 a 5 concentram a base de
arquitetura, protocolo e persistência; os milestones 6 a 10 cobrem baixo
nível, performance, cluster, operação e integração ponta a ponta.

</details>

<details>
<summary>Preciso entregar o projeto para receber o certificado?</summary>

Não. O certificado da trilha avançada não depende deste projeto. A entrega é
opcional e serve como portfólio e prática de integração.

</details>

## Solução de referência

:::warning[Spoiler]
Tente chegar pelo menos ao milestone 5 antes de abrir a solução. Ler a
arquitetura pronta antes de modelar tira a parte que mais ensina.
:::

- Repositório: [Daniel-Dos/desafio-final-rust](https://github.com/Daniel-Dos/desafio-final-rust)
- Pasta deste projeto:
  [avancado](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/avancado)
- Documentação da solução:
  - [README](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/avancado/README.md)
  - [arquitetura](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/avancado/docs/arquitetura.md)
  - [requisitos](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/avancado/docs/requisitos.md)
  - [performance](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/avancado/docs/performance.md)
  - [operação](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/avancado/docs/operacao.md)
  - [rubrica](https://github.com/Daniel-Dos/desafio-final-rust/blob/main/avancado/docs/rubrica.md)
  - [decisões (ADRs)](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/avancado/docs/adr)
- Workspace acumulativo do curso:
  [`static/code/mod28/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod28/projeto)

<details>
<summary>O que a solução de referência mostra</summary>

A solução reúne os dezessete crates do `armazem`: domínio e porta, store em
memória com sharding e importação, camada de aplicação compartilhada, CLI e
configuração, runtime próprio com reactor `mio`, WAL com CRC32C e snapshot,
índice LSM, wrapper FFI sobre C, leitura por `mmap`, codec binário v2 com
admin e trace, servidor local e cluster, cliente binário, perfil rápido no
`persist`, quorum/lease/fencing, Raft por nó com snapshot e RPC TCP entre
processos, consistent hashing e observabilidade/operação/caos no caminho real.
Os testes incluem três servidores TCP elegendo líder, replicando escrita e
recusando escrita fora do líder. Tudo roda sem Docker e sem serviços externos,
com README, ADRs, requisitos, arquitetura, performance, operação e rubrica.
Use como comparação depois de implementar, não como ponto de partida.

</details>

## Extras opcionais

Escolha um ou dois sem quebrar os requisitos principais:

- TLS e autenticação entre peers do cluster;
- repasse automático de escrita do seguidor para o líder atual;
- exportadores OTLP e endpoint HTTP Prometheus reais na borda do `armazem-obs`;
- snapshots incrementais ou compactação em níveis no índice LSM;
- PGO/BOLT documentado com ganho medido em release;
- Docker multi-stage e `compose.yaml` para servidor e coletor de métricas;
- benchmark comparando cenários de falha e recuperação;
- cliente com reconexão e timeout configurável por operação.

**Pronto quando:** o extra está documentado, testado e não quebra os
milestones anteriores.

## Como continuar

Com o projeto concluído, você percorreu os dez módulos avançados e integrou
arquitetura, concorrência, runtime, protocolo, persistência, baixo nível,
performance, sistemas distribuídos e operação em um único serviço. Se chegou
até aqui depois de percorrer também o básico e o intermediário, parabéns por
concluir todas as fases do curso. O próximo passo é o
[certificado do curso avançado](./certificado.md), que não depende deste
projeto.

Se quiser revisar o percurso, consulte a
[estrutura da trilha](./estrutura.md), a [ementa](./conteudo.md) e o
[Módulo 10](./rust-module-10/index.md).
