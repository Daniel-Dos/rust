---
sidebar_position: 6
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonFigure from '@site/src/components/LessonFigure';
import LessonComplete from '@site/src/components/LessonComplete';

# Laboratório: store sharded do `armazem`

<div className="row">
<div className="col">

**Objetivo:** evoluir o workspace `armazem` do Módulo 01 em quatro etapas
cumulativas: contrato extensível e métricas atômicas, store com sharding, ator
de importação com fila limitada e composition root com CLI, testes de
concorrência e `loom`.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado. Ele fecha as aulas 1 a 5;
faça depois delas.
:::

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco conectando um painel com shards, um ator de importação e uma fila limitada no workspace armazem."
    caption="Quatro etapas cumulativas: cada uma compila e passa nos próprios testes."
    size="small"
/>

</div>
</div>

## Preparação

Pré-requisitos:

- [Modelo de memória e `Ordering`](./1-modelo-memoria-ordering.md);
- [Atomics, CAS, ABA e spinlock](./2-atomics-cas-aba-spinlock.md);
- [Estruturas lock-free e filas limitadas](./3-lock-free-filas-limitadas.md);
- [Sharding, atores e contenção](./4-sharding-atores-contencao.md);
- [Testes de concorrência com `loom` e estresse](./5-testes-concorrencia-loom-estresse.md).

Parta do workspace `armazem` terminado no Módulo 01 — com `armazem-core`,
`armazem-store` e `armazem-cli` — e adicione a quarta crate:

```bash showLineNumbers
cd armazem
cargo new --lib crates/armazem-import
```

Substitua o `Cargo.toml` da raiz para incluir a nova crate:

```toml showLineNumbers
[workspace]
members = [
    "crates/armazem-core",
    "crates/armazem-store",
    "crates/armazem-import",
    "crates/armazem-cli",
]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
publish = false
license = "MIT"
rust-version = "1.100"

[workspace.lints.rust]
dead_code = "allow"
unused_imports = "allow"
unused_variables = "allow"
```

A crate nova depende só do core:

```toml showLineNumbers
[package]
name = "armazem-import"
version.workspace = true
edition.workspace = true
publish.workspace = true
license.workspace = true
rust-version.workspace = true

[lints]
workspace = true

[dependencies]
armazem-core = { path = "../armazem-core" }
```

O `armazem-store` ganha `loom` apenas para testes e o `armazem-cli` passa a
depender de `armazem-import`:

```toml showLineNumbers
# armazem-store/Cargo.toml
[dependencies]
armazem-core = { path = "../armazem-core" }

[dev-dependencies]
loom = "0.7.3"
```

```toml showLineNumbers
# armazem-cli/Cargo.toml
[dependencies]
armazem-core = { path = "../armazem-core" }
armazem-import = { path = "../armazem-import" }
armazem-store = { path = "../armazem-store" }
```

O runtime do laboratório continua usando só `std` e as crates do workspace.
`loom` é dependência de teste; o código de produção não o importa.

