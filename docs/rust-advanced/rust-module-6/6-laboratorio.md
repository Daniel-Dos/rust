---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: FFI e mmap no `armazem`

<div className="row">
<div className="col">

**Objetivo:** evoluir o workspace do Módulo 05 em quatro etapas cumulativas:
wrapper seguro sobre C, leitura de segmentos com `mmap`, snapshot comprimido
com verificação mapeada e auditoria de robustez.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco ao lado de um arquivo C compilado, um mapa de memória e um relatório de testes, representando a construção dos wrappers seguros do armazem."
    caption="Quatro etapas cumulativas: cada uma adiciona um wrapper seguro e testes que falham se o contrato de unsafe for violado."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Contratos de `unsafe` e UB](./1-contratos-unsafe-ub.md);
- [`MaybeUninit`, layout e `ManuallyDrop`](./2-maybeuninit-layout.md);
- [Abstrações seguras e `Send`/`Sync`](./3-abstracoes-seguras-send-sync.md);
- [FFI com C: ownership, callbacks e pânico](./4-ffi-c-ownership-callbacks.md);
- [`mmap` com `memmap2` e auditoria](./5-mmap-memmap2-auditoria.md).

Parta do workspace `armazem` terminado no Módulo 05 e acrescente duas crates:

```bash showLineNumbers
cd armazem
cargo new --lib crates/armazem-ffi
cargo new --lib crates/armazem-mmap
```

O `armazem-ffi` compila `native/armazem_nativo.c` com `cc` no `build.rs` e
não depende de outra crate do workspace. O `armazem-mmap` depende de
`armazem-wal` e de `memmap2 = "0.9"`; o `armazem-persist` passa a depender
dos dois. Atualize os membros do `Cargo.toml` da raiz:

```toml showLineNumbers
[workspace]
members = [
    "crates/armazem-core",
    "crates/armazem-store",
    "crates/armazem-import",
    "crates/armazem-cli",
    "crates/armazem-runtime",
    "crates/armazem-wal",
    "crates/armazem-persist",
    "crates/armazem-ffi",
    "crates/armazem-mmap",
    "crates/armazem-proto",
    "crates/armazem-server",
    "crates/armazem-client",
]
resolver = "3"
```

A biblioteca C é pequena de propósito: CRC32C (Castagnoli), compressão RLE
com blocos literais de até 128 bytes e correntes de repetição de até 128
bytes, e descompressão com limite de saída. Todas as funções recebem
ponteiro, tamanho e capacidade; nenhuma guarda ponteiros depois de retornar.
O contrato de binários no snapshot evolui para `ARMZ` (corpo comprimido com
`tamanho_original` e `tamanho_comprimido`) mantendo a leitura de `ARMS` v1.

