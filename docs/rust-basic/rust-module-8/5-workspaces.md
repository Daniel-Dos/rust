---
sidebar_position: 5
sidebar_label: Workspaces
---

import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Workspaces

Quando um projeto cresce para vários pacotes que evoluem juntos, você não quer
gerenciar cada `Cargo.toml` de forma isolada. Um **workspace** reúne pacotes
relacionados, compartilha o `Cargo.lock`, a pasta `target/` e as dependências.

## Objetivo

Ao final desta aula, você será capaz de:

- declarar um workspace com `[workspace]` e `members`;
- diferenciar workspace com pacote raiz de workspace virtual;
- definir `resolver = "3"` e explicar por que ele é obrigatório no virtual;
- compartilhar metadados e dependências com `workspace = true`;
- usar path dependencies entre membros;
- operar o workspace com `-p`, `--workspace`, `cargo metadata` e `cargo tree`;
- organizar os membros em `crates/`.

## O problema

O CRUD tem três responsabilidades: domínio e regras (`crud-core`), interface de
linha de comando (`crud-cli`) e, opcionalmente, armazenamento (`crud-store`).
Se cada uma for um repositório separado, você precisa publicar ou versionar
dependências internas só para compilar. Se for tudo em um pacote, o binário
carrega o que não precisa.

O workspace mantém os pacotes separados logicamente, mas com um único build,
um único lock e dependências internas por `path`.

## Estrutura típica

```text showLineNumbers
crud/
├── Cargo.toml          # manifesto do workspace (virtual)
├── Cargo.lock          # um só para todos os membros
├── target/             # um só para todos os membros
└── crates/
    ├── crud-core/
    │   ├── Cargo.toml
    │   └── src/lib.rs
    ├── crud-cli/
    │   ├── Cargo.toml
    │   └── src/main.rs
    └── crud-store/
        ├── Cargo.toml
        └── src/lib.rs
```

Manter tudo em `crates/` é convenção, não regra. O Cargo aceita qualquer
diretório em `members`, inclusive globs.

## Workspace com pacote raiz

Se o `Cargo.toml` da raiz também tem `[package]`, ele é um membro e o **pacote
raiz**:

```toml showLineNumbers
[workspace]
members = ["crates/*"]

[package]
name = "crud"
version = "0.1.0"
edition = "2024"
```

Comandos rodados na raiz operam no pacote raiz por padrão.

## Workspace virtual

Quando a raiz não tem `[package]`, o workspace é **virtual**: só agrupa
membros. É o formato mais comum em monorepos:

```toml showLineNumbers
[workspace]
members = ["crates/crud-core", "crates/crud-cli"]
resolver = "3"
```

O `resolver` precisa ser explícito no virtual, porque não há `edition` de pacote
raiz para inferir. Na edition 2024, `resolver = "3"` é o resolver que considera
a `rust-version` ao escolher dependências. Use `"3"` em projetos novos.

:::info[`resolver = "3"` e edition 2024]
Um pacote com `edition = "2024"` implica `resolver = "3"`. Em um workspace
virtual não existe edition na raiz, então você escreve `resolver = "3"` à mão.
Um resolver é global para o workspace e ignorado nos pacotes membros.
:::

## Membros e exclusões

```toml showLineNumbers
[workspace]
members = ["crates/*"]
exclude = ["crates/experimental"]
```

`members` aceita caminhos e globs. Toda dependência `path` que more dentro do
workspace se torna membro automaticamente, mas listar explicitamente (ou por
glob) deixa a intenção clara. `exclude` remove um diretório do glob.

## Compartilhando metadados

Você pode centralizar `version`, `edition`, `license` e outros campos em
`[workspace.package]` e herdá-los nos membros:

```toml showLineNumbers
# crud/Cargo.toml
[workspace]
members = ["crates/*"]
resolver = "3"

[workspace.package]
version = "0.2.0"
edition = "2024"
license = "MIT OR Apache-2.0"
repository = "https://github.com/usuario/crud"
```

