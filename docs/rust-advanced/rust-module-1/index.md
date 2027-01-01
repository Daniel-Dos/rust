---
sidebar_position: 0
sidebar_label: Arquitetura de sistemas e APIs
pagination_label: 'Trilha avançada: Módulo 01'
---

import LessonFigure from '@site/src/components/LessonFigure';

<div className="row">
<div className="col">

# Arquitetura de sistemas e APIs em Rust

Você já construiu uma API e evoluiu um serviço até a operação. Agora o problema
muda de escala: como organizar um sistema em Rust para que fronteiras de crates,
APIs públicas, ownership e operação continuem previsíveis quando o código
cresce e ganha novos módulos?

Nesta trilha o projeto condutor é o **`armazem`**, um serviço de
chave-valor com motor de armazenamento próprio. O Módulo 01 começa pelo
esqueleto: um workspace com domínio e portas separados dos adapters, uma API
pública pequena o bastante para evoluir sem quebrar clientes e uma CLI em
memória que já roda comandos de ponta a ponta.

</div>
<div className="col col--4 text--center">

<LessonFigure
    name="cargo"
    alt="Ferris montando um conjunto de caixas de Cargo empilhadas em camadas, representando crates e dependências de um workspace."
    caption="Arquitetura em Rust começa pelas fronteiras que o compilador consegue cobrar."
    size="small"
/>

</div>
</div>

> **Códigos das aulas e do laboratório:** [`lets-rust-codigo/avancado/mod19`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod19)

## Objetivos de aprendizagem

Ao final do módulo, você será capaz de:

- dividir um sistema em crates e workspaces com dependências acíclicas e
  fronteiras claras entre domínio, portas e adapters;
- projetar uma API pública pequena, com invariantes no construtor, erros
  extensíveis e mudanças avaliadas contra semver;
- usar ownership, empréstimo e handles clonáveis como decisões explícitas de
  concorrência e contenção;
- comparar monólito modular, atores e supervisão, escolhendo a topologia e
  registrando a decisão;
- tratar operação como requisito de arquitetura: configuração validada,
  saúde, encerramento gracioso e erros de borda sem vazar detalhes internos.

## Aulas

1. [Fronteiras de crates e workspaces em escala](./1-fronteiras-crates.md):
   módulos não são fronteiras de compilação, dependências acíclicas, regra do
   órfão, features e o grafo do `armazem`.
2. [Design de API pública e semver](./2-design-api-publica-semver.md): newtypes
   validados, tipos opacos, `#[non_exhaustive]`, `#[must_use]`, traits seladas
   e o que quebra compatibilidade.
3. [Ownership como fronteira de concorrência](./3-ownership-concorrencia.md):
   mover, emprestar, clonar handles, `Arc`, supertraits `Send + Sync` e por que
   lock guard não atravessa a API.
4. [Topologia: monólito modular, atores e supervisão](./4-topologia-atores.md):
   ator dono dos dados, comandos móveis, canais limitados, supervisão e quando
   separar em processos.
5. [Operação como requisito de arquitetura](./5-operacao-arquitetura.md):
   configuração tipada, readiness, encerramento gracioso, erros de borda,
   observabilidade e ADRs.
6. [Laboratório](./6-laboratorio.md) (opcional): montar o workspace `armazem`
   em quatro etapas cumulativas, com domínio, adapter em memória, CLI e
   verificação de operação.
7. [Conclusão](./7-conclusao.md): resumo, quiz e certificado do módulo.

## O cenário condutor

O `armazem` guarda valores binários por chave textual. Nesta trilha ele cresce
por estágios, e cada módulo parte do estado funcional deixado pelo anterior:

1. **Módulo 01:** workspace, tipos validados, porta `Armazem`, adapter em
   memória e CLI com configuração validada e encerramento gracioso.
2. **Módulo 02:** sharding, contadores atômicos, filas limitadas e testes de
   concorrência sobre o mesmo armazenamento.
3. **Módulos seguintes:** runtime e reactor próprios, protocolo binário sobre
   TCP, WAL com `mmap` e FFI, performance de baixo nível, consenso,
   replicação e observabilidade.

O laboratório não precisa de Docker, Postgres, RabbitMQ nem rede. O workspace
inteiro compila com a toolchain Rust 1.100 e usa apenas a biblioteca padrão.