:::info[Código inicial e solução]
Os snippets marcados como “inicial” têm `TODO` e não passam nos testes até você
resolver. As soluções isoladas das etapas 1 a 4 ficam em
`static/code/mod24/lab/`. O workspace Cargo pronto, com `armazem-ffi`,
`armazem-mmap`, `armazem-persist`, `armazem-cli`, `armazem-server`, `aulas` e
os testes de integração, está em
[`static/code/mod24/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod24/projeto)
(e espelhado em `lets-rust-codigo/avancado/mod24`). A biblioteca C está em
`native/armazem_nativo.c` no crate `armazem-ffi` e em `lab/nativo.c`.
:::

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-avancado-modulo-6" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Wrapper sobre C" default>

  **Objetivo:** criar `armazem-ffi`, compilar a biblioteca C com `cc` e expor
  CRC32C, compressão e descompressão sem vazar `unsafe`.

  **Tarefas:**

  1. Escreva `native/armazem_nativo.c` com `armazem_crc32c`,
     `armazem_rle_comprimir` e `armazem_rle_descomprimir`. Use `size_t` para
     tamanhos, `uint32_t` para CRC e `long` para o retorno das funções RLE.
  2. Em `build.rs`, chame `cc::Build::new().file(...).compile("armazem_nativo")`
     e registre `cargo:rerun-if-changed` para o arquivo C.
  3. Declare as funções em `unsafe extern "C"` e crie `ErroFfi` com
     `TamanhoDemasiado`, `DadosInvalidos` e `FalhaNativa`.
  4. Implemente `crc32c(&[u8]) -> u32`, `comprimir(&[u8]) ->
     Result<Vec<u8>, ErroFfi>` e `descomprimir(&[u8], usize) ->
     Result<Vec<u8>, ErroFfi>` com `#![deny(unsafe_op_in_unsafe_fn)]`,
     limite de 16 MiB e pior caso `len + ceil(len/128) + 2` para a saída.
  5. Teste o CRC conhecido `"123456789" == 0xE306_9283`, ida e volta da
     compressão (inclusive vazio e repetitivo), rejeição de fluxo inválido e
     limite de entrada.

  Código inicial (compilado junto com `nativo.c`):

  <InteractiveCodeSnippet
      src="code/mod24/lab/passo-1-ffi-c-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod24/lab/passo-1-ffi-c-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cc -c nativo.c -o /tmp/nativo.o
  ar rcs /tmp/libarmazem_nativo.a /tmp/nativo.o
  rustc --edition 2024 --test passo-1-ffi-c-solucao.rs \
      -L native=/tmp -l static=armazem_nativo -o /tmp/passo1
  /tmp/passo1
  ```

  Saída esperada: 4 testes passando (`crc32c_conhecido`,
  `compressao_ida_e_volta`, `dados_corrompidos_sao_rejeitados`,
  `limite_de_entrada`).

  </TabItem>

  <TabItem value="passo-2" label="2 · Leitura com mmap">

  **Objetivo:** criar `armazem-mmap` com `ArquivoMapeado` e
  `SegmentoMapeado`, sem expor `&mut` nem `Mmap`.

  **Tarefas:**

  1. Crie `ArquivoMapeado` com `Conteudo::Vazio` ou `Conteudo::Mapa(Mmap)`;
     em `abrir`, consulte `metadata().len()` e não chame `map` para arquivo
     vazio.
  2. Exponha apenas `bytes(&self) -> &[u8]`, `len`, `is_empty` e `caminho`.
     Deixe o `unsafe` restrito à chamada `MmapOptions::new().map(&arquivo)`,
     com comentário `SAFETY`.
  3. Crie `ErroMapa::{Io, Wal}` convertendo `ErroWal` e implementando
     `Display`/`Error`.
  4. Em `SegmentoMapeado::abrir`, mapeie o arquivo e valide com
     `armazem_wal::ler_segmento` antes de guardar; exponha `registros()`,
     `bytes_validos()`, `cauda_truncada()` e `bytes()`.
  5. Teste segmento válido, corte na cauda do último registro, corrupção no
     meio, arquivo vazio e arquivo inexistente.

  Código inicial (crate `armazem-mmap`, depende de `armazem-wal`):

  <InteractiveCodeSnippet
      src="code/mod24/lab/passo-2-mmap-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod24/lab/passo-2-mmap-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo test -p armazem-mmap
  ```

  Saída esperada: 5 testes unitários passando
  (`segmento_valido_e_lido_sem_copia`, `cauda_truncada_e_aceita_no_ultimo_registro`,
  `corrupcao_no_meio_falha_na_abertura`, `arquivo_vazio_nao_chama_mmap`,
  `arquivo_inexistente_devolve_io`).

  </TabItem>

  <TabItem value="passo-3" label="3 · Snapshot ARMZ e verificação">

  **Objetivo:** comprimir o snapshot com a lib C, manter leitura de `ARMS` e
  oferecer `verificar_com_mmap` no `armazem-persist`.

  **Tarefas:**

  1. Em `armazem-persist`, troque o CRC do snapshot pelo `armazem_ffi::crc32c`
     e envolva o corpo v1 (`ARMS`, LSN, quantidade, entradas) com
     `ffi::comprimir`. Use `ARMZ` só quando o resultado for menor que o corpo
     original; senão mantenha `ARMS`.
  2. Na leitura, valide o CRC antes de olhar o magic; para `ARMZ`, leia
     `tamanho_original` e `tamanho_comprimido`, confira o tamanho do corpo e
     descomprima com limite antes de decodificar o corpo v1.
  3. Adicione o erro `ErroPersist::Ffi` e mapeie falhas de compressão e
     descompressão para `Corrupcao`/`Ffi` com mensagem clara.
  4. Implemente `Persistente::verificar_com_mmap` espelhando `verificar`:
     abra `ArquivoMapeado` para o snapshot e `SegmentoMapeado` para cada
     segmento; mantenha a regra de truncamento só no último.
  5. Ligue `--mmap` no `armazem-cli` (comando `verificar`) e no
     `armazem-server` (validação antes de abrir o `Persistente`). Adicione
     teste CLI para a flag.
  6. Teste snapshot comprimido com reabertura, igualdade entre `verificar` e
     `verificar_com_mmap`, e corrupção de byte no WAL detectada pelo mmap.

  Código inicial (testes de integração do `armazem-persist`):

  <InteractiveCodeSnippet
      src="code/mod24/lab/passo-3-integracao-snapshot-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod24/lab/passo-3-integracao-snapshot-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo test -p armazem-persist --test mmap_ffi
  ```

  Saída esperada: 2 testes passando
  (`snapshot_comprimido_usa_ffi_e_reabre_com_mmap`,
  `mmap_detecta_corrupcao_no_wal`).

  </TabItem>

  <TabItem value="passo-4" label="4 · Auditoria e robustez">

  **Objetivo:** provar que o wrapper C e o wrapper mmap concordam com o WAL em
  Rust e que o leitor mapeado rejeita corrupção sem pânico.

  **Tarefas:**

  1. Compare `armazem_ffi::crc32c` com `armazem_wal::crc32c` em vários
     tamanhos (0 a 255 bytes) com dados determinísticos.
  2. Codifique dois registros (um `Put` e um `Delete`) e corte o arquivo em
     **todos** os bytes; confirme que cada corte vira `cauda_truncada` ou
     fim limpo conforme a fronteira do registro.
  3. Alterne um byte no payload do segundo registro e no CRC do primeiro;
     confirme que `SegmentoMapeado::abrir` devolve
     `ErroMapa::Wal(ErroWal::Corrupcao { .. })`.
  4. Rode `cargo test --workspace` e demonstre o fluxo completo pelo CLI com
     `--mmap` em um diretório temporário.
  5. Revise todos os blocos `unsafe` do workspace: cada um deve ter comentário
     `SAFETY` e uma pré-condição verificável.

  Código inicial (testes de robustez do `armazem-mmap`):

  <InteractiveCodeSnippet
      src="code/mod24/lab/passo-4-auditoria-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod24/lab/passo-4-auditoria-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo test -p armazem-mmap --test robustez
  cargo test --workspace
  ```

  Saída esperada: 3 testes de robustez passando
  (`crc_da_biblioteca_c_bate_com_o_do_wal`,
  `corte_em_qualquer_byte_da_cauda_e_truncamento`,
  `byte_alterado_no_payload_falha_na_abertura`) e o workspace inteiro verde.

  </TabItem>
</Tabs>

## Critérios de aceite

- `armazem-ffi` compila `nativo.c` via `cc`, não expõe `unsafe` na API pública
  e devolve `Result` para tamanhos e fluxos inválidos.
- O CRC32C da biblioteca C coincide com o do `armazem-wal` para todos os
  tamanhos testados.
- `armazem-mmap` trata arquivo vazio sem chamar `mmap`, valida o segmento com
  `ler_segmento` antes de expor registros e não devolve `&mut [u8]`.
- Snapshot comprimido `ARMZ` reabre com os mesmos dados; snapshot `ARMS` v1
  continua legível; CRC errado ou fluxo inválido falha com erro claro.
- `verificar` e `verificar_com_mmap` produzem o mesmo relatório para o mesmo
  diretório; `--mmap` funciona na CLI e no servidor.
- Corte em qualquer byte da cauda é tratado como truncamento; corrupção no
  meio falha na abertura.
- `cargo test --workspace` passa sem warnings relevantes.

<LessonComplete
    moduleId="rust-advanced-module-6"
    lessonId="6-laboratorio"
/>
