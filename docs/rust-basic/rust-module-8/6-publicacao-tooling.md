---
sidebar_position: 6
sidebar_label: Publicação e tooling
---

import LessonComplete from '@site/src/components/LessonComplete';
import LessonFigure from '@site/src/components/LessonFigure';

# Publicação e tooling

Compilar e testar é metade do caminho. Uma biblioteca pronta para outras
pessoas precisa de metadados, documentação, empacotamento e versionamento. Um
binário precisa de release, não de `cargo publish`. Esta aula separa os dois
casos e apresenta o tooling.

## Objetivo

Ao final desta aula, você será capaz de:

- preencher os metadados exigidos pelo crates.io;
- escrever documentação com `//!` e `///` e gerar HTML com `cargo doc`;
- ativar `missing_docs` e tratar documentação como contrato;
- inspecionar o pacote com `cargo package --list`;
- validar a publicação com `cargo publish --dry-run`;
- versionar com SemVer e manter um changelog;
- diagnosticar dependências com `cargo tree` e `cargo audit`;
- definir e verificar a MSRV;
- diferenciar publicar uma biblioteca de publicar um binário.

## Metadados obrigatórios

Para publicar no crates.io, o `[package]` precisa de:

```toml showLineNumbers
[package]
name = "crud-core"
version = "0.2.0"
edition = "2024"
description = "Domínio e repositório em memória para o CRUD de produtos"
license = "MIT OR Apache-2.0"
repository = "https://github.com/usuario/crud"
rust-version = "1.85"
keywords = ["crud", "produtos", "in-memory"]
categories = ["data-structures"]
```

| Campo | Regra |
| --- | --- |
| `description` | texto puro, obrigatório no crates.io |
| `license` | expressão SPDX, como `MIT OR Apache-2.0` |
| `repository` | URL do código-fonte |
| `rust-version` | MSRV, a versão mínima de Rust suportada |
| `keywords` | até 5, ASCII, até 20 caracteres |
| `categories` | até 5, slugs exatos do crates.io |
| `readme` | caminho do README, inferido se existir |
| `documentation` | URL da doc; se ausente, docs.rs assume |

Manifestos de workspace podem centralizar vários desses campos em
`[workspace.package]`, como visto na aula anterior.

## Documentação com rustdoc

Rustdoc lê comentários especiais. `//!` documenta o item que o contém (no topo
de `lib.rs`, documenta o crate); `///` documenta o item seguinte:

```rust showLineNumbers
//! Utilitários para o CRUD de produtos.
//!
//! # Exemplo
//!
//! ```
//! use crud_core::Produto;
//!
//! let p = Produto::novo(1, "Teclado", 150.0).unwrap();
//! assert_eq!(p.nome, "Teclado");
//! ```

/// Um produto do catálogo.
#[derive(Debug, Clone, PartialEq)]
pub struct Produto {
    /// Identificador único.
    pub id: u32,
    /// Nome exibido ao usuário.
    pub nome: String,
    /// Preço em reais, sempre positivo.
    pub preco: f64,
}