:::info[Código inicial e solução]
Os snippets marcados como “inicial” têm `TODO` e não passam nos testes até você
resolver. Os snippets de solução são os arquivos completos do workspace. A
referência final também está em
[`lets-rust-codigo/avancado/mod20`](https://github.com/Daniel-Dos/lets-rust-codigo/tree/main/avancado/mod20)
para consulta ou para rodar direto.
:::

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-avancado-modulo-2" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Contrato e métricas" default>

  **Objetivo:** evoluir `crates/armazem-core/src/lib.rs` mantendo a porta
  `Armazem` e os tipos do Módulo 01, acrescentando erros e um handle de
  métricas atômicas.

  **Tarefas:**

  1. Acrescente `Configuracao(String)` e `Sobrecarga` a `ErroArmazem` e trate
     as duas no `Display`. O enum continua `#[non_exhaustive]`.
  2. Crie `Metricas`, clonável, com `Arc<Contadores>` e `AtomicU64` para
     `insercoes`, `leituras`, `remocoes`, `erros` e `importados`.
  3. Implemente `Metricas::nova`, os métodos `registrar_*` com
     `Ordering::Relaxed` e `snapshot() -> MetricasSnapshot`.
  4. Documente que os contadores são independentes e que o snapshot não é um
     retrato atômico entre todos os campos.
  5. Mantenha os quatro testes do Módulo 01 e adicione testes de métricas,
     incluindo contagem concorrente com threads.

  :::tip[Dica]
  `Metricas` é um handle: cada `clone()` compartilha o mesmo `Arc`. Os
  contadores são independentes, então `fetch_add(Relaxed)` é a ordem correta;
  não use CAS para algo que é simplesmente aditivo.
  :::

  Código inicial (`crates/armazem-core/src/lib.rs`, trechos novos):

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-1-core-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-1-core-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo test -p armazem-core
  ```

  Saída esperada (resumo):

  ```text
  running 6 tests
  test testes::chave_rejeita_vazia_e_espacos ... ok
  test testes::chave_rejeita_acima_do_limite ... ok
  test testes::valor_aceita_vazio_e_rejeita_grande ... ok
  test testes::metricas_comecam_zeradas ... ok
  test testes::metricas_contam_em_threads ... ok

  test result: ok. 6 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-2" label="2 · Store sharded">

  **Objetivo:** trocar o `Mutex` único de `Memoria` por `ArmazemSharded` em
  `crates/armazem-store/src/lib.rs`, sem mudar a porta `Armazem`.

  **Tarefas:**

  1. Guarde `Arc<Vec<Mutex<BTreeMap<String, Vec<u8>>>>>` e um handle
     `Metricas`; derive `Clone` para compartilhar o estado.
  2. Valide `novo(shards)` em `1..=MAX_SHARDS` (`MAX_SHARDS = 64`), devolvendo
     `ErroArmazem::Configuracao`.
  3. Calcule o shard com FNV-1a estável em um único método `indice`.
  4. Converta lock envenenado em `ErroArmazem::FalhaInterna`.
  5. Atualize as métricas: `insercoes` no sucesso de `inserir`, `leituras` a
     cada `obter`, `remocoes` no sucesso de `remover`, `erros` em falhas do
     adapter.
  6. Em `listar`, trave um shard por vez, recolha as chaves que casam com o
     prefixo, ordene globalmente e reconstrua `Chave::nova`.
  7. Exponha `metricas()`, `metricas_snapshot()`, `shards()` e `quantidade()`;
     mantenha os testes de contrato do Módulo 01 adaptados para o novo nome.

  :::tip[Dica]
  `listar` não é um snapshot global: lock por shard de cada vez evita segurar
  todos os locks e evita ciclo de espera. Filtre por `starts_with` antes de
  clonar as strings para não alocar chaves que serão descartadas.
  :::

  Código inicial (`crates/armazem-store/src/lib.rs`):

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-2-store-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-2-store-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo test -p armazem-store
  ```

  Saída esperada (resumo):

  ```text
  running 8 tests
  test testes::rejeita_quantidade_invalida_de_shards ... ok
  test testes::contrato_inserir_obter_sobrescrever ... ok
  test testes::contrato_chave_ausente_e_remocao ... ok
  test testes::contrato_listar_ordenado_entre_shards ... ok
  test testes::clone_compartilha_estado_e_outras_chaves ... ok
  test testes::metricas_contam_sucesso_e_erro ... ok
  test testes::insercoes_concorrentes_preservam_chaves_e_contadores ... ok
  test testes::leitores_e_escritor_concorrentes_veem_valor_inteiro ... ok

  test result: ok. 8 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-3" label="3 · Ator de importação">

  **Objetivo:** implementar o ator `Importador` em
  `crates/armazem-import/src/lib.rs` com fila limitada, confirmação por item,
  backpressure e encerramento com dreno.

  **Tarefas:**

  1. Valide `capacidade` em `1..=MAX_CAPACIDADE` (`MAX_CAPACIDADE = 1024`),
     devolvendo `ErroArmazem::Configuracao`.
  2. Crie `sync_channel(capacidade)` e mova `Receiver`, `Arc<dyn Armazem>` e
     `Metricas` para uma thread nomeada `armazem-importador`.
  3. Cada `Mensagem` leva `Chave`, `Valor` e um `SyncSender<Resultado<()>>` de
     capacidade 1. O worker chama `armazem.inserir`, conta
     `metricas.registrar_importado()` apenas no sucesso e responde.
  4. `importar` usa `send` (bloqueia quando a fila está cheia) e aguarda a
     confirmação; `tentar_importar` usa `try_send` e mapeia `Full` para
     `ErroArmazem::Sobrecarga` devolvendo uma `Confirmacao`.
  5. `encerrar(&mut self)` fecha o canal, faz `join` no worker e é idempotente.
     Implemente `Drop` chamando `encerrar` para não deixar thread pendurada.
  6. Escreva testes com um armazém falso: importação e contagem, dreno no
     encerramento, capacidade inválida e fila cheia sem bloqueio. No teste de
     fila cheia, bloqueie o worker com canais em vez de `sleep`.

  :::tip[Dica]
  O canal de confirmação é separado do canal de comandos; por isso o worker
  nunca fica preso esperando o chamador. Para o teste de `Sobrecarga`, use um
  `Armazem` falso cujo `inserir` sinaliza que começou e espera um canal de
  liberação: com o worker ocupado e a fila de capacidade 1 cheia, o terceiro
  `tentar_importar` falha de forma determinística.
  :::

  Código inicial (`crates/armazem-import/src/lib.rs`):

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-3-importador-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência (tente antes de abrir)</summary>

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-3-importador-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação:**

  ```bash showLineNumbers
  cargo test -p armazem-import
  ```

  Saída esperada (resumo):

  ```text
  running 4 tests
  test testes::rejeita_capacidade_invalida ... ok
  test testes::importa_e_conta_importados ... ok
  test testes::encerrar_drena_a_fila ... ok
  test testes::fila_cheia_devolve_sobrecarga_sem_bloquear ... ok

  test result: ok. 4 passed; 0 failed
  ```

  </TabItem>

  <TabItem value="passo-4" label="4 · CLI e testes">

  **Objetivo:** ligar as peças na CLI, aceitar `--shards` e `--capacidade`,
  adicionar `importar` e `metricas`, drenar a fila no shutdown e cobrir o store
  com estresse e modelo `loom`.

  **Tarefas:**

  1. Em `crates/armazem-cli/src/config.rs`, acrescente `shards` (padrão 8) e
     `capacidade` (padrão 64) a `Config`; aceite `--shards <N>` e
     `--capacidade <N>` com os limites `MAX_SHARDS` e `MAX_CAPACIDADE`;
     rejeite números fora da faixa ou não numéricos.
  2. Em `crates/armazem-cli/src/main.rs`, construa `ArmazemSharded` e
     `Importador`, guarde `Arc<dyn Armazem>` e `Metricas`, preserve os comandos
     e as saídas do Módulo 01 e adicione:
     - `importar <chave> <valor>` → `ok: importado <chave> (<n> bytes)`;
     - `metricas` → `ok: shards=<n> capacidade=<n> insercoes=<n> leituras=<n> remocoes=<n> erros=<n> importados=<n>`.
  3. Mantenha `pronto=true`, `saude`, `encerrar`, contagem de operações/erros e
     códigos de saída 1 e 2. Chame `importador.encerrar()` antes de imprimir o
     `shutdown`; trate `Configuracao` e `Sobrecarga` em `erro_dominio`.
  4. Crie `crates/armazem-store/tests/concorrencia.rs` com o teste de estresse
     do store e de leitores/escritor.
  5. Crie `crates/armazem-store/tests/loom_modelo.rs` com o modelo de dois
     incrementos CAS usando tipos do `loom`.

  :::tip[Dica]
  O comando `metricas` usa o `MetricasSnapshot`; não exponha os atomics. A
  inserção feita por `importar` atravessa o mesmo `Armazem::inserir`, então
  aparece em `insercoes` e em `importados`. Erros de chave/valor inválidos
  acontecem antes do adapter e não entram no contador `erros` do store; erros
  como chave ausente entram.
  :::

  Código inicial (`crates/armazem-cli/src/config.rs`):

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-4-config-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência de `config.rs`</summary>

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-4-config-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  Código inicial (`crates/armazem-cli/src/main.rs`):

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-4-main-inicial.rs"
      allowExecute={false}
      allowEdit={false} />

  <details>
  <summary>Solução de referência de `main.rs`</summary>

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-4-main-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  Testes novos (arquivos completos; comece de um arquivo vazio):

  <details>
  <summary>Solução de referência de `tests/concorrencia.rs`</summary>

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-4-concorrencia-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  <details>
  <summary>Solução de referência de `tests/loom_modelo.rs`</summary>

  <InteractiveCodeSnippet
      src="code/mod20/lab/passo-4-loom-solucao.rs"
      allowExecute={false}
      allowEdit={false} />

  </details>

  **Validação e saída esperada:**

  ```bash showLineNumbers
  cargo check --workspace --all-targets
  cargo test --workspace
  cargo test -p armazem-store --test loom_modelo --release

  cargo run -q -p armazem-cli -- --shards 4 --capacidade 2 <<'EOF'
  inserir sku-2 defg
  inserir sku-1 abc
  obter sku-1
  listar
  remover sku-2
  saude
  importar sku-3 xyz
  obter sku-3
  metricas
  encerrar
  EOF
  ```

  Saída esperada da CLI:

  ```text
  pronto=true modo=memoria prefixo=sku-
  ok: inserido sku-2 (4 bytes)
  ok: inserido sku-1 (3 bytes)
  ok: sku-1=abc
  ok: [sku-1, sku-2]
  ok: removido sku-2 (4 bytes)
  ok: pronto=true operações=6 erros=0
  ok: importado sku-3 (3 bytes)
  ok: sku-3=xyz
  ok: shards=4 capacidade=2 insercoes=3 leituras=2 remocoes=1 erros=0 importados=1
  encerrando: 9 operações, 0 erros
  shutdown: encerrado=true operações=9 erros=0
  ```

  Teste também os caminhos de erro e a configuração:

  ```bash showLineNumbers
  printf 'obter ausente\nmetricas\nencerrar\n' | cargo run -q -p armazem-cli --
  echo "exit=$?"

  cargo run -q -p armazem-cli -- --shards 0
  echo "exit=$?"
  ```

  ```text
  pronto=true modo=memoria prefixo=sku-
  erro: chave não encontrada: ausente
  ok: shards=8 capacidade=64 insercoes=0 leituras=1 remocoes=0 erros=1 importados=0
  encerrando: 2 operações, 1 erros
  shutdown: encerrado=true operações=2 erros=1
  exit=1

  erro de configuração: shards invalido: "0" (use um inteiro entre 1 e 64)
  exit=2
  ```

  </TabItem>
</Tabs>

## Critérios de aceite

- [ ] `cargo check --workspace --all-targets` passa sem erros;
- [ ] `cargo test --workspace` passa em todas as crates;
- [ ] `armazem-core` não depende de store, import nem cli;
- [ ] `armazem-import` depende só de `armazem-core`;
- [ ] a porta `Armazem` preserva as quatro operações e os testes de contrato do
      Módulo 01 continuam equivalentes;
- [ ] `ArmazemSharded` distribui por hash estável, valida shards e usa um lock
      por shard;
- [ ] `listar` recolhe todos os shards e devolve chaves ordenadas;
- [ ] métricas usam `AtomicU64` com `Relaxed`, compartilham o mesmo handle por
      `clone` e não perdem incremento no teste concorrente;
- [ ] `Importador` valida a capacidade, bloqueia em `importar`, devolve
      `Sobrecarga` em `tentar_importar` com fila cheia e drena no `encerrar`;
- [ ] a CLI mantém as saídas dos comandos do Módulo 01 e adiciona `importar` e
      `metricas` com os formatos acima;
- [ ] configuração inválida sai com 2; erro de domínio resulta em saída 1;
- [ ] o teste de estresse verifica invariantes com `Barrier` e o modelo `loom`
      passa em `--release`.

## Desafio extra (opcional)

1. Implemente o supervisor do `Importador`: se o worker entrar em panic, o
   handle recria a thread com o mesmo armazém e um canal novo, contabiliza a
   reinicialização em `Metricas` e continua aceitando comandos. Teste com um
   armazém falso que entra em panic na primeira chamada.
2. Adicione um comando `enfileirar <chave> <valor>` na CLI usando
   `tentar_importar`; quando a fila estiver cheia, imprima
   `erro: fila de importação cheia; tente novamente` e continue a operação.
3. Troque a fila do `Importador` por uma `ArrayQueue` (com uma thread
   consumidora e confirmação) e compare o código e os testes. Registre em uma
   ADR 0003 por que o canal da std continua sendo a escolha do laboratório.
4. Escreva um modelo `loom` para uma fila limitada de dois produtores e um
   consumidor e investigue o custo do modelo com `LOOM_MAX_PREEMPTIONS`.

<LessonComplete
    moduleId="rust-advanced-module-2"
    lessonId="6-laboratorio"
/>

O módulo fecha com revisão, quiz e certificado: [Conclusão](./7-conclusao.md).
