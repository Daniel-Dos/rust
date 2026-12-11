---
sidebar_position: 8
sidebar_label: Conclusão
---

import ModuleCertificate from '@site/src/components/ModuleCertificate';

# Conclusão do módulo 08

Você saiu de um `main.rs` único para um projeto com camadas: módulos com
visibilidade, biblioteca e binário separados, dependências declaradas,
features opcionais e um workspace. Esse é o formato de quase todo projeto Rust
que você vai encontrar.

## O que você aprendeu

- Declarar módulos inline e em arquivo.
- Usar `pub`, `pub(crate)` e `pub(super)` com critério.
- Navegar com `crate::`, `super::` e `self::`.
- Encurtar e reexportar caminhos com `use` e `pub use`.
- Separar `lib.rs` e `main.rs`, e adicionar binários em `src/bin/`.
- Ler e escrever `Cargo.toml`, com semver, path, git e dev-dependencies.
- Explicar o papel do `Cargo.lock`.
- Compilar código condicional com features e `#[cfg]`.
- Montar um workspace virtual com `resolver = "3"`.
- Compartilhar metadados e dependências no workspace.
- Documentar, empacotar e validar a publicação de um crate.
- Diferenciar publicar biblioteca de distribuir binário.

## Quiz rápido

Responda antes de abrir cada resposta.

<details>
<summary>1. Qual a diferença entre um pacote e um crate?</summary>

O pacote é o que o `Cargo.toml` descreve. Um crate é uma unidade de compilação.
Um pacote pode conter no máximo uma biblioteca e vários binários; cada um é um
crate separado.
</details>

<details>
<summary>2. Por que um item privado de um módulo não pode ser usado pelo módulo pai?</summary>

Porque a privacidade é voltada para fora: filhos podem ver os ancestrais, mas o
pai não vê os detalhes internos do filho. Para expor, use `pub`, `pub(crate)` ou
`pub(super)` no item.
</details>

<details>
<summary>3. `pub mod` já torna as funções do módulo públicas?</summary>

Não. `pub mod` torna o módulo acessível, mas o conteúdo continua privado. Cada
função, struct e campo precisa da sua própria marcação `pub`.
</details>

<details>
<summary>4. O que significa `serde = "1.2.3"` em `[dependencies]`?</summary>

É um requisito caret: aceita `>=1.2.3, <2.0.0`. O Cargo pode atualizar patches e
minors dentro de `1.x`, mas não para `2.0`.
</details>

<details>
<summary>5. Por que features devem ser aditivas?</summary>

Porque o Cargo unifica features quando o mesmo crate aparece em vários pontos
do grafo. Ligar uma feature não pode desligar funcionalidade nem quebrar quem
não a ligou; ela só pode adicionar capacidade.
</details>

<details>
<summary>6. Por que um workspace virtual precisa de `resolver = "3"` explícito?</summary>

Porque não há `edition` de pacote raiz para inferir o resolver. A edition 2024
implica resolver `"3"`, mas o virtual não tem edition; então você declara.
</details>

<details>
<summary>7. Por que o `Cargo.lock` vai para o Git em binários e não em bibliotecas?</summary>

Em aplicações, o lock garante builds reproduzíveis com versões exatas. Em
bibliotecas, quem depende do crate deve resolver as versões; um lock fixo
local não deve ditar a resolução dos consumidores.
</details>

<details>
<summary>8. Qual a diferença entre `cargo publish` e distribuir um binário?</summary>

`cargo publish` envia uma biblioteca ao crates.io para ser consumida com `use`.
Um binário é distribuído como executável em releases, containers ou
instaladores; `cargo install` é possível, mas não é o canal típico para
aplicações.
</details>

## Checklist do módulo

- [ ] li as aulas 1 a 6 e executei os exemplos;
- [ ] completei os passos e o desafio do laboratório (opcional);
- [ ] apliquei `pub`, `pub(crate)` e `pub(super)`;
- [ ] separei biblioteca e binário no CRUD;
- [ ] li um `Cargo.toml` e expliquei os requisitos de versão;
- [ ] criei uma feature aditiva e compilei com e sem ela;
- [ ] montei um workspace virtual com `resolver = "3"`;
- [ ] rodei `cargo package --list` e `cargo publish --dry-run`;
- [ ] `cargo fmt` foi executado e os avisos do `clippy` foram avaliados.

## Erros que ainda podem aparecer

| Erro | Lembrete |
| --- | --- |
| `E0603` | item privado; ajuste a visibilidade |
| `E0433` | path não resolve; confira `crate`/`super` e o `mod` |
| `E0583` | módulo sem arquivo; crie o `.rs` |
| `E0432` | nome do crate errado no `use`; use underscore |
| `failed to select a version` | conflito de versões; rode `cargo tree -d` |
| `package does not have feature` | feature não declarada no manifesto |
| `missing description` | metadado obrigatório no crates.io |

Se algum desses aparecer, volte à aula correspondente. `rustc --explain E0603`
mostra a explicação oficial.

## Certificado de conclusão

Concluiu as aulas obrigatórias? O laboratório é opcional e pode ser feito
quando quiser. Informe seu nome completo para gerar o certificado do módulo em
PDF, com a data de conclusão.

<ModuleCertificate
    moduleId="rust-basic-module-8"
    moduleName="Módulo 08: Módulos, crates e Cargo"
/>

## Próximo módulo

No [Módulo 09](../rust-module-9/index.md) o foco passa para **testes e
qualidade de código**: testes unitários, de integração, doc tests, `clippy`,
`rustfmt` e cobertura. A biblioteca `crud-core` que você separou aqui é o alvo
natural desses testes.

Até lá! 🦀