```toml showLineNumbers
# crud/crates/crud-core/Cargo.toml
[package]
name = "crud-core"
version.workspace = true
edition.workspace = true
license.workspace = true
repository.workspace = true
```

Uma mudança de versão na raiz vale para todos. Campos que não são herdáveis
continuam locais.

## Compartilhando dependências

`[workspace.dependencies]` define uma versão única para dependências externas:

```toml showLineNumbers
# crud/Cargo.toml
[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
thiserror = "2"
tempfile = "3"
crud-core = { path = "crates/crud-core" }
```

Cada membro herda com `workspace = true`:

```toml showLineNumbers
# crud/crates/crud-core/Cargo.toml
[dependencies]
serde.workspace = true
thiserror.workspace = true

[dev-dependencies]
tempfile.workspace = true
```

```toml showLineNumbers
# crud/crates/crud-cli/Cargo.toml
[dependencies]
crud-core = { workspace = true }
```

Regras importantes:

- `[workspace.dependencies]` não aceita `optional`;
- features declaradas no membro são **aditivas** às do workspace;
- a partir do Rust 1.99, `default-features` no membro pode sobrescrever o
  workspace;
- além de `features`, `default-features` e `optional`, não se declara outra
  chave junto de `workspace = true`.

## Operando o workspace

```bash showLineNumbers
cargo build --workspace          # compila todos os membros
cargo test --workspace           # testa todos
cargo build -p crud-cli          # só um pacote
cargo run -p crud-cli            # roda o binário do membro
cargo metadata --no-deps         # lista pacotes e targets do workspace
cargo tree -p crud-core          # árvore de um membro
```

`cargo -p` aceita o nome do pacote, não o caminho. `cargo metadata` produz JSON
e é o que editores e ferramentas usam para descobrir a estrutura.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## Estudo de caso: o CRUD

A divisão natural do CRUD:

| Pacote | Tipo | Responsabilidade |
| --- | --- | --- |
| `crud-core` | lib | `Produto`, validações, trait `Repositorio` |
| `crud-cli` | bin | argumentos, chamadas à lib, saída |
| `crud-store` | lib (feature) | persistência em arquivo ou memória |

`crud-cli` depende de `crud-core` por path. Se `crud-store` for opcional,
`crud-core` pode expor uma feature `store` que habilita o módulo. O binário
escolhe ligar ou não.

Esse desenho prepara o Módulo 09: `crud-core` é uma biblioteca com API pública
estável, ideal para testes de integração na pasta `tests/` do próprio pacote.

</div>
<div className="col col--5">

<LessonFigure
    name="cargo"
    alt="Ferris organizando várias caixas em uma prateleira única, representando um workspace com vários pacotes compartilhando build e lock."
    caption="Vários pacotes, um lock, um target."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Virtual sem resolver | aviso para declarar `resolver` | adicione `resolver = "3"` |
| Membro não encontrado | `failed to load manifest for workspace member` | confira o caminho e o `Cargo.toml` |
| Pacote não selecionado | `package ID specification ... did not match` | use o `name` exato com `-p` |
| `optional` no workspace | erro de dependência herdada | marque `optional` no membro |
| Dois locks | builds estranhos e dependências duplicadas | remova `Cargo.lock` dos membros |

## Resumo

- Workspace agrupa pacotes com um lock e um target.
- Virtual não tem `[package]` e exige `resolver` explícito.
- `resolver = "3"` é o padrão da edition 2024.
- `workspace.package` e `workspace.dependencies` centralizam configuração.
- Members herdam com `workspace = true`.
- Path dependencies ligam os membros sem publicar nada.
- `-p` seleciona um pacote; `--workspace` seleciona todos.

<LessonComplete
    moduleId="rust-basic-module-8"
    lessonId="5-workspaces"
/>

Falta preparar o pacote para o mundo:
[publicação e tooling](./6-publicacao-tooling.md).
