# Módulo 27: Sistemas distribuídos II (replicação, consenso e rebalanceamento)

Códigos espelhados do site do curso: [Módulo 09 da trilha avançada](https://daniel-dos.github.io/rust/rust-advanced/rust-module-9/).

**Objetivo do módulo:** construir um cluster replicado com log indexado,
eleição por termos no estilo Raft, commit por maioria, snapshots e
compactação do log, consistent hashing com nós virtuais e integração do
cluster ao servidor em processos separados por RPC TCP.

O diretório parte do workspace do Módulo 08 e acrescenta os crates
`armazem-cluster` e `armazem-service`, além dos exemplos das aulas do
Módulo 09:

- `aulas/`: cópias dos snippets executáveis das aulas (`mod27-aulas`), com um
  binário para cada exemplo:
  - `aula-replicacao-log`: líder, seguidores, `commit_index`, `applied_index`
    e sincronização após partição;
  - `aula-raft-eleicao`: termos, eleição, candidato desatualizado, renúncia e
    commit;
  - `aula-snapshot-recovery`: snapshot, compactação, recuperação e seguidor
    atrasado;
  - `aula-consistent-hashing`: anel com nós virtuais e migração mínima;
  - `aula-seguranca-consenso`: verificador de invariantes de consenso;
  - `aula-cluster-localhost`: transporte loopback com framing e timeout.
- `armazem/crates/armazem-cluster`: biblioteca de coordenação que depende de
  `armazem-dist`, com:
  - `log`: `Comando`, `Entrada`, `Log`, `commit_index` e `applied_index`;
  - `raft`: `NoRaft`, `ClusterRaft`, eleição, replicação e commit;
  - `snapshot`: `Snapshot`, checksum, compactação, recuperação e instalação;
  - `anel`: `Anel` com consistent hashing, nós virtuais e plano de migração;
  - `distribuido`: máquina de consenso por nó, mensagens `MensagemRaft`,
    serialização binária e efeitos de aplicação.
- `armazem/crates/armazem-service`: camada de aplicação que compõe store em
  memória, `Persistente` ou `ArmazemReplicado`, importação e `ClusterRuntime`:
  - `ClusterRuntime`: RPC TCP entre peers, eleição, heartbeat, diário do Raft
    em WAL, snapshot, lease e fencing de `armazem-dist`;
  - `ArmazemReplicado`: porta `Armazem` que envia escritas ao líder e lê o
    estado local replicado.
- `armazem/crates/armazem-server`: ganha o modo cluster com `--cluster-id`,
  `--cluster-peer`, `--cluster-membros` e `--data-dir`, usando o mesmo
  protocolo binário do cliente.
- `lab/intermediarios/`: códigos iniciais (com `TODO`) e soluções de
  referência das quatro etapas do laboratório, autossuficientes para rodar
  com `rustc --test` (não participam do build do workspace).

Os snippets de `aulas/exemplos/` foram copiados de
`Rust-curso-pt-br/static/code/mod27/`; os códigos iniciais e as soluções de
`lab/intermediarios/` foram copiados de
`Rust-curso-pt-br/static/code/mod27/lab/`.

## Aulas (`aulas/`)

| Snippet original (`static/code/mod27`) | Arquivo | Alvo Cargo |
| --- | --- | --- |
| `replicacao_log.rs` | `aulas/exemplos/replicacao_log.rs` | `aula-replicacao-log` |
| `raft_eleicao.rs` | `aulas/exemplos/raft_eleicao.rs` | `aula-raft-eleicao` |
| `snapshot_recovery.rs` | `aulas/exemplos/snapshot_recovery.rs` | `aula-snapshot-recovery` |
| `consistent_hashing.rs` | `aulas/exemplos/consistent_hashing.rs` | `aula-consistent-hashing` |
| `seguranca_consenso.rs` | `aulas/exemplos/seguranca_consenso.rs` | `aula-seguranca-consenso` |
| `cluster_localhost.rs` | `aulas/exemplos/cluster_localhost.rs` | `aula-cluster-localhost` |

## Laboratório (`lab/intermediarios/`)

Cada etapa tem um arquivo `...-inicial.rs` com `TODO` e um `...-solucao.rs`
completo; a solução de cada etapa reaproveita a anterior via `#[path]`, então
os testes acumulam.

| Etapa | Arquivo | Conteúdo |
| --- | --- | --- |
| 1 | `passo-1-log-replicado-solucao.rs` | log replicado, commit por maioria e `applied_index` |
| 2 | `passo-2-eleicao-termos-solucao.rs` | termos, eleição, log matching e renúncia |
| 3 | `passo-3-snapshot-recuperacao-solucao.rs` | snapshot, compactação, recuperação e seguidor atrasado |
| 4 | `passo-4-rebalanceamento-solucao.rs` | consistent hashing, vnodes e plano de migração |

## Comandos

```bash
cargo check --workspace --all-targets
cargo test --workspace
cargo test -p armazem-cluster
cargo test -p armazem-service

# exemplos das aulas
cargo run -q -p mod27-aulas --bin aula-replicacao-log
cargo run -q -p mod27-aulas --bin aula-raft-eleicao
cargo run -q -p mod27-aulas --bin aula-snapshot-recovery
cargo run -q -p mod27-aulas --bin aula-consistent-hashing
cargo run -q -p mod27-aulas --bin aula-seguranca-consenso
cargo run -q -p mod27-aulas --bin aula-cluster-localhost

# servidor em modo cluster no localhost, com três processos
cargo run -q -p armazem-server -- \
  --endereco 127.0.0.1:8000 --cluster-id 0 \
  --cluster-peer 127.0.0.1:7000 \
  --cluster-membros 127.0.0.1:7000,127.0.0.1:7001,127.0.0.1:7002 \
  --data-dir /tmp/armazem-no-0
# repita para os ids 1 e 2 com portas e diretórios diferentes

# laboratório isolado com rustc
cd lab/intermediarios
rustc --edition 2024 --test passo-4-rebalanceamento-solucao.rs -o /tmp/passo-4
/tmp/passo-4
```
