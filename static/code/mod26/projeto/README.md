# Módulo 26: Sistemas distribuídos I (falhas, tempo e consistência)

Códigos espelhados do site do curso: [Módulo 08 da trilha avançada](https://daniel-dos.github.io/rust/rust-advanced/rust-module-8/).

**Objetivo do módulo:** reconhecer modelos de falha, escolher timeouts e
retries idempotentes com jitter, usar relógios monotônicos e lógicos
(Lamport/HLC), diferenciar linearizabilidade, consistência causal e eventual,
e coordenar um cluster simulado com quórum, leases e fencing tokens.

O diretório parte do workspace do Módulo 07 e acrescenta o crate
`armazem-dist`, que será consumido pelo `armazem-cluster` e pelo
`armazem-service` no Módulo 09, além dos exemplos das aulas do Módulo 08:

- `aulas/`: cópias dos snippets executáveis das aulas (`mod26-aulas`), com um
  binário para cada exemplo:
  - `aula-falhas-retry`: timeout, backoff com jitter, idempotência e circuit
    breaker determinísticos;
  - `aula-relogios`: Lamport e HLC com tempo físico simulado;
  - `aula-consistencia`: verificador de linearizabilidade e convergência de
    réplicas;
  - `aula-quorum-lease`: quórum 2/3, lease com expiração e fencing;
  - `aula-injecao-falhas`: rede simulada com partição, descarte, duplicação e
    cenário determinístico.
- `armazem/crates/armazem-dist`: biblioteca de coordenação didática, sem
  dependências externas, com:
  - `relogio`: `RelogioManual`, `Lamport` e `Hlc`;
  - `rede`: `RedeSimulada`, `Envelope` e `InjetorFalhas`;
  - `quorum`: `ArmazemQuorum` com versões, quóruns e idempotência;
  - `lease`: `EmissorLease` e `ArmazemFencing` com tokens monotônicos.
  Os testes rodam sem `sleep`: o tempo só avança por `RelogioManual::avancar`.
  No Módulo 09, `RedeSimulada` e `QUORUM_ESCRITA` aparecem nos testes do
  consenso, e `EmissorLease`/fencing token são usados pelo líder real do
  `ClusterRuntime`.
- `lab/intermediarios/`: códigos iniciais (com `TODO`) e soluções de
  referência das quatro etapas do laboratório, autossuficientes para rodar
  com `rustc --test` (não participam do build do workspace).

Os snippets de `aulas/exemplos/` foram copiados de
`Rust-curso-pt-br/static/code/mod26/`; os códigos iniciais e as soluções de
`lab/intermediarios/` foram copiados de `Rust-curso-pt-br/static/code/mod26/lab/`.

## Aulas (`aulas/`)

| Snippet original (`static/code/mod26`) | Arquivo | Alvo Cargo |
| --- | --- | --- |
| `falhas_retry.rs` | `aulas/exemplos/falhas_retry.rs` | `aula-falhas-retry` |
| `relogios.rs` | `aulas/exemplos/relogios.rs` | `aula-relogios` |
| `consistencia.rs` | `aulas/exemplos/consistencia.rs` | `aula-consistencia` |
| `quorum_lease.rs` | `aulas/exemplos/quorum_lease.rs` | `aula-quorum-lease` |
| `injecao_falhas.rs` | `aulas/exemplos/injecao_falhas.rs` | `aula-injecao-falhas` |

## Laboratório (`lab/intermediarios/`)

Cada etapa tem um arquivo `...-inicial.rs` com `TODO` e um `...-solucao.rs`
completo; a solução de cada etapa reaproveita a anterior via `#[path]`, então
os testes acumulam.

| Etapa | Arquivo | Conteúdo |
| --- | --- | --- |
| 1 | `passo-1-transporte-solucao.rs` | relógio manual, rede simulada, partição, atraso, descarte e duplicação |
| 2 | `passo-2-quorum-solucao.rs` | quórum de escrita/leitura, versões e idempotência por requisição |
| 3 | `passo-3-leases-fencing-solucao.rs` | leases com expiração/renovação e fencing token por chave |
| 4 | `passo-4-injecao-falhas-solucao.rs` | injetor declarativo e cenário completo determinístico |

## Comandos

```bash
cargo test --workspace
cargo check --workspace --all-targets

# exemplos das aulas
cargo run -q -p mod26-aulas --bin aula-falhas-retry
cargo run -q -p mod26-aulas --bin aula-relogios
cargo run -q -p mod26-aulas --bin aula-consistencia
cargo run -q -p mod26-aulas --bin aula-quorum-lease
cargo run -q -p mod26-aulas --bin aula-injecao-falhas

# laboratório isolado com rustc
cd lab/intermediarios
rustc --edition 2024 --test passo-4-injecao-falhas-solucao.rs -o /tmp/passo-4
/tmp/passo-4
```
