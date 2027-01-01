# Módulo 24: `unsafe`, memória e FFI

Códigos espelhados do site do curso: [Módulo 06 da trilha avançada](https://daniel-dos.github.io/rust/rust-advanced/rust-module-6/).

**Objetivo do módulo:** encapsular `unsafe` em APIs seguras, dominar layout e
inicialização de memória, atravessar a fronteira com C compilando uma pequena
biblioteca nativa e ler segmentos do WAL com `mmap`.

O diretório é um workspace Cargo com três grupos de pacotes:

- `aulas/`: cópias dos snippets executáveis das aulas (`mod24-aulas`), com
  bins para os cinco exemplos, incluindo o que depende de `memmap2`.
- `armazem/crates/`: o estado final do laboratório opcional:
  - `armazem-core`, `armazem-store`, `armazem-import`, `armazem-runtime`,
    `armazem-proto`, `armazem-wal`, `armazem-client`: inalterados do Módulo 05;
  - `armazem-ffi`: wrapper 100% seguro sobre `native/armazem_nativo.c`
    (CRC32C e RLE), compilado com `cc` no `build.rs`; expõe `crc32c`,
    `comprimir` e `descomprimir` com `Result` e limite de 16 MiB;
  - `armazem-mmap`: `ArquivoMapeado` e `SegmentoMapeado` sobre `memmap2`
    `0.9`, somente leitura, com arquivo vazio tratado sem chamar `mmap` e
    validação delegada a `armazem-wal::ler_segmento`;
  - `armazem-persist`: snapshot v2 `ARMZ` (corpo v1 `ARMS` comprimido por RLE
    e CRC32C nativo) com leitura retrocompatível de `ARMS`, mais
    `verificar_com_mmap`;
  - `armazem-server`: aceita `--mmap` e valida snapshot e segmentos por mmap
    antes de abrir o `Persistente` para escrita;
  - `armazem-cli`: aceita `--mmap` no comando `verificar`.
- `lab/intermediarios/`: cópias dos códigos iniciais (com `TODO`), das
  soluções de referência das quatro etapas e de `nativo.c`.

Os snippets de `aulas/exemplos/` foram copiados de
`Rust-curso-pt-br/static/code/mod24/`; os códigos iniciais e as soluções de
`lab/intermediarios/` foram copiados de `Rust-curso-pt-br/static/code/mod24/lab/`.

## Formato do snapshot

- `ARMS` v1: magic `ARMS`, `ultimo_lsn u64`, quantidade `u32`, entradas
  prefixadas por tamanho de chave e de valor; CRC32C no fim do arquivo.
- `ARMZ` v2: magic `ARMZ`, `tamanho_original u32`, `tamanho_comprimido u32`,
  corpo v1 comprimido com RLE e CRC32C no fim. Só é usado quando fica menor
  que o corpo original.
- A leitura valida o CRC antes do magic e usa o mesmo decodificador v1 depois
  de descomprimir. Fluxo inválido ou tamanho fora do limite viram
  `ErroPersist::Corrupcao`; falha nativa vira `ErroPersist::Ffi`.

## Regras de `unsafe`

- `#![deny(unsafe_op_in_unsafe_fn)]` em todos os crates que contêm `unsafe`.
- Nenhuma função pública de `armazem-ffi` ou `armazem-mmap` é `unsafe`.
- Todo bloco `unsafe` tem comentário `SAFETY` explicando a precondição.
- `armazem-ffi` valida tamanhos antes de chamar C, aloca buffers Rust e nunca
  deixa C guardar ponteiros além da chamada.
- `armazem-mmap` não expõe `Mmap` nem `&mut [u8]`; o contrato de imutabilidade
  do diretório durante a leitura mapeada é documentado no módulo.

## Aulas (`aulas/`)

| Snippet original (`static/code/mod24`) | Arquivo | Alvo Cargo |
| --- | --- | --- |
| `unsafe_contratos.rs` | `aulas/exemplos/unsafe_contratos.rs` | `aula-unsafe-contratos` |
| `layout_maybeuninit.rs` | `aulas/exemplos/layout_maybeuninit.rs` | `aula-layout-maybeuninit` |
| `wrapper_seguro.rs` | `aulas/exemplos/wrapper_seguro.rs` | `aula-wrapper-seguro` |
| `ffi_minimo.rs` | `aulas/exemplos/ffi_minimo.rs` | `aula-ffi-minimo` |
| `ffi_c.rs` | `aulas/exemplos/ffi_c.rs` | `aula-ffi-c` |
| `mmap_seguro.rs` | `aulas/exemplos/mmap_seguro.rs` | `aula-mmap-seguro` |

## Laboratório (`lab/intermediarios/`)

Cada etapa tem um arquivo `...-inicial.rs` com `TODO` e um `...-solucao.rs`
completo.

| Etapa | Arquivo | Conteúdo |
| --- | --- | --- |
| 1 | `passo-1-ffi-c-solucao.rs` + `nativo.c` | wrapper seguro sobre C, CRC32C e RLE |
| 2 | `passo-2-mmap-solucao.rs` | `ArquivoMapeado` e `SegmentoMapeado` |
| 3 | `passo-3-integracao-snapshot-solucao.rs` | snapshot `ARMZ`, `verificar_com_mmap`, `--mmap` |
| 4 | `passo-4-auditoria-solucao.rs` | CRC C versus Rust, corte em toda a cauda e corrupção |

## Comandos

```bash
cargo test --workspace
cargo check --workspace --all-targets

# exemplos das aulas
cargo run -q -p mod24-aulas --bin aula-unsafe-contratos
cargo run -q -p mod24-aulas --bin aula-layout-maybeuninit
cargo run -q -p mod24-aulas --bin aula-wrapper-seguro
cargo run -q -p mod24-aulas --bin aula-ffi-minimo
cargo run -q -p mod24-aulas --bin aula-ffi-c
cargo run -q -p mod24-aulas --bin aula-mmap-seguro

# laboratório
cargo test -p armazem-ffi
cargo test -p armazem-mmap
cargo test -p armazem-persist --test mmap_ffi
cargo test -p armazem-mmap --test robustez
```
