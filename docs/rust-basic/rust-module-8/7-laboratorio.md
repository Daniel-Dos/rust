---
sidebar_position: 7
sidebar_label: Laboratório
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Laboratório: CRUD em workspace

**Objetivo:** reorganizar o CRUD dos módulos anteriores em um workspace com
biblioteca, binário e módulo opcional, aplicando visibilidade, dependências e
features.

:::info[Laboratório opcional]
Este laboratório não é exigido para o certificado do módulo. Faça quando quiser
praticar.
:::

## Preparação

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

Você parte do CRUD que já construiu. Se não tiver o código à mão, recrie o
mínimo: um `Produto` com `id`, `nome` e `preco`, e um repositório em memória com
inserir, buscar, remover e listar.

```bash showLineNumbers
mkdir crud && cd crud
cargo new crates/crud-core --lib
cargo new crates/crud-cli --bin
```

Crie o `Cargo.toml` da raiz e ajuste os dois manifestos. Os passos abaixo
mostram o conteúdo de cada arquivo. Como o laboratório envolve vários arquivos e
comandos Cargo, **todos os blocos são estáticos**: rode no seu projeto local,
não no Playground.

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris de jaleco em um laboratório, representando a prática de organizar um CRUD em workspace com biblioteca, binário e feature opcional."
    caption="Cada passo transforma o CRUD em um workspace com camadas."
    size="small"
/>

</div>
</div>

## Estrutura final

```text showLineNumbers
crud/
├── Cargo.toml
├── Cargo.lock
└── crates/
    ├── crud-core/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── dominio.rs
    │       ├── repositorio.rs
    │       └── store.rs
    └── crud-cli/
        ├── Cargo.toml
        └── src/main.rs
```

## Exercícios

