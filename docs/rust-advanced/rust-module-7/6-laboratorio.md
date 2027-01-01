---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: performance no `armazem`

<div className="row">
<div className="col">

**Objetivo:** otimizar o caminho quente do `armazem` em quatro etapas
cumulativas (baseline e medição, parsing zero-copy, índice compacto SoA e
CRC32C com SSE4.2), sempre comparando o resultado com o código de referência.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco ao lado de dois cronômetros, um vetor de bytes com recortes zero-copy e um gráfico comparando baseline e versão otimizada."
    caption="Quatro etapas cumulativas: primeiro o baseline e o harness, depois parsing, índice e checksum medidos contra ele."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Cache lines e layout de dados](./1-cache-linhas-layout.md);
- [Alocação, arenas e `Cow`](./2-alocacao-arenas.md);
- [Parsing zero-copy e `memchr`](./3-parsing-zero-copy.md);
- [SIMD, detecção em runtime e perfil](./4-simd-runtime.md);
- [Medição, baseline e benchmark](./5-medicao-baseline.md).

Parta do workspace `armazem` terminado no Módulo 06 e acrescente a crate
`armazem-fast`:

```bash showLineNumbers
cd static/code/mod25/projeto
cargo new --lib armazem/crates/armazem-fast
```

O `armazem-fast` depende de `armazem-wal` (o baseline e oráculo), `memchr = "2"`
e, nos exemplos das aulas, `bytes = "1"` e `smallvec = "1"`. O `armazem-wal`
continua sendo a implementação legível e correta: não o alteramos para
otimizar. O crate novo convive com ele:

```toml showLineNumbers
[package]
name = "armazem-fast"
version.workspace = true
edition.workspace = true
publish.workspace = true
license.workspace = true
rust-version.workspace = true

[lints]
workspace = true

[dependencies]
armazem-wal = { path = "../armazem-wal" }
memchr = "2"
```

Registre o novo membro no `Cargo.toml` da raiz. O pacote `aulas` passa a se
chamar `mod25-aulas` e traz um binário por exemplo do módulo, incluindo
`aula-alocacao-hot-path` com as dependências `bytes` e `smallvec`.

