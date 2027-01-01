# Módulo 25: Performance de baixo nível e data-oriented design

Códigos espelhados do site do curso: [Módulo 07 da trilha avançada](https://daniel-dos.github.io/rust/rust-advanced/rust-module-7/).

**Objetivo do módulo:** medir antes de otimizar, entender cache lines e layout,
reduzir alocações no caminho quente, fazer parsing zero-copy, usar SIMD com
detecção em runtime e comparar o resultado contra um baseline reproduzível.

O diretório parte do workspace do Módulo 06 e acrescenta o crate
`armazem-fast`, além dos exemplos das aulas do Módulo 07:

- `aulas/`: cópias dos snippets executáveis das aulas (`mod25-aulas`), com um
  binário para cada exemplo. `aula-alocacao-hot-path` depende de `bytes` e
  `smallvec`.
- `armazem/crates/`: o workspace acumulado dos Módulos 01 a 06; os crates
  novos deste módulo são:
  - `armazem-fast`: CRC32C com SSE4.2 e fallback escalar, parsing zero-copy
    do WAL (`RegistroRef`/`SegmentoRef`) e índice compacto SoA
    (`IndiceCompacto`) com busca binária sobre arenas de bytes; também expõe
    utilitários de varredura com `memchr`.
  - `armazem-fast/src/bin/armazem-bench.rs`: benchmark de mediana que compara
    `armazem-wal` (baseline) com `armazem-fast` em CRC, parsing e consulta de
    índice, conferindo que os dois caminhos produzem o mesmo resultado.
- `lab/intermediarios/`: códigos iniciais (com `TODO`) e soluções de
  referência das quatro etapas do laboratório, autossuficientes para rodar
  com `rustc --test` (não participam do build do workspace).

Os snippets de `aulas/exemplos/` foram copiados de
`Rust-curso-pt-br/static/code/mod25/`; os códigos iniciais e as soluções de
`lab/intermediarios/` foram copiados de `Rust-curso-pt-br/static/code/mod25/lab/`.

## O que foi otimizado

- **CRC32C:** o baseline do `armazem-wal` usa a tabela byte a byte. O
  `armazem-fast` usa `_mm_crc32_u64`/`_mm_crc32_u8` quando
  `is_x86_feature_detected!("sse4.2")` confirma o suporte e mantém o fallback
  escalar para outras CPUs. O resultado é idêntico ao baseline em todos os
  tamanhos testados.
- **Parsing do WAL:** o baseline aloca um `Vec<u8>` para cada chave e valor. O
  parser rápido devolve `RegistroRef<'a>` com fatias para o buffer original,
  mantendo as mesmas validações de cabeçalho, CRC, LSN e cauda truncada.
- **Índice:** em vez de um `BTreeMap<Vec<u8>, Vec<u8>>` com uma alocação por
  chave, o `IndiceCompacto` guarda as chaves e os valores em duas arenas e os
  offsets/tamanhos em vetores paralelos (SoA). A consulta faz busca binária
  manual e devolve `&[u8]`.

## Aulas (`aulas/`)

| Snippet original (`static/code/mod25`) | Arquivo | Alvo Cargo |
| --- | --- | --- |
| `cache_layout.rs` | `aulas/exemplos/cache_layout.rs` | `aula-cache-layout` |
| `alocacao_hot_path.rs` | `aulas/exemplos/alocacao_hot_path.rs` | `aula-alocacao-hot-path` |
| `parsing_zero_copy.rs` | `aulas/exemplos/parsing_zero_copy.rs` | `aula-parsing-zero-copy` |
| `simd_crc.rs` | `aulas/exemplos/simd_crc.rs` | `aula-simd-crc` |
| `bench_metodologia.rs` | `aulas/exemplos/bench_metodologia.rs` | `aula-bench-metodologia` |

## Laboratório (`lab/intermediarios/`)

Cada etapa tem um arquivo `...-inicial.rs` com `TODO` e um `...-solucao.rs`
completo.

| Etapa | Arquivo | Conteúdo |
| --- | --- | --- |
| 1 | `passo-1-baseline-solucao.rs` | WAL de referência, CRC32C escalar e harness de mediana |
| 2 | `passo-2-parsing-zero-copy-solucao.rs` | `RegistroRef`, leitura sem cópia e busca de byte |
| 3 | `passo-3-indice-soa-solucao.rs` | índice compacto SoA com busca binária |
| 4 | `passo-4-checksum-simd-solucao.rs` | SSE4.2 em runtime, fallback e comparação de tempos |

## Comandos

```bash
cargo test --workspace
cargo check --workspace --all-targets

# exemplos das aulas
cargo run -q -p mod25-aulas --bin aula-cache-layout
cargo run -q -p mod25-aulas --bin aula-alocacao-hot-path
cargo run -q -p mod25-aulas --bin aula-parsing-zero-copy
cargo run -q -p mod25-aulas --bin aula-simd-crc
cargo run -q -p mod25-aulas --bin aula-bench-metodologia

# caminho rápido e benchmark (use --release para números representativos)
cargo test -p armazem-fast
cargo run --release -q -p armazem-fast --bin armazem-bench
```
