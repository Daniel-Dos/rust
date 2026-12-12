---
sidebar_position: 5
sidebar_label: clippy e rustfmt
---

import InteractiveCodeSnippet from '@theme/InteractiveCodeSnippet';
import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# `clippy` e `rustfmt`

Um teste diz se o comportamento está certo. Ele não diz se o código é
idiomático, se há uma construção mais simples ou se a formatação é consistente
entre máquinas. Para isso existem duas ferramentas oficiais: **`rustfmt`**
formata e **`clippy`** analisa.

## Objetivo

Ao final desta aula, você será capaz de:

- rodar `cargo fmt` e `cargo fmt --check`;
- configurar o `rustfmt.toml` com poucas opções estáveis;
- rodar `cargo clippy` e `cargo clippy -- -D warnings`;
- interpretar a saída do `clippy` e corrigir um lint comum;
- escolher o nível de lint por projeto, incluindo `pedantic`;
- silenciar um lint pontual com `#[allow(...)]` e justificativa;
- configurar `clippy.toml` e a seção `[lints]` do `Cargo.toml`.

## `rustfmt`

`rustfmt` é o formatador oficial. Ele reescreve o código no estilo padrão, sem
discutir gosto pessoal:

```bash showLineNumbers
cargo fmt              # formata o projeto
cargo fmt --check      # falha se algo estiver fora do padrão
cargo fmt -- --check   # equivalente, repassa a flag ao rustfmt
```

O `--check` é o modo de CI: ele não altera arquivos, apenas retorna erro se a
formatação diverge. É o que você usa para garantir que ninguém commite código
desalinhado.

A configuração fica em `rustfmt.toml` (ou `.rustfmt.toml`) na raiz. Mantenha
poucas opções e prefira as estáveis:

```toml showLineNumbers
# rustfmt.toml
edition = "2024"
max_width = 100
use_field_init_shorthand = true
```

:::warning[Opções noturnas]
Algumas opções do `rustfmt` só funcionam em toolchain nightly. Se você usar uma
delas, o `cargo fmt --check` pode falhar em máquinas com stable. Para um curso e
para a maioria dos projetos, fique nas opções estáveis.
:::

## `clippy`

`clippy` é o linter oficial. Ele conhece centenas de padrões e aponta código
que compila mas poderia ser melhor:

```bash showLineNumbers
cargo clippy                     # avisos no terminal
cargo clippy --all-targets       # inclui testes, exemplos e benches
cargo clippy --all-features      # considera todas as features
cargo clippy -- -D warnings      # trata todo aviso como erro
```

O `-- -D warnings` é o que transforma o lint em portão de CI. Sem ele, o comando
sai com sucesso mesmo com avisos.

Cada aviso traz um identificador, como `clippy::needless_range_loop`. Você pode
consultar a explicação completa:

```bash showLineNumbers
cargo clippy --explain needless_range_loop
```

## Um exemplo de lint

<InteractiveCodeSnippet
    src="code/mod9/clippy.rs"
    allowExecute={true}
    allowEdit={true} />

`needless_range_loop` aponta que iterar por índices para só acessar cada item é
mais complicado que iterar diretamente. A versão idiomática usa
`.iter().map(...).sum()`. O exemplo roda no Playground porque não depende do
`clippy`; a comparação das duas funções deixa a diferença visível.

## Níveis de lint

O `clippy` organiza os lints em grupos:

| Grupo | Uso |
| --- | --- |
| `clippy::all` | padrões gerais, ligados por padrão |
| `clippy::pedantic` | sugestões mais rígidas e opinativas |
| `clippy::nursery` | experimentais, podem mudar |
| `clippy::restriction` | cada lint precisa ser escolhido individualmente |

Não ligue `pedantic` inteiro de uma vez em código existente: você recebe
centenas de avisos e desiste. Ative aos poucos, lint a lint, ou comece pelos
grupos padrão e evolua.

## Configurando lints no manifesto

Desde o Cargo 1.74 você configura lints no `Cargo.toml`, sem depender de flags:

```toml showLineNumbers
[lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"

[lints.clippy]
all = "warn"
pedantic = "warn"
module_name_repetitions = "allow"
```

Isso vale para todos os membros do workspace quando declarado na raiz, o que
mantém a política consistente. As flags de linha de comando ainda funcionam e
têm precedência.

`clippy.toml` (ou `.clippy.toml`) é para configuração de comportamento, não de
nível. O uso mais comum é declarar a MSRV e limites:

```toml showLineNumbers
# clippy.toml
msrv = "1.85"
too-many-arguments-threshold = 6
```

Com `msrv`, o `clippy` deixa de sugerir APIs que não existem na sua versão
mínima de Rust. O valor `1.85` é o mínimo da edition 2024 usado como exemplo; o
curso em si usa a versão estável de referência (Rust 1.100).

## Silenciando com critério

Às vezes o lint está errado para o seu caso. Silencie no ponto mais local
possível e explique:

```rust showLineNumbers
#[allow(clippy::too_many_arguments)]
// Muitos parâmetros porque a função espelha uma API externa fixa.
fn construir_endpoint(a: &str, b: &str, c: u16, d: u16, e: bool, f: bool) {
    // ...
}
```

Evite `#![allow(...)]` no topo do crate sem justificativa. Um `allow` global
esconde o problema em todo o projeto e volta a morder depois.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## Erros comuns

| Erro | Sintoma | Correção |
| --- | --- | --- |
| `cargo fmt --check` falha no CI | arquivo não formatado | rode `cargo fmt` e commite |
| Opção instável no `rustfmt.toml` | funciona local, falha no CI | use só opções estáveis |
| `clippy` sem `-D warnings` | CI verde com avisos | adicione a flag |
| `pedantic` de uma vez | avalanche de avisos | ative por lint |
| `allow` global | problema escondido | restrinja ao item |
| Lint ignora MSRV | sugere API nova | configure `msrv` no `clippy.toml` |

</div>
<div className="col col--5">

<LessonFigure
    name="lab"
    alt="Ferris revisando um quadro com anotações, representando a análise estática do clippy e a padronização do rustfmt."
    caption="Formatação consistente e lints com propósito."
    size="small"
/>

</div>
</div>

## Resumo

- `cargo fmt` formata; `cargo fmt --check` valida no CI.
- `rustfmt.toml` guarda configuração, preferencialmente estável.
- `cargo clippy` aponta padrões; `-- -D warnings` vira portão de CI.
- Grupos: `all`, `pedantic`, `nursery`, `restriction`.
- `[lints]` no `Cargo.toml` centraliza a política; `clippy.toml` configura
  comportamento e MSRV.
- `#[allow]` é local e justificado.

<LessonComplete
    moduleId="rust-basic-module-9"
    lessonId="5-clippy-rustfmt"
/>

Falta medir o que os testes cobrem e amarrar tudo no CI:
[cobertura e CI](./6-cobertura-ci.md).