:::info[Código inicial e solução]
Os arquivos `...-inicial.rs` têm `TODO` e não passam nos testes até você
resolver. As soluções isoladas das etapas 1 a 4 ficam em
`static/code/mod25/lab/`; os arquivos se encaixam por `#[path]`, então cada
etapa pode ser compilada sozinha com `rustc --test`. O workspace Cargo pronto,
com `armazem-fast`, `armazem-bench`, os exemplos das aulas e
`lab/intermediarios/`, está em
[`static/code/mod25/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod25/projeto)
(e espelhado em `lets-rust-codigo/avancado/mod25`).
:::

O formato de registro é o mesmo do Módulo 05, com cabeçalho de 20 bytes
(`lsn u64 | tipo u8 | flags u8 | reservado u16 | tamanho u32 | crc32c u32`) e
payload (`chave_len u16 | chave | valor_len u32 | valor` para `PUT`;
`chave_len u16 | chave` para `DELETE`), tudo em big-endian. O CRC32C cobre os
16 primeiros bytes do cabeçalho e o payload.

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-avancado-modulo-7" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Baseline e medição" default>

  **Objetivo:** criar o WAL de referência e o harness de medição que servirão de
  oráculo e régua para as próximas etapas.

  **Tarefas:**

  1. Defina as constantes `TAM_CABECALHO = 20`, `MAX_PAYLOAD = 1 MiB`,
     `TIPO_PUT = 1` e `TIPO_DELETE = 2`.
  2. Implemente CRC32C com tabela gerada por `const fn` (polinômio Castagnoli
     refletido `0x82F63B78`, estado inicial `!0`, final `!`) e
     `crc32c_partes` sobre partes concatenadas. O vetor `"123456789"` deve dar
     `0xE306_9283`.
  3. Implemente `codificar` montando cabeçalho e payload em big-endian, com o
     CRC calculado sobre `&bytes[..16]` e o payload.
  4. Em `ler_segmento`, valide flags, reservado, limite de payload, CRC e LSN
     crescente. Corte no meio de um registro completo anterior marca
     `cauda_truncada = true`; qualquer inconsistência antes devolve
     `Corrupcao { offset, motivo }`. Cada chave e valor é alocado em um `Vec`
     novo; este é o custo que as próximas etapas vão atacar.
  5. `ler_tudo` rejeita cauda truncada e devolve os registros.
  6. `mediana_ms` faz uma chamada de aquecimento, coleta `amostras` medidas com
     `Instant::now()`, protege entrada e resultado com `black_box` e devolve a
     mediana em milissegundos.
  7. Escreva testes para o CRC conhecido, ida e volta, corte em toda a cauda e
     corrupção no meio, além de `mediana_ms` devolver valor não negativo.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod25/lab/passo-1-baseline-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod25/lab/passo-1-baseline-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod25/lab
  rustc --edition 2024 --test passo-1-baseline-solucao.rs -o /tmp/passo-1
  /tmp/passo-1
  ```

  Saída esperada: 4 testes passando (`crc32c_bate_com_o_vetor_conhecido`,
  `ida_e_volta_preserva_os_registros`,
  `corte_na_cauda_marca_truncado_e_corrupcao_falha`,
  `medidor_devolve_mediana_positiva`).

  </TabItem>

  <TabItem value="passo-2" label="2 · Parsing zero-copy">

  **Objetivo:** ler o mesmo formato de segmento sem copiar chave e valor para
  novos `Vec<u8>`, mantendo o contrato de erro do baseline.

  **Tarefas:**

  1. Defina `RegistroRef<'a>` com variantes `Put { lsn, chave, valor }` e
     `Delete { lsn, chave }`, com fatias `&'a [u8]`, e `SegmentoRef<'a>` com
     `registros`, `bytes_validos` e `cauda_truncada`.
  2. Implemente `decodificar_ref` lendo comprimentos u16/u32 em big-endian por
     `get(..)`, usando `checked_add` e recusando bytes sobrando no payload.
  3. Em `ler_segmento_ref`, replique as validações do passo 1 (flags,
     reservado, limite, CRC, LSN crescente e corte na cauda), devolvendo apenas
     slices do buffer original.
  4. `para_registro` converte a referência em registro dono para comparar com
     `ler_tudo` do baseline.
  5. Implemente `encontrar_byte` com busca linear; no workspace o mesmo papel é
     feito por `memchr`, em blocos largos.
  6. Teste equivalência com o baseline, que os ponteiros de chave e valor caiam
     dentro do buffer original, corte na cauda, corrupção e busca de byte.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod25/lab/passo-2-parsing-zero-copy-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod25/lab/passo-2-parsing-zero-copy-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod25/lab
  rustc --edition 2024 --test passo-2-parsing-zero-copy-solucao.rs -o /tmp/passo-2
  /tmp/passo-2
  ```

  Saída esperada: 8 testes passando, incluindo
  `parsing_zero_copy_bate_com_o_baseline`,
  `fatias_apontam_para_o_buffer_original`,
  `corte_na_cauda_e_corrupcao_tem_o_mesmo_comportamento` e
  `busca_de_byte_usa_o_mesmo_contrato` (os 4 do passo 1 também rodam).

  </TabItem>

  <TabItem value="passo-3" label="3 · Índice compacto SoA">

  **Objetivo:** substituir um mapa com uma alocação por chave por um índice de
  arenas de bytes com metadados em vetores paralelos.

  **Tarefas:**

  1. Mantenha `chaves: Vec<u8>`, `valores: Vec<u8>` e quatro vetores `u32`
     (`chave_inicio`, `chave_tam`, `valor_inicio`, `valor_tam`).
  2. Em `novo`, ordene os pares por chave, mantenha o último valor para chaves
     repetidas e copie os bytes uma única vez para as arenas, convertendo
     tamanhos com `try_from`/validação.
  3. `chave(i)` e `valor(i)` devolvem slices recortando as arenas pelos pares
     `(inicio, tamanho)`.
  4. `obter` faz busca binária manual (`esquerda`/`direita`) comparando
     `self.chave(meio)` com a procurada e devolve `Option<&[u8]>`.
  5. `memoria_aproximada` soma o tamanho das duas arenas mais os quatro vetores
     de metadados (`u32`).
  6. Compare com `BTreeMap` em um conjunto de 1 000 chaves, teste chave repetida,
     índice vazio e os extremos da busca.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod25/lab/passo-3-indice-soa-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod25/lab/passo-3-indice-soa-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod25/lab
  rustc --edition 2024 --test passo-3-indice-soa-solucao.rs -o /tmp/passo-3
  /tmp/passo-3
  ```

  Saída esperada: 10 testes passando, incluindo
  `indice_soa_bate_com_btreemap` e `indice_vazio_e_limites_da_busca`.

  </TabItem>

  <TabItem value="passo-4" label="4 · Checksum com SSE4.2">

  **Objetivo:** acelerar o CRC32C do baseline com a instrução `_mm_crc32_u64`,
  detectando SSE4.2 em runtime e mantendo o fallback portátil.

  **Tarefas:**

  1. `crc32c_escalar` delega para o CRC do baseline.
  2. Em `crc32c_partes_sse42`, protegida por
     `#[cfg(target_arch = "x86_64")]` e
     `#[target_feature(enable = "sse4.2")]`, percorra cada parte em blocos de
     8 bytes com `u64::from_le_bytes` e `_mm_crc32_u64`; o resto usa
     `_mm_crc32_u8`. Estado inicial `!0u64`, final `!(crc as u32)`.
  3. `crc32c_partes_rapido` consulta
     `std::arch::is_x86_feature_detected!("sse4.2")` e chama a função vetorial
     dentro de `unsafe` com comentário `SAFETY`; sem SSE4.2 (ou fora de
     x86_64), usa o fallback escalar. Ligue
     `#![deny(unsafe_op_in_unsafe_fn)]`.
  4. `crc32c_rapido` delega para `crc32c_partes_rapido(&[dados])`.
  5. `comparar_tempos` mede baseline e rápido com `mediana_ms` do passo 1 e
     devolve os dois valores em milissegundos.
  6. Teste o vetor conhecido, partes separadas (`[b"1234", b"56789"]`), todos os
     tamanhos de 0 a 512 contra o baseline, CRC de cabeçalho + payload e o
     harness de comparação.

  Código inicial:

  <InteractiveCodeSnippet
      src="code/mod25/lab/passo-4-checksum-simd-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod25/lab/passo-4-checksum-simd-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cd static/code/mod25/lab
  rustc --edition 2024 --test passo-4-checksum-simd-solucao.rs -o /tmp/passo-4
  /tmp/passo-4
  ```

  Saída esperada: 14 testes passando (os 4 do passo 1, os 4 do passo 2, os 2
  do passo 3 e os 4 do passo 4), incluindo
  `crc_sse42_bate_com_o_vetor_conhecido`,
  `crc_rapido_acompanha_o_baseline_em_varios_tamanhos` e
  `partes_do_cabecalho_e_do_payload_batem_com_a_concatenacao`.

  </TabItem>
</Tabs>

## Integração no workspace

As etapas isoladas usam `rustc --test` para não depender de Cargo. No
workspace, o mesmo desenho vira os módulos do `armazem-fast`:

- `crc32c_partes` / `crc32c`: SSE4.2 com fallback, aceitando partes;
- `ler_segmento_ref`: parser zero-copy com `RegistroRef<'a>` e `SegmentoRef<'a>`;
- `IndiceCompacto`: arenas de bytes e metadados `u32` em vetores paralelos;
- `encontrar_byte` e `dividir_linhas`: `memchr`/`memchr_iter`.

O binário `armazem-bench` mede CRC, parsing e consulta de índice contra o
baseline e falha se os resultados divergirem. Rode os testes e o benchmark:

```bash showLineNumbers
cd static/code/mod25/projeto
cargo test -p armazem-fast
cargo run --release -q -p armazem-fast --bin armazem-bench
```

Resultado de referência em uma máquina x86_64 com SSE4.2 (varia por máquina):

```text
registros=8000 bytes=708312
crc_baseline_ms=2.387 crc_rapido_ms=0.094
parse_baseline_ms=7.067 parse_rapido_ms=0.323
indice_btree_ms=16.687 indice_soa_ms=11.333
memoria_indice_soa_bytes=800000 indice_entradas=20000
resultado_crc=4272736386 registros_conferidos=8000
```

O ganho não é o critério de aceite do CI: os testes de correção não dependem
de tempo. O que conta é a conferência byte a byte com o baseline e a
possibilidade de reproduzir a medição com `--release`, aquecimento e mediana.

<LessonComplete
    moduleId="rust-advanced-module-7"
    lessonId="6-laboratorio"
/>