impl Produto {
    /// Cria um produto, validando nome e preço.
    pub fn novo(id: u32, nome: &str, preco: f64) -> Result<Self, String> {
        if nome.trim().is_empty() {
            return Err("nome vazio".to_string());
        }
        if preco <= 0.0 {
            return Err("preço deve ser positivo".to_string());
        }
        Ok(Self {
            id,
            nome: nome.trim().to_string(),
            preco,
        })
    }
}
```

Gere o HTML com:

```bash showLineNumbers
cargo doc --no-deps --open
```

`--no-deps` evita documentar as dependências. O resultado fica em
`target/doc/`. O docs.rs usa o mesmo rustdoc ao publicar.

Para não esquecer documentação pública, ative o lint no topo de `lib.rs`:

```rust showLineNumbers
#![warn(missing_docs)]
```

Ele avisa em cada item `pub` sem doc. Você pode negar no CI, mas comece com
`warn` para não travar builds existentes.

## Empacotando antes de publicar

`cargo package` monta o `.crate` que iria para o registry, sem enviar. Use
`--list` para ver exatamente quais arquivos entram:

```bash showLineNumbers
cargo package --list
```

Arquivos ignorados pelo Git, `target/` e subpacotes ficam de fora. Se faltar
algo, ajuste `include` ou `exclude` no `[package]`.

Depois, valide o pacote e o build a partir dele:

```bash showLineNumbers
cargo package
cargo publish --dry-run
```

`--dry-run` empacota e compila a partir do pacote, mas **não envia**. Ele pega
erros comuns: dependência `path` sem versão, arquivo faltando, README ausente.

## Publicando uma biblioteca

```bash showLineNumbers
cargo login
cargo publish
```

Publicar é **permanente**: a versão não pode ser reutilizada nem apagada, apenas
"yanked" (retirada de novas resoluções). Por isso, o fluxo seguro é:

1. rode `cargo test --all-features`;
2. rode `cargo package --list` e confira os arquivos;
3. rode `cargo publish --dry-run`;
4. publique uma versão `0.x` cedo, se quiser validar o processo;
5. só depois publique `1.0`.

## Versionamento e changelog

O crates.io exige que a versão siga o SemVer e não permite reutilizar uma
versão já publicada, mas ele **não** sabe se a sua mudança quebrou a API. Quem
garante a semântica é você. A convenção do Cargo:

| Mudança | Versão em `1.x` e acima | Versão em `0.x` |
| --- | --- | --- |
| correção compatível | `PATCH` (`1.2.0` → `1.2.1`) | `PATCH` (`0.2.0` → `0.2.1`) |
| funcionalidade compatível | `MINOR` (`1.2.0` → `1.3.0`) | `PATCH` (`0.2.0` → `0.2.1`) |
| quebra de compatibilidade | `MAJOR` (`1.4.0` → `2.0.0`) | `MINOR` (`0.2.0` → `0.3.0`) |

Antes de `1.0`, o componente que pode quebrar é o `MINOR`, não o `MAJOR`. Um
requisito `crud-core = "0.2"` aceita `>=0.2.0, <0.3.0`: publicar `0.3.0` é
tratado como quebra e não atualiza sozinho. Por isso, em `0.x`, adicionar
funcionalidade compatível é `PATCH`; mudar a API de forma incompatível é
`MINOR`. Ainda assim, documente. Um `CHANGELOG.md` com as seções `Adicionado`,
`Alterado`, `Corrigido` e `Removido` ajuda quem depende do crate a decidir
quando atualizar.

## Dependências: `tree`, `-d` e `audit`

```bash showLineNumbers
cargo tree                 # árvore completa
cargo tree -d              # versões duplicadas do mesmo crate
cargo tree -e features     # features resolvidas
cargo audit                # vulnerabilidades conhecidas (crate externa)
```

`cargo tree -d` mostra quando o mesmo crate aparece em versões incompatíveis.
Isso aumenta o binário e pode causar tipos diferentes para a "mesma" biblioteca.
`cargo audit` compara o `Cargo.lock` com a base do RustSec; é uma ferramenta
externa, instalada com `cargo install cargo-audit`, e deve rodar no CI.

## MSRV

MSRV (Minimum Supported Rust Version) é a versão mínima que o pacote suporta.
Declare com `rust-version`:

```toml showLineNumbers
[package]
rust-version = "1.85"
```

Ferramentas e o resolver `"3"` usam esse campo para evitar dependências que
exigem Rust mais novo. Teste a MSRV no CI com uma toolchain fixa, por exemplo
`cargo +1.85 check --all-features`.

O `1.85` acima é o mínimo exigido pela edition 2024, usado só como exemplo. O
curso acompanha a versão estável mais recente (Rust 1.100 na referência); não
confunda a MSRV do pacote com a versão usada para estudar.

## Publicar crate não é publicar binário

| Biblioteca | Binário |
| --- | --- |
| vai para o crates.io | vai para releases, instaladores ou registry de containers |
| consumida via `use` | executada pelo usuário |
| `cargo publish` | `cargo build --release`, GitHub Releases, `cargo dist` |
| versiona API pública | versiona comportamento e formato de empacotamento |

Um binário **pode** ir ao crates.io para ser instalado com `cargo install`,
mas isso exige que ele compile na máquina do usuário e não é o canal normal de
distribuição. Para aplicações, prefira releases com binários pré-compilados.

<div className="row" style={{alignItems: 'center'}}>
<div className="col col--7">

## Checklist antes de publicar

- [ ] `cargo test --all-features` passa;
- [ ] `cargo clippy -- -D warnings` passa;
- [ ] `cargo fmt --check` passa;
- [ ] `cargo doc --no-deps` sem warnings de link;
- [ ] `description`, `license` e `repository` preenchidos;
- [ ] `cargo package --list` não inclui lixo;
- [ ] `cargo publish --dry-run` passa;
- [ ] versão e changelog atualizados;
- [ ] MSRV testada.

</div>
<div className="col col--5">

<LessonFigure
    name="cargo"
    alt="Ferris segurando uma caixa lacrada ao lado de uma prancheta, representando o empacotamento e a publicação de um crate."
    caption="Empacote, valide e só então publique."
    size="medium"
/>

</div>
</div>

## Erros comuns

| Erro | Mensagem típica | Correção |
| --- | --- | --- |
| Falta `description` | `missing description` | preencha no `[package]` |
| Licença inválida | `invalid license` | use expressão SPDX |
| Path sem versão | `dependency ... does not specify a version` | adicione `version` |
| Arquivo faltando no pacote | erro no build do `.crate` | ajuste `include` |
| Versão já publicada | `crate version ... is already uploaded` | suba a versão |
| Doc quebrada | `unresolved link` | corrija o caminho no comentário |

## Resumo

- Metadados de publicação: `description` e `license` (ou `license-file`) são
  obrigatórios; `repository`, `rust-version`, `keywords` e `categories` são
  recomendados.
- `cargo doc` gera a documentação; `missing_docs` cobra itens públicos.
- `cargo package --list` mostra o conteúdo do pacote.
- `cargo publish --dry-run` valida sem enviar.
- SemVer orienta a versão: em `0.x`, `MINOR` quebra; a partir de `1.0`,
  `MAJOR` quebra.
- Changelog comunica a mudança.
- `cargo tree -d` e `cargo audit` diagnosticam dependências.
- MSRV é declarada e testada.
- Biblioteca se publica; binário se distribui.

<LessonComplete
    moduleId="rust-basic-module-8"
    lessonId="6-publicacao-tooling"
/>

Hora de aplicar tudo no [laboratório](./7-laboratorio.md).