```mermaid
flowchart LR
    accTitle: Estágios de evolução do armazem na trilha avançada
    accDescr: O armazem começa como workspace em memória com porta e CLI no Módulo 01, ganha concorrência no Módulo 02, runtime e protocolo próprios no Módulo 03, protocolo binário no Módulo 04, persistência com WAL no Módulo 05, unsafe, FFI e mmap no Módulo 06 e performance no Módulo 07; sistemas distribuídos e observabilidade fecham a trilha nos Módulos 08 a 10.
    M1["Módulo 01: workspace, porta e CLI em memória"] --> M2["Módulo 02: sharding, atomics e atores"]
    M2 --> M3["Módulo 03: async, runtime próprio e reactor"]
    M3 --> M4["Módulo 04: protocolo binário sobre TCP"]
    M4 --> M5["Módulo 05: WAL, fsync e recuperação"]
    M5 --> M6["Módulo 06: unsafe, memória, FFI e mmap"]
    M6 --> M7["Módulo 07: performance e data-oriented design"]
    M7 --> M8["Módulos 08 a 10: distribuídos e observabilidade"]
```

## Infraestrutura local

Os exemplos do módulo usam apenas `std` e rodam no Rust Playground ou em
qualquer crate local. Para acompanhar o laboratório, crie o workspace
`armazem` com Cargo:

```bash showLineNumbers
cargo new --lib armazem/crates/armazem-core
cargo new --lib armazem/crates/armazem-store
cargo new armazem/crates/armazem-cli
```

Os snippets das aulas estão no repositório de códigos:

```bash showLineNumbers
git clone https://github.com/Daniel-Dos/lets-rust-codigo
cd lets-rust-codigo/avancado/mod19
cargo run -p mod19-aulas --bin aula-ownership-handle
```

## Dependências do módulo

Nenhuma crate externa é necessária. O workspace usa `edition = "2024"`,
`resolver = "3"` e Rust 1.100:

```toml showLineNumbers
[workspace]
members = [
    "aulas",
    "armazem/crates/armazem-core",
    "armazem/crates/armazem-store",
    "armazem/crates/armazem-cli",
]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
publish = false
license = "MIT"
rust-version = "1.100"
```

## Pré-requisitos

Conclua a [trilha básica](../../rust-basic/estrutura.md) e a
[trilha intermediária](../../rust-middle/estrutura.md). Este módulo assume
ownership, borrowing, lifetimes, traits, erros, `Send`/`Sync`, threads,
`Arc<Mutex<_>>`, canais, `async` e noções de operação que você já aplicou nos
módulos anteriores. Rust avançado é sobre **decisões de projeto**, não sobre
repetir a sintaxe.

## Como usar os códigos

Cada pasta `avancado/modNN` do `lets-rust-codigo` é um workspace Cargo
independente que espelha os snippets de `static/code/` do site. O laboratório
deste módulo também existe lá em estado final compilável:

```bash showLineNumbers
cd avancado/mod19
cargo check --workspace --all-targets
cargo test --workspace

printf 'inserir sku-1 abc\nobter sku-1\nlistar\nencerrar\n' \
  | cargo run -q -p armazem-cli
```

O [`desafio-final-rust`](https://github.com/Daniel-Dos/desafio-final-rust)
recebe a implementação integrada completa do `armazem` ao final da trilha; os
laboratórios deste repositório são o passo a passo executável de cada módulo.

## Estado do `armazem` ao final deste módulo

O workspace compila e passa nos testes com três crates; a CLI já atende
comandos em memória e encerra de forma graciosa:

```bash showLineNumbers
cd avancado/mod19
cargo check --workspace --all-targets
cargo test --workspace
printf 'inserir sku-1 abc\nobter sku-1\nlistar\nencerrar\n' \
  | cargo run -q -p armazem-cli
```

Saída esperada:

```text
pronto=true modo=memoria prefixo=sku-
ok: inserido sku-1 (3 bytes)
ok: sku-1=abc
ok: [sku-1]
encerrando: 4 operações, 0 erros
shutdown: encerrado=true operações=4 erros=0
```

O Módulo 02 parte exatamente deste workspace e substitui o `Mutex` único por
shards, contadores atômicos e fila limitada, mantendo a porta `Armazem` e o
formato dos comandos da CLI.

## Fontes usadas

As aulas conferiram comportamento e APIs em:

- [Rust Book, capítulo 7: gerenciando projetos que crescem](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html):
  packages, crates, módulos e caminhos;
- [Cargo Book: Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
  e [Features](https://doc.rust-lang.org/cargo/reference/features.html):
  `[workspace.dependencies]`, unificação de features e features aditivas;
- [Rust Reference: Visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html)
  e [Trait implementation coherence](https://doc.rust-lang.org/reference/items/implementations.html#trait-implementation-coherence):
  visibilidade, regra do órfão e coerência de traits;
- [Cargo Book: SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html):
  mudanças compatíveis e breaking na API pública;
- [Rust Edition Guide](https://doc.rust-lang.org/stable/edition-guide/): edition
  2024.

## O que vem depois

O [Módulo 02: Concorrência avançada](../rust-module-2/index.md) aprofunda o
mesmo `armazem` com sharding, atomics, memória, `loom` e atores. Veja também a
[ementa completa](../conteudo.md) e a
[estrutura da trilha](../estrutura.md).