<Tabs className="lab-tabs" groupId="laboratorio-modulo-8" defaultValue="passo-1">
  <TabItem value="passo-1" label="1 · Workspace" default>

  **Tarefas:**

  1. crie o `Cargo.toml` virtual na raiz com `members = ["crates/*"]`;
  2. defina `resolver = "3"`;
  3. centralize `version`, `edition` e `license` em `[workspace.package]`;
  4. centralize `thiserror` em `[workspace.dependencies]`.

  ```toml showLineNumbers
  # crud/Cargo.toml
  [workspace]
  members = ["crates/*"]
  resolver = "3"

  [workspace.package]
  version = "0.1.0"
  edition = "2024"
  license = "MIT OR Apache-2.0"

  [workspace.dependencies]
  thiserror = "2"
  crud-core = { path = "crates/crud-core" }
  ```

  **Dica:** sem `resolver` em workspace virtual, o Cargo avisa e usa o padrão
  antigo.

  **Verificação:**

  ```bash showLineNumbers
  cargo metadata --no-deps
  ```

  </TabItem>
  <TabItem value="passo-2" label="2 · crud-core">

  **Tarefas:**

  1. ajuste o `Cargo.toml` de `crud-core` para herdar do workspace;
  2. crie `dominio.rs` com `Produto` e validação;
  3. crie `repositorio.rs` com um erro tipado e o repositório em memória;
  4. exponha apenas o necessário em `lib.rs`;
  5. extraia a validação para `pub(crate) fn validar(...)` e chame no
     construtor;
  6. crie `src/relatorio.rs` com `pub fn total(&[Produto]) -> f64` e declare o
     módulo em `lib.rs`.

  ```toml showLineNumbers
  # crud/crates/crud-core/Cargo.toml
  [package]
  name = "crud-core"
  version.workspace = true
  edition.workspace = true
  license.workspace = true

  [dependencies]
  thiserror.workspace = true
  ```

  <InteractiveCodeSnippet
      src="code/mod8/lab/crud-core-dominio.rs"
      allowExecute={false}
      allowEdit={false} />

  <InteractiveCodeSnippet
      src="code/mod8/lab/crud-core-repositorio.rs"
      allowExecute={false}
      allowEdit={false} />

  <InteractiveCodeSnippet
      src="code/mod8/lab/crud-core-lib.rs"
      allowExecute={false}
      allowEdit={false} />

  **Critérios de aceite:**

  - `Produto` tem `id`, `nome` e `preco` com `pub`;
  - `Produto::novo` rejeita nome vazio e preço não positivo;
  - `validar` é `pub(crate)`, não `pub`;
  - `relatorio::total` usa a API pública do módulo;
  - `Repositorio` não expõe o `HashMap` interno;
  - `buscar` e `remover` devolvem `Result` com erro tipado.

  </TabItem>
  <TabItem value="passo-3" label="3 · crud-cli">

  **Tarefas:**

  1. faça `crud-cli` depender de `crud-core` por herança do workspace;
  2. importe `crud_core::...` (underscore, não hífen);
  3. mantenha o `main` fino: montar, chamar, imprimir;
  4. trate os erros sem `unwrap` cego;
  5. crie `src/bin/semente.rs` para popular o repositório com dados de exemplo;
  6. rode os dois binários e compare a saída.

  ```toml showLineNumbers
  # crud/crates/crud-cli/Cargo.toml
  [package]
  name = "crud-cli"
  version.workspace = true
  edition.workspace = true
  license.workspace = true
  default-run = "crud-cli"

  [dependencies]
  crud-core.workspace = true
  ```

  <InteractiveCodeSnippet
      src="code/mod8/lab/crud-cli-main.rs"
      allowExecute={false}
      allowEdit={false} />

  <InteractiveCodeSnippet
      src="code/mod8/lab/semente.rs"
      allowExecute={false}
      allowEdit={false} />

  **Verificação:**

  ```bash showLineNumbers
  cargo build -p crud-core
  cargo run -p crud-cli
  cargo run -p crud-cli --bin semente
  ```

  **Dica:** sem `default-run`, `cargo run` com dois binários pede `--bin` ou
  `--example`. Se aparecer `unresolved import crud_core`, confira o `name` do
  pacote e se `lib.rs` existe.

  </TabItem>
  <TabItem value="passo-4" label="4 · Feature store">

  **Tarefas:**

  1. adicione ao `crud-core` uma feature `store = []`;
  2. crie `src/store.rs` com um trait `Armazenamento` e uma implementação em
     memória;
  3. esconda o módulo atrás de `#[cfg(feature = "store")]`;
  4. compile com e sem a feature.

  ```toml showLineNumbers
  # crud/crates/crud-core/Cargo.toml (trecho)
  [features]
  default = []
  store = []
  ```

  <InteractiveCodeSnippet
      src="code/mod8/lab/crud-store.rs"
      allowExecute={false}
      allowEdit={false} />

  ```rust showLineNumbers
  // crud/crates/crud-core/src/lib.rs (trecho)
  #[cfg(feature = "store")]
  pub mod store;
  ```

  **Verificação:**

  ```bash showLineNumbers
  cargo build -p crud-core
  cargo build -p crud-core --features store
  cargo test --workspace --all-features
  ```

  **Critérios de aceite:**

  - sem a feature, `store.rs` não é compilado;
  - com a feature, o módulo aparece na documentação;
  - a feature é aditiva: ligar `store` não quebra o código existente.

  </TabItem>
  <TabItem value="passo-5" label="5 · Manifesto">

  **Tarefas:**

  1. adicione ao `crud-cli` as dependências `serde = "1"`, `rand = "~0.8.5"` e
     `anyhow = "=1.0.86"` (o pin exato é só para praticar o operador `=`; em
     projeto real, prefira `anyhow = "1"`);
  2. adicione `tempfile = "3"` em `[dev-dependencies]` do `crud-core`;
  3. escreva o intervalo aceito por cada requisito no formato `>=x, <y`;
  4. rode `cargo tree -p crud-cli` e `cargo tree -d`;
  5. em uma cópia do projeto, apague o `Cargo.lock` e rode
     `cargo build --locked`.

  ```toml showLineNumbers
  # crud/crates/crud-cli/Cargo.toml (trecho)
  [dependencies]
  crud-core.workspace = true
  serde = "1"
  rand = "~0.8.5"
  anyhow = "=1.0.86"

  [dev-dependencies]
  tempfile = "3"
  ```

  **Dica:** `^1` aceita `>=1.0.0, <2.0.0`; `~0.8.5` aceita
  `>=0.8.5, <0.9.0`; `=1.0.86` aceita só `1.0.86`. Se precisar rever a
  semântica, volte à [aula 3](./3-cargo-toml-dependencias.md).

  **Critérios de aceite:**

  - você converte cada requisito para um intervalo;
  - `cargo tree -d` não mostra `serde` nem `rand` duplicados;
  - `--locked` passa com o lock presente e falha quando ele some;
  - `tempfile` é `dev-dependency` e não entra no binário final.

  </TabItem>
  <TabItem value="passo-6" label="6 · Publicação">

  **Tarefas:**

  1. preencha `description`, `license`, `repository`, `rust-version`,
     `keywords` e `categories` do `crud-core`;
  2. documente o crate com `//!` e os itens públicos com `///`;
  3. ative `#![warn(missing_docs)]` em `lib.rs` e resolva os avisos;
  4. rode `cargo doc -p crud-core --no-deps --open`;
  5. rode `cargo package -p crud-core --list` e confira que `target/` ficou de
     fora;
  6. rode `cargo publish -p crud-core --dry-run` (não publique de verdade);
  7. teste a MSRV declarada com a toolchain correspondente.

  **Critérios de aceite:**

  - `cargo doc` não gera avisos de item público;
  - o `.crate` contém apenas os arquivos necessários;
  - `cargo publish --dry-run` passa;
  - você explica por que `crud-cli` não deve ser publicado como biblioteca.

  </TabItem>
  <TabItem value="desafio" label="Desafio">

  **Tarefas:**

  1. crie um terceiro membro, `crud-store`, como biblioteca separada;
  2. mova a implementação de armazenamento para ele;
  3. faça `crud-cli` escolher entre memória e arquivo com um argumento;
  4. mantenha `crud-core` sem depender de `crud-store` (inversão de dependência
     via trait).

  **Critério extra:** o `Cargo.toml` da raiz continua sendo virtual e o único
  `Cargo.lock` fica na raiz.

  ```text showLineNumbers
  crud/
  ├── Cargo.toml
  └── crates/
      ├── crud-core/    # trait Armazenamento
      ├── crud-store/   # impl em arquivo
      └── crud-cli/     # monta a implementação
  ```

  **Dica:** defina o trait em `crud-core` e implemente em `crud-store`. O
  binário é o único que conhece os dois.

  </TabItem>
</Tabs>

## Critérios de aceite gerais

- [ ] existe um único `Cargo.lock` na raiz;
- [ ] `cargo build --workspace` passa;
- [ ] `cargo run -p crud-cli` e `cargo run -p crud-cli --bin semente` executam;
- [ ] `crud-core` não importa `crud-cli`;
- [ ] import cruzado usa o nome com underscore;
- [ ] a feature `store` é opcional e aditiva;
- [ ] os intervalos de versão foram convertidos para `>=x, <y`;
- [ ] `cargo package --list` não inclui `target/`;
- [ ] `cargo publish --dry-run` passa;
- [ ] `cargo fmt` foi executado e os avisos do `clippy` foram avaliados.

<LessonComplete
    moduleId="rust-basic-module-8"
    lessonId="7-laboratorio"
/>

Siga para a [conclusão](./8-conclusao.md), faça o quiz e gere seu certificado.
