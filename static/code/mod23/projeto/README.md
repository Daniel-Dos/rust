# Módulo 23: Persistência de baixo nível: WAL, snapshot e índice LSM

Códigos espelhados do site do curso: [Módulo 05 da trilha avançada](https://daniel-dos.github.io/rust/rust-advanced/rust-module-5/).

**Objetivo do módulo:** fazer o `armazem` sobreviver a quedas usando WAL
append-only com CRC32C, `fsync` configurável, snapshot atômico, replay
idempotente, rotação e descarte de segmentos, além de ensinar LSM e testes de
crash determinísticos.

O diretório é um workspace Cargo com três grupos de pacotes:

- `aulas/`: cópias dos snippets executáveis das aulas (`mod23-aulas`).
- `armazem/crates/`: o estado final do laboratório opcional:
  - `armazem-core`, `armazem-import`: inalterados;
  - `armazem-store`: ganhou `exportar` (retrato ordenado) e `existe`;
  - `armazem-runtime`, `armazem-proto`, `armazem-client`: inalterados do
    Módulo 04;
  - `armazem-wal`: crate sem I/O de rede com registro (`Put`, `Delete`), LSN,
    CRC32C, leitura estrita e leitura tolerante a truncamento na cauda;
  - `armazem-persist`: `Persistente` implementando `Armazem`, com política de
    `fsync` (`sempre`, `lote`, `nunca`), segmentos `wal-*.log`, snapshot
    atômico `snapshot.bin`, replay e descarte de segmentos cobertos;
  - `armazem-server`: aceita `--data-dir` e `--fsync`, recupera o estado na
    inicialização e serve o protocolo binário do Módulo 04; sem `--data-dir`
    continua em memória;
  - `armazem-cli`: aceita `--modo arquivo --caminho <dir>` e o comando
    `verificar`, que relê snapshot e segmentos sem alterar nada.
- `lab/intermediarios/`: códigos iniciais (com `TODO`) e soluções de
  referência das quatro etapas, autossuficientes para rodar com `rustc --test`
  (não participam do build do workspace).

Os snippets de `aulas/exemplos/` foram copiados de
`Rust-curso-pt-br/static/code/mod23/`; os códigos iniciais e as soluções de
`lab/intermediarios/` foram copiados de `Rust-curso-pt-br/static/code/mod23/lab/`.

## Formato do WAL

- Cabeçalho de 20 bytes, big-endian: `lsn u64`, `tipo u8` (`1` Put,
  `2` Delete), `flags u8`, `reservado u16`, `tamanho u32`, `crc32c u32`.
- CRC32C (Castagnoli, polinômio refletido `0x82F63B78`) cobre os 16 primeiros
  bytes do cabeçalho e o payload.
- Payload: `chave_len u16`, chave e, no `Put`, `valor_len u32` e valor.
- Leitura estrita: qualquer truncamento é `CaudaTruncada`.
- Leitura de segmento: truncamento só na última posição marca
  `cauda_truncada`; CRC errado, tipo desconhecido, flags/reservado não zero,
  tamanho acima de 1 MiB ou LSN fora de ordem são erro.

## Snapshot e recuperação

- `snapshot.bin`: magic `ARMS`, `ultimo_lsn u64`, quantidade `u32`, entradas
  prefixadas por tamanho e CRC32C no fim.
- Troca atômica: `snapshot.bin.tmp`, `sync_all`, `rename`, sincronizar o
  diretório.
- Na abertura: carrega snapshot, lê segmentos por id, aceita corte só no
  último (truncando no último registro válido), reproduz só LSN maior que o
  coberto e começa um segmento novo.
- Depois do snapshot: rotaciona e remove segmentos cujo maior LSN é menor ou
  igual ao coberto.

## Aulas (`aulas/`)

| Snippet original (`static/code/mod23`) | Arquivo | Alvo Cargo |
| --- | --- | --- |
| `durabilidade.rs` | `aulas/exemplos/durabilidade.rs` | `aula-durabilidade` |
| `wal_formato.rs` | `aulas/exemplos/wal_formato.rs` | `aula-wal-formato` |
| `recuperacao.rs` | `aulas/exemplos/recuperacao.rs` | `aula-recuperacao` |
| `lsm.rs` | `aulas/exemplos/lsm.rs` | `aula-lsm` |
| `crash_testes.rs` | `aulas/exemplos/crash_testes.rs` | `aula-crash-testes` |

## Laboratório (`lab/intermediarios/`)

Cada etapa tem um arquivo `passo-N-...-inicial.rs` com `TODO` e um
`passo-N-...-solucao.rs` completo.

| Etapa | Arquivo | Conteúdo |
| --- | --- | --- |
| 1 | `passo-1-wal-formato-solucao.rs` | registro, CRC32C, leitura estrita e de segmento |
| 2 | `passo-2-store-persistente-solucao.rs` | store sobre WAL, `fsync` e reabertura |
| 3 | `passo-3-snapshot-solucao.rs` | segmentos, snapshot atômico, replay e descarte |
| 4 | `passo-4-crash-corrupcao-solucao.rs` | disco simulado, corte, corrupção e `verificar` |

As etapas 2 a 4 incluem a anterior via `#[path = "..."]`, então devem ser
compiladas a partir da pasta `lab/intermediarios/`:

```bash
rustc --edition 2024 --test passo-1-wal-formato-solucao.rs -o /tmp/passo1
rustc --edition 2024 --test passo-4-crash-corrupcao-solucao.rs -o /tmp/passo4
```

## Como rodar o workspace

```bash
cargo test --workspace
cargo run -q -p mod23-aulas --bin aula-wal-formato
cargo run -q -p mod23-aulas --bin aula-crash-testes
```

Servidor com persistência e CLI sobre o diretório:

```bash
cargo run -q -p armazem-server -- --endereco 127.0.0.1:7878 --data-dir /tmp/armazem-dados --fsync sempre
printf 'inserir sku-1 abc\nobter sku-1\nverificar\nencerrar\n' | \
  cargo run -q -p armazem-cli -- --modo arquivo --caminho /tmp/armazem-dados
```

## Testes

- `armazem-wal`: CRC conhecido, ida e volta, corte em todos os bytes da cauda,
  corrupção por byte, LSN fora de ordem e tipo desconhecido.
- `armazem-persist`: reabertura, snapshot e descarte, truncamento da cauda,
  corrupção no meio do log.
- `armazem-server`: servidor sem persistência continua com os testes do
  Módulo 04; `tests/persistencia.rs` reinicia o servidor no mesmo `--data-dir`
  e confirma os dados com o cliente binário.
- `armazem-cli`: modo arquivo persiste entre execuções e comando `verificar`.
- `mod23-aulas`: os snippets compilam como bins do workspace.

## Decisões de escopo

- `armazem-wal` não depende de rede nem do runtime.
- O índice LSM da Aula 4 é didático e vive em memória; o `armazem-persist`
  usa o `ArmazemSharded` do Módulo 02 sobre o WAL e o snapshot. O laboratório
  não exige integrar SSTables ao servidor.
- O `Persistente` serializa as escritas em um `Mutex`; leituras também passam
  por ele para observar um estado consistente com o último registro gravado.
- A política `Fsync::Lote` sincroniza a cada 64 registros e em
  `sincronizar`/snapshot; `Fsync::Nunca` existe para testes e dados
  descartáveis.
