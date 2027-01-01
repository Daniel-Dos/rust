---
sidebar_position: 0
sidebar_label: performance e data-oriented design
pagination_label: 'Trilha avançada: Módulo 07'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Performance de baixo nível e data-oriented design

O `armazem` dos módulos anteriores já é correto, durável, conversa por um
protocolo binário e usa `unsafe` encapsulado com `mmap`. Agora a pergunta muda:
**quanto custa cada byte e cada alocação no caminho quente?** Este módulo
ensina a medir antes de mexer, entender o que a CPU enxerga (cache lines,
layout) e trocar estruturas e parsing por versões que fazem menos trabalho.

O fio condutor é sempre o mesmo: primeiro um baseline legível e correto, depois
a versão otimizada comparada byte a byte com ele. Sem medição e sem oráculo,
otimização vira chute.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="rapido"
    alt="Ferris ao lado de um diagrama de cache lines, vetores SoA e um cronômetro, representando otimização guiada por medição."
    caption="Otimizar é reduzir trabalho mensurável, não trocar código por algo que parece mais rápido."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`static/code/mod25`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod25). O workspace Cargo completo do laboratório fica em [`static/code/mod25/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod25/projeto) e também no repositório [`lets-rust-codigo/avancado/mod25`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod25).

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- explicar cache lines, localidade espacial, AoS versus SoA e false sharing, e
  escolher o layout pela forma como o código percorre os dados;
- reconhecer alocação desnecessária no caminho quente e usar arenas, `Cow`,
  `SmallVec` e `Bytes` com critério;
- escrever parsing zero-copy com fatias e validar limites sem copiar chaves e
  valores, usando `memchr` para varredura rápida;
- usar `std::arch` com detecção em runtime, manter fallback portátil e explicar
  quando o autovectorização resolve sozinho;
- montar um benchmark reprodutível com aquecimento, mediana, `black_box`,
  baseline e ferramentas de perfil (cachegrind, `cargo asm`, PGO e BOLT);
- otimizar CRC32C, parsing e índice do `armazem` contra o baseline do
  `armazem-wal`, comparando resultados e medindo o ganho.

## Aulas

1. [Cache lines e layout de dados](./1-cache-linhas-layout.md): cache line,
   AoS versus SoA, padding, alinhamento e false sharing.
2. [Alocação, arenas e `Cow`](./2-alocacao-arenas.md): alocação no hot path,
   arenas, interning, `Cow`, `SmallVec` e `Bytes`.
3. [Parsing zero-copy e `memchr`](./3-parsing-zero-copy.md): registros que
   emprestam o buffer, validação sem cópia e busca de bytes.
4. [SIMD, detecção em runtime e perfil](./4-simd-runtime.md): `std::arch`,
   autovectorização, fallback, PGO, BOLT e cachegrind.
5. [Medição, baseline e benchmark](./5-medicao-baseline.md): protocolo de
   medição, `black_box`, mediana, critérios de aceite e leitura de perfis.
6. [Laboratório](./6-laboratorio.md) (opcional): quatro etapas cumulativas com
   baseline, parsing zero-copy, índice SoA e CRC com SSE4.2.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O `armazem` chega do Módulo 06 com `armazem-wal`, `armazem-persist`,
`armazem-ffi` e `armazem-mmap`. No Módulo 07 ele ganha o crate
**`armazem-fast`** ao lado do código de referência:

- **`armazem-wal`** permanece como baseline legível: CRC32C byte a byte e
  leitura que aloca chaves e valores.
- **`armazem-fast`** oferece o caminho rápido:
  - `crc32c` com SSE4.2 via `_mm_crc32_u64` e fallback escalar;
  - `ler_segmento_ref` que devolve `RegistroRef<'a>` emprestando o buffer;
  - `IndiceCompacto`, um índice SoA com arenas de bytes e offsets em `u32`;
  - utilitários de varredura com `memchr` (`encontrar_byte`, `dividir_linhas`).
- **`armazem-bench`** mede CRC, parsing e consulta nos dois caminhos, com
  aquecimento e mediana, e falha se os resultados divergirem.

```mermaid
flowchart LR
    accTitle: Evolucao do armazem no Modulo 07
    accDescr: O armazem-wal permanece como baseline e oraculo. O armazem-fast adiciona CRC com SSE4.2, parsing zero-copy e indice SoA. O binario armazem-bench compara os dois caminhos e confere os resultados.
    WAL["armazem-wal<br/>baseline: CRC byte a byte + Vec"] --> BENCH["armazem-bench<br/>mediana + black_box"]
    FAST["armazem-fast<br/>SSE4.2 + zero-copy + SoA"] --> BENCH
    FAST --> PERSIST["armazem-persist<br/>snapshot e WAL"]
    FAST --> CLI["armazem-cli<br/>verificação"]
    BENCH --> REL["relatório<br/>tempos + conferência"]
```

A regra que atravessa o módulo: **o baseline é o oráculo**. Toda versão rápida
precisa produzir exatamente o mesmo CRC, os mesmos registros e os mesmos
valores do código simples, e precisa ser medida com o mesmo protocolo.

## Laboratório

O [laboratório](./6-laboratorio.md) é opcional e tem quatro etapas cumulativas:
baseline e harness de medição, parsing zero-copy do WAL, índice compacto SoA e
checksum com SSE4.2. As soluções isoladas ficam em `static/code/mod25/lab/` e
o workspace completo em
[`static/code/mod25/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod25/projeto).

## Fontes usadas

As aulas conferiram comportamento e APIs em:

- [`std::arch`](https://doc.rust-lang.org/core/arch/) e
  [`is_x86_feature_detected!`](https://doc.rust-lang.org/std/macro.is_x86_feature_detected.html):
  intrinsics, `#[target_feature]` e detecção em runtime.
- [`std::hint::black_box`](https://doc.rust-lang.org/std/hint/fn.black_box.html)
  e [`std::time::Instant`](https://doc.rust-lang.org/std/time/struct.Instant.html):
  protocolo de benchmark e medição de tempo.
- [`std::borrow::Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html),
  [`std::mem::size_of`](https://doc.rust-lang.org/std/mem/fn.size_of.html) e
  [`std::mem::align_of`](https://doc.rust-lang.org/std/mem/fn.align_of.html):
  empréstimo condicional, layout e alinhamento.
- [Documentação do crate `memchr`](https://docs.rs/memchr/latest/memchr/):
  busca vetorizada de bytes e iteradores.
- [Documentação do crate `smallvec`](https://docs.rs/smallvec/latest/smallvec/)
  e [`bytes`](https://docs.rs/bytes/latest/bytes/): armazenamento inline e
  fatias compartilhadas sem cópia.
- [Rust Performance Book](https://nnethercote.github.io/perf-book/): cache,
  alocação, bound checks e técnicas de profiling.
- [LLVM: Profile-guided optimization](https://llvm.org/docs/Profile-guidedOptimization.html)
  e [BOLT](https://github.com/llvm/llvm-project/tree/main/bolt): PGO e
  pós-linkagem.
- [Valgrind/Cachegrind](https://valgrind.org/docs/manual/cg-manual.html):
  contagem de acessos a cache e misses.
