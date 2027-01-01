---
sidebar_position: 0
sidebar_label: unsafe, memória e FFI
pagination_label: 'Trilha avançada: Módulo 06'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# `unsafe`, memória e FFI

O `armazem` dos módulos anteriores já sobrevive a quedas, fala um protocolo
binário e roda sobre um runtime próprio. Tudo isso foi escrito sem `unsafe`
no caminho comum: o compilador provou ausência de corrida e de ponteiro
pendurado. Neste módulo você aprende onde essa prova precisa de ajuda e como
usar `unsafe` sem abrir mão da segurança.

O caminho passa por três habilidades: entender o contrato exato de cada
operação insegura, dominar o layout da memória (`repr(C)`, padding,
`MaybeUninit`, `ManuallyDrop`) e atravessar a fronteira com C sem vazar
ownership nem deixar pânico cruzar a ABI.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="seguranca"
    alt="Ferris segurando um escudo ao lado de um diagrama de memória com blocos alinhados e uma ponte para código C, representando wrappers seguros sobre operações inseguras."
    caption="`unsafe` não é licença para errar: é a promessa, documentada e testada, de que o wrapper mantém as invariantes."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`static/code/mod24`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod24). O workspace Cargo completo do laboratório fica em [`static/code/mod24/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod24/projeto) e também no repositório [`lets-rust-codigo/avancado/mod24`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod24).

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- distinguir o que é *undefined behavior* do que é apenas um bug, e explicar
  por que `unsafe` precisa ficar encapsulado em uma API segura;
- usar `read_unaligned`, `from_utf8_unchecked` e validar precondições antes
  de chamar cada operação insegura, com comentários `SAFETY`;
- prever layout com `#[repr(C)]`, medir offsets e padding com `offset_of!`,
  e usar `MaybeUninit` e `ManuallyDrop` sem inicializar ou liberar duas vezes;
- escrever uma abstração segura com `unsafe` interno (`UnsafeCell`,
  `MaybeUninit`, atomics) e auditar `Send`/`Sync` com um argumento de
  publicação e exclusão;
- declarar funções C com `unsafe extern "C"`, compilar código C com `cc`,
  converter `CString`/`CStr`, tratar callbacks e conter pânicos com
  `catch_unwind` antes da ABI;
- encapsular `mmap` com `memmap2` em uma API que não expõe `&mut [u8]` nem
  deixa `unsafe` escapar, e explicar os riscos de `SIGBUS` e escrita
  concorrente.

## Aulas

1. [Contratos de `unsafe` e UB](./1-contratos-unsafe-ub.md): o que o
   compilador não verifica, invariantes de validade, aliasing, comentários
   `SAFETY` e o padrão de fronteira segura.
2. [`MaybeUninit`, layout e `ManuallyDrop`](./2-maybeuninit-layout.md):
   `repr(C)`, offsets e padding, inicialização sem valor intermediário e
   destruição controlada.
3. [Abstrações seguras e `Send`/`Sync`](./3-abstracoes-seguras-send-sync.md):
   `UnsafeCell`, publicação com `Acquire`/`Release`, uma célula de uso único e
   a auditoria de threads.
4. [FFI com C: ownership, callbacks e pânico](./4-ffi-c-ownership-callbacks.md):
   ABI C, `CString`/`CStr`, `cc` no `build.rs`, comparadores, callbacks e
   `catch_unwind` no limite.
5. [`mmap` com `memmap2` e auditoria](./5-mmap-memmap2-auditoria.md): mapear
   arquivo somente leitura, validar limites antes de ler, lidar com arquivo
   vazio e reconhecer `SIGBUS`.
6. [Laboratório](./6-laboratorio.md) (opcional): quatro etapas cumulativas
   com wrapper C, mmap, snapshot comprimido e testes de robustez.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O `armazem` chega do Módulo 05 com `armazem-wal` (registro com CRC32C) e
`armazem-persist` (segmentos, snapshot `ARMS` e replay). No Módulo 06 ele
ganha:

- **`armazem-ffi`**: wrapper 100% seguro sobre uma pequena biblioteca C local
  (`native/armazem_nativo.c`) com CRC32C e compressão RLE; o `build.rs` usa
  `cc` e nenhum `unsafe` vaza pela API pública.
- **`armazem-mmap`**: leitura de segmentos por `mmap` com `memmap2`,
  `ArquivoMapeado` e `SegmentoMapeado`, incluindo o caso de arquivo vazio.
- **snapshot v2 `ARMZ`**: o snapshot comprimido pela lib C, com
  retrocompatibilidade de leitura para `ARMS`.
- **`--mmap`** no `armazem-cli` e no `armazem-server`: a verificação passa a
  ler snapshot e segmentos por mapeamento somente leitura.

```mermaid
flowchart LR
    accTitle: Evolucao do armazem no Modulo 06
    accDescr: O snapshot passa a ser comprimido pela biblioteca C atraves do wrapper armazem-ffi, e a verificacao e os segmentos podem ser lidos por mmap atraves do armazem-mmap. O armazem-cli e o armazem-server expõem a flag mmap.
    WAL["armazem-wal<br/>CRC32C em Rust"] --> PERSIST["armazem-persist<br/>snapshot ARMZ + ARMS"]
    C["nativo.c<br/>CRC32C + RLE"] --> FFI["armazem-ffi<br/>wrapper seguro"]
    FFI --> PERSIST
    PERSIST --> CLI["armazem-cli<br/>--mmap"]
    PERSIST --> SRV["armazem-server<br/>--mmap"]
    PERSIST --> MMAP["armazem-mmap<br/>SegmentoMapeado"]
    MMAP --> CLI
    MMAP --> SRV
```

A regra que atravessa todo o módulo: **o `unsafe` fica pequeno, documentado
e cercado de testes**. Quem chama `comprimir`, `abrir` ou `verificar_com_mmap`
não precisa saber que existe um bloco inseguro por baixo.

## Laboratório

O [laboratório](./6-laboratorio.md) é opcional e tem quatro etapas
cumulativas: wrapper FFI sobre a biblioteca C, leitura de segmentos com
`mmap`, integração do snapshot comprimido no `armazem-persist` e auditoria
de robustez com corte de cauda e corrupção. As soluções isoladas ficam em
`static/code/mod24/lab/` e o workspace completo em
[`static/code/mod24/projeto`](https://github.com/Daniel-Dos/rust/tree/main/static/code/mod24/projeto).

## Fontes usadas

As aulas conferiram comportamento e APIs em:

- [The Rust Reference: Behavior considered undefined](https://doc.rust-lang.org/reference/behavior-considered-undefined.html):
  lista de comportamentos indefinidos, aliasing, ponteiros, alinhamento e o
  conceito de código *sound*.
- [Rustonomicon](https://doc.rust-lang.org/nomicon/): contratos de `unsafe`,
  `MaybeUninit`, `ManuallyDrop`, `UnsafeCell` e FFI.
- [Rust Edition Guide: Unsafe attributes](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-attributes.html):
  `#[unsafe(no_mangle)]` e demais atributos que exigem `unsafe` na edition 2024.
- [`std::mem::MaybeUninit`](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html):
  invariante de inicialização, `assume_init`, `assume_init_read` e
  `array_assume_init`.
- [`std::mem::ManuallyDrop`](https://doc.rust-lang.org/std/mem/struct.ManuallyDrop.html)
  e [`std::mem::offset_of!`](https://doc.rust-lang.org/std/mem/macro.offset_of.html):
  controle de `Drop` e posição dos campos.
- [`std::panic::catch_unwind`](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html)
  e [`unsafe extern`](https://doc.rust-lang.org/reference/items/external-blocks.html):
  contenção de pânico na fronteira C e blocos externos inseguros.
- [`memmap2::MmapOptions`](https://docs.rs/memmap2/latest/memmap2/struct.MmapOptions.html):
  `map`, mapa somente leitura, segurança e comportamento com arquivo vazio.
- [Crate `cc`](https://docs.rs/cc/latest/cc/): compilação de código C em
  `build.rs`.
