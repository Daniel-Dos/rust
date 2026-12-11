---
sidebar_position: 2
sidebar_label: Crates de biblioteca e binário
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Crates de biblioteca e binário

Um **pacote** (package) é o que o `Cargo.toml` descreve. Dentro dele podem
existir vários **crates**: no máximo um de biblioteca e qualquer número de
binários. Separar a lógica em uma biblioteca é o que torna o código testável e
reutilizável.

## Objetivo

Ao final desta aula, você será capaz de:

- diferenciar pacote, crate e target;
- criar bibliotecas com `cargo new --lib` e binários com `cargo new --bin`;
- explicar o papel de `src/lib.rs` e `src/main.rs`;
- consumir a biblioteca a partir do binário pelo nome do pacote;
- adicionar binários extras em `src/bin/`;
- reconhecer por que a lógica deve morar na biblioteca.

## Pacote, crate e target

Os termos se confundem no começo:

| Termo | O que é | Exemplo |
| --- | --- | --- |
| Pacote (package) | conjunto de crates descrito por um `Cargo.toml` | `crud` |
| Crate | unidade de compilação com árvore de módulos própria | a lib `crud` e o bin `crud` |
| Target | alvo de build declarado ou inferido | `lib`, `bin`, `test`, `example`, `bench` |

Um pacote tem **no máximo uma** biblioteca, mas pode ter vários binários,
testes, exemplos e benchmarks. Todos compartilham o mesmo `Cargo.toml`, o mesmo
`Cargo.lock` e a mesma pasta `target/`.

## `lib.rs` e `main.rs`

O Cargo infere os targets pelos arquivos:

- `src/lib.rs` vira a **biblioteca** do pacote;
- `src/main.rs` vira o **binário principal**, com o nome do pacote;
- `src/bin/*.rs` vira um binário por arquivo.

```text showLineNumbers
crud/
├── Cargo.toml
└── src/
    ├── lib.rs        // biblioteca: use crud::...
    ├── main.rs       // binário principal
    └── bin/
        └── export.rs // binário extra: cargo run --bin export
```

A biblioteca e o binário são crates separados, mesmo estando no mesmo pacote.
O binário **não** enxerga itens privados da biblioteca: ele é um cliente como
qualquer outro. Para consumir a biblioteca, importa pelo nome do pacote.

:::info[Nome do crate]
O nome do crate da biblioteca é o `name` do pacote com hífens trocados por
underscores. Um pacote `meu-crud` gera a biblioteca `meu_crud`, usada como
`use meu_crud::...`.
:::

## Criando os dois tipos

```bash showLineNumbers
cargo new crud --lib    # cria Cargo.toml + src/lib.rs
cargo new crud --bin    # cria Cargo.toml + src/main.rs
cargo new crud          # equivale a --bin
```

Para ter os dois no mesmo pacote, crie um e adicione o outro arquivo. Não é
preciso declarar nada no `Cargo.toml`: o Cargo detecta `src/lib.rs` e
`src/main.rs` automaticamente.

## Binário consumindo a biblioteca

Divida o código em duas camadas. A biblioteca contém tipos e regras; o binário
lê argumentos, chama a biblioteca e imprime o resultado.

`src/lib.rs`:

<InteractiveCodeSnippet
    src="code/mod8/lib-exemplo.rs"
    allowExecute={false}
    allowEdit={false} />

`src/main.rs`:

<InteractiveCodeSnippet
    src="code/mod8/main-exemplo.rs"
    allowExecute={false}
    allowEdit={false} />

O `use crud::{total, Produto};` funciona porque a biblioteca do pacote se
chama `crud`. Se o pacote se chamasse `crud-core`, o import seria
`use crud_core::...`.

:::info[Estes exemplos não rodam no Playground]
Um binário que importa a biblioteca do mesmo pacote depende do `Cargo.toml` e
de dois arquivos. Rode em um projeto local com `cargo run`. O editor mostra o
código apenas como referência.
:::

## Vários binários

Cada arquivo em `src/bin/` é um binário independente:

<InteractiveCodeSnippet
    src="code/mod8/bin-export-exemplo.rs"
    allowExecute={false}
    allowEdit={false} />

Rode com `cargo run --bin export`. Sem `--bin`, o Cargo executa o binário
principal (`src/main.rs`). Se houver vários binários e nenhum `main.rs`, use
`default-run` no `Cargo.toml` para escolher o padrão:

```toml showLineNumbers
[package]
name = "crud"
version = "0.1.0"
edition = "2024"
default-run = "export"
```

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## Por que separar

A biblioteca é o lugar natural para testes de integração, porque eles só
acessam a API pública. Um `main.rs` grande não pode ser testado dessa forma: o
binário não expõe funções para outros crates.

A regra prática:

- **biblioteca**: domínio, validações, repositório, casos de uso;
- **binário**: parsing de argumentos, leitura de arquivos, formatação de
  saída, tratamento de exit code.

Isso também deixa o mesmo núcleo reutilizável por uma CLI, um servidor HTTP ou
um conjunto de testes.

</div>
<div className="col col--5">

<LessonFigure
    name="cargo"
    alt="Ferris segurando uma prancheta diante de caixas etiquetadas, representando a divisão entre biblioteca e binários de um pacote Cargo."
    caption="Um pacote, vários targets: a lógica na lib, a borda no bin."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Importar crate que não existe | `E0432: unresolved import` | confira o nome do pacote e se existe `lib.rs` |
| Usar item privado da lib | `E0603: ... is private` | torne o item `pub` na biblioteca |
| Hífen no `use` | `use meu-crud::...` | use underscore: `meu_crud` |
| Dois `main` sem `--bin` | `could not determine which binary to run` | passe `--bin nome` ou defina `default-run` |
| Testar `main.rs` como lib | integração não encontra os itens | mova a lógica para `lib.rs` |

## Resumo

- Pacote é o `Cargo.toml`; crate é a unidade de compilação.
- `src/lib.rs` é a biblioteca; `src/main.rs` é o binário principal.
- `src/bin/*.rs` adiciona binários extras.
- O binário consome a biblioteca pelo nome do pacote (com `_`, não `-`).
- Lógica na biblioteca, orquestração no binário.

<LessonComplete
    moduleId="rust-basic-module-8"
    lessonId="2-crates-lib-bin"
/>

Agora que o projeto tem camadas, você aprende a declarar o que ele consome:
[`Cargo.toml` e dependências](./3-cargo-toml-dependencias.md).
