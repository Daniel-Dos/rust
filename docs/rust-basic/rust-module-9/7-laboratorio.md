---
sidebar_position: 7
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Laboratório: testes no CRUD

**Objetivo:** cobrir o `crud-core` com testes unitários, de integração e doc
tests, e amarrar `fmt`, `clippy` e `test` em um pipeline de CI.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado do módulo. Faça quando quiser
praticar.
:::

## Preparação

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Você parte do workspace do Módulo 08: `crud-core` (biblioteca) e `crud-cli`
(binário). Se não tiver o código, recrie `Produto`, `Repositorio` e `total` no
`crud-core`.

Os blocos abaixo são **estáticos**: envolvem múltiplos arquivos e comandos
Cargo, então rode no seu projeto local, não no Playground.

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, representando a prática de cobrir o CRUD com testes unitários, de integração e doc tests."
    caption="Cada passo adiciona uma camada de teste e um portão de qualidade."
    size="small"
/>

</div>
</div>

## Estrutura final

```text showLineNumbers
crud/
├── .github/
│   └── workflows/
│       └── ci.yml
└── crates/
    └── crud-core/
        ├── src/
        │   ├── lib.rs
        │   ├── dominio.rs
        │   └── repositorio.rs
        ├── tests/
        │   ├── common/
        │   │   └── mod.rs
        │   └── repositorio.rs
        └── Cargo.toml
```

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-modulo-9" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Unitários" default>

  **Tarefas:**

  1. adicione `#[cfg(test)] mod tests` em `dominio.rs`;
  2. teste o caso válido verificando `nome` e `preco`;
  3. teste nome vazio, preço zero e preço negativo;
  4. use nomes que descrevem a regra.

  <InteractiveCodeSnippet
      src="code/mod9/lab/dominio-testes.rs"
      allowExecute={false}
      allowEdit={false} />

  **Verificação:**

  ```bash showLineNumbers
  cargo test -p crud-core --lib
  ```

  **Critérios de aceite:**

  - cada teste cobre um comportamento;
  - os casos de erro usam `is_err()`;
  - nomes legíveis no relatório do `cargo test`.

  </TabItem>
  <TabItem value="passo-2" label="2 · Unitários do repositório">

  **Tarefas:**

  1. teste inserir e buscar;
  2. teste remover, incluindo o erro para id inexistente;
  3. teste `listar` com mais de um item;
  4. derive `PartialEq` no erro para comparar variantes;
  5. extraia um helper `fn produto(id: u32, nome: &str, preco: f64) -> Produto` e
     use nos testes;
  6. escreva um teste orientado a tabela para `total` com quatro casos.

  <InteractiveCodeSnippet
      src="code/mod9/lab/repositorio-testes.rs"
      allowExecute={false}
      allowEdit={false} />

  **Verificação:**

  ```bash showLineNumbers
  cargo test -p crud-core --lib
  ```

  **Dica:** um helper `fn produto(id: u32, nome: &str, preco: f64) -> Produto`
  evita repetir a construção em cada teste. Na tabela, inclua uma descrição do
  caso para identificar qual entrada falhou.

  **Critérios de aceite:**

  - o helper tem valores válidos por padrão;
  - a tabela cobre caso válido, lista vazia e dois preços;
  - a mensagem de falha identifica o caso testado.

  </TabItem>
  <TabItem value="passo-3" label="3 · Integração">

  **Tarefas:**

  1. crie `tests/common/mod.rs` com um repositório populado;
  2. crie `tests/repositorio.rs` com o fluxo inserir, buscar e remover;
  3. importe apenas a API pública (`use crud_core::...`);
  4. rode só esse arquivo com `--test`;
  5. adicione um teste de carga com `#[ignore]` e rode com `--ignored`;
  6. rode com `-- --test-threads=1` e confirme que o resultado não muda.

  <InteractiveCodeSnippet
      src="code/mod9/lab/common-mod.rs"
      allowExecute={false}
      allowEdit={false} />

  <InteractiveCodeSnippet
      src="code/mod9/lab/integracao-testes.rs"
      allowExecute={false}
      allowEdit={false} />

  ```bash showLineNumbers
  cargo test -p crud-core --test repositorio
  cargo test -p crud-core --test repositorio -- --ignored
  cargo test -p crud-core --test repositorio -- --test-threads=1
  ```

  **Critérios de aceite:**

  - `common/mod.rs` não aparece como suíte com `running 0 tests`;
  - o teste não usa `use super::*`;
  - o teste não acessa campo privado;
  - o teste `#[ignore]` só roda com `--ignored`;
  - serializar os testes não muda o resultado.

  </TabItem>
  <TabItem value="passo-4" label="4 · Doc tests">

  **Tarefas:**

  1. documente `total` com um exemplo executável;
  2. documente `Estoque` com um exemplo executável;
  3. adicione um exemplo `no_run` para leitura de arquivo;
  4. adicione um `should_panic` que documente uma operação inválida;
  5. adicione um `compile_fail` que use `total` sem importar o crate;
  6. rode `cargo test --doc`.

  <InteractiveCodeSnippet
      src="code/mod9/lab/doc-test-lib.rs"
      allowExecute={false}
      allowEdit={false} />

  ```bash showLineNumbers
  cargo test -p crud-core --doc
  ```

  **Critérios de aceite:**

  - os exemplos usam a API pública sem `use super`;
  - `cargo test --doc` passa;
  - exemplos que dependem de ambiente usam `no_run`;
  - `should_panic` e `compile_fail` falham de propósito e passam no `cargo test`;
  - `text` é usado para diagramas, não para código.

  </TabItem>
  <TabItem value="passo-5" label="5 · Qualidade e CI">

  **Tarefas:**

  1. rode `cargo fmt --all -- --check`;
  2. rode `cargo clippy --workspace --all-targets --all-features -- -D warnings`;
  3. correção até passar;
  4. crie `.github/workflows/ci.yml` com os três portões;
  5. opcionalmente, adicione um job de cobertura.

  ```yaml showLineNumbers
  # .github/workflows/ci.yml
  name: CI

  on:
    push:
      branches: [main]
    pull_request:

  jobs:
    qualidade:
      runs-on: ubuntu-latest
      steps:
        - uses: actions/checkout@v4
        - uses: dtolnay/rust-toolchain@stable
          with:
            components: rustfmt, clippy
        - uses: Swatinem/rust-cache@v2
        - run: cargo fmt --all -- --check
        - run: cargo clippy --workspace --all-targets --all-features -- -D warnings
        - run: cargo test --workspace --all-features
  ```

  **Critérios de aceite:**

  - o workflow roda em `push` e `pull_request`;
  - os três comandos passam localmente antes de subir;
  - nenhum `#[allow]` sem justificativa.

  </TabItem>
  <TabItem value="desafio" label="Desafio">

  **Tarefas:**

  1. adicione `--fail-under-lines` ao job de cobertura;
  2. exclua `tests/` e `src/bin/` do cálculo;
  3. crie um fake do trait `ArmazenamentoTexto` da aula 4 que falha e teste a
     propagação do erro;
  4. adicione um teste de persistência com `tempfile` em `[dev-dependencies]`;
  5. meça o tempo do pipeline antes e depois do cache.

  **Critério extra:** o limite de cobertura deve ser menor que o valor atual,
  para o pipeline nascer verde e evoluir.

  </TabItem>
</Tabs>

## Critérios de aceite gerais

- [ ] `cargo test --workspace --all-features` passa;
- [ ] `cargo fmt --all -- --check` passa;
- [ ] `cargo clippy --workspace --all-targets --all-features -- -D warnings`
      passa;
- [ ] há testes unitários, de integração e doc tests;
- [ ] `common/mod.rs` não é executado como suíte;
- [ ] nenhum teste depende de ordem ou de caminho fixo;
- [ ] o CI roda os três portões em cada PR.

<LessonComplete
    moduleId="rust-basic-module-9"
    lessonId="7-laboratorio"
/>

Siga para a [conclusão](./8-conclusao.md), faça o quiz e gere seu certificado.
