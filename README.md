# Let's Rust

Curso intensivo de **Rust** em português, construído com
[Docusaurus](https://docusaurus.io/) e publicado no GitHub Pages.

🔗 **Site:** <https://daniel-dos.github.io/rust/>

## Sobre

O Let's Rust nasceu para ser um material direto ao ponto: teoria curta, exemplos
comentados e prática desde a primeira aula. O objetivo é levar o desenvolvedor
dos fundamentos da linguagem até a construção de serviços reais com Rust.

O curso segue o [Rust Book](https://doc.rust-lang.org/book/) como referência e
usa **Rust 1.100** com **edition 2024**.

## Códigos das aulas

Os exemplos e laboratórios de cada módulo ficam no repositório
[`lets-rust-codigo`](https://github.com/Daniel-Dos/lets-rust-codigo),
organizado em projetos Cargo independentes: a trilha básica em `basico/mod01` a
`basico/mod10`, a intermediária em `intermediario/mod11` a
`intermediario/mod18` e a avançada em `avancado/mod19` em diante (em
publicação). Os snippets de `static/code/` continuam sendo a fonte usada pelo
site e são espelhados para lá pelo script `scripts/espelhar.py`.

As soluções dos projetos finais das duas trilhas ficam em
[`desafio-final-rust`](https://github.com/Daniel-Dos/desafio-final-rust).

## Conteúdo publicado

### Módulo 01: Introdução e fundamentos da linguagem Rust

- História e propósito do Rust
- Características da linguagem
- Instalação com `rustup`, `cargo` e o primeiro projeto
- Estrutura básica de um programa
- Variáveis, mutabilidade, shadowing e constantes
- Tipos primitivos, tuplas, arrays e operadores
- Laboratório com desafios e soluções de referência

### Módulo 02: Controle de fluxo, coleções e modelagem de dados

- `if` como expressão, `loop`, `while`, `for` e `match`
- Vetores (`Vec<T>`) e mapas (`HashMap`)
- Structs, métodos e tuple structs
- Enums, `Option<T>` e `if let`
- Laboratório: CRUD de produtos com `Vec` e com `HashMap`, mais um desafio de
  estoque e status

### Módulo 03: Funções, métodos e pattern matching

- Funções: parâmetros tipados, retorno, statements e expressões, escopo
- Métodos, funções associadas, `Self` e os receptores `self`, `&self` e
  `&mut self`
- Pattern matching com destructuring, `|`, faixas, `_`, `..`, guards e `@`
- `if let` com `else`, `while let` e `let else`
- Design idiomático com tipos: enums, newtypes e validação no construtor
- Laboratório: refatoração do CRUD em funções e métodos, com soluções
  recolhidas

### Módulo 04: Ownership, borrowing e lifetimes

- Modelo de memória: stack, heap, `len` e `capacity` de `String`
- Ownership, `move`, `Copy`, `clone` e a ordem de `drop`
- Borrowing, a regra um `&mut` ou vários `&` e as non-lexical lifetimes (NLL)
- Slices com `&str`, `&[T]` e `&mut [T]`, além de APIs que aceitam empréstimo
- Lifetimes em funções, as três regras de elision e o borrow checker
- Lifetimes em structs e métodos, `'static` e temporários na edition 2024
- Laboratório: refatoração do CRUD para uma API com empréstimos, slices e as
  structs com referência `Vitrine<'a>` e `Relatorio<'a>`

### Módulo 05: Traits e generics

- Generics em funções, structs e enums, com monomorphization
- Traits, métodos default, `Self` e a diferença para interfaces
- Trait bounds, `where` e `impl Trait` em argumentos e no retorno
- Traits da biblioteca padrão, `From`/`Into` e a orphan rule
- Trait objects, `&dyn`/`Box<dyn>`, vtables e dyn compatibility
- Associated types, supertraits, impl condicional e o guia de decisão entre
  generics, `dyn` e enum
- Laboratório: repositório genérico com traits, com dispatch estático e trait
  objects, mais um relatório heterogêneo com `Box<dyn Resumo>`

### Módulo 06: Tratamento de erros

- `panic!`, `Result` e `Option`: falha recuperável, ausência e bug
- `?`, `From` e propagação de erros, incluindo `?` em `Option` e no `main`
- Erros customizados com `Display`, `Error`, `source` e `From`
- `thiserror` em bibliotecas e `anyhow` em aplicações
- Logging estruturado com `log` e `tracing`, spans e campos
- Erros em APIs: `Box<dyn Error>`, erro opaco e fronteiras de camada
- Laboratório: CRUD falível com erros tipados, contexto e logging

### Módulo 07: Coleções e iteradores

- `Vec` e slices além do básico: capacidade, `split_at`, `chunks`, `windows`,
  ordenação e busca binária
- `HashSet`, `BTreeMap` e `BTreeSet`, com escolha de estrutura
- Closures, captura, `move` e os traits `Fn`, `FnMut` e `FnOnce`
- `Iterator`, laziness, adaptadores e `IntoIterator`
- Consumo com `collect`, `fold`, `sum`, `any`, `partition` e `Result`
- Iteradores customizados, `impl Iterator` e `IntoIterator`
- Laboratório: pipeline de pedidos com coleções, closures e iteradores

### Módulo 08: Módulos, crates e Cargo

- `mod`, `pub`, `pub(crate)` e `pub(super)`: namespaces e visibilidade
- Paths (`crate::`, `super::`, `self::`), `use` e `pub use`
- Biblioteca e binário: `lib.rs`, `main.rs` e `src/bin/`
- `Cargo.toml`, dependências semver e `Cargo.lock`
- Features, `dep:` e `#[cfg]`
- Workspaces, `resolver = "3"` e dependências compartilhadas
- Publicação: rustdoc, `cargo package`, MSRV e `cargo publish`
- Laboratório: CRUD reorganizado em workspace

### Módulo 09: Testes e qualidade de código

- Testes unitários com `#[cfg(test)]`, `assert!`, `assert_eq!` e `assert_ne!`
- Testes de integração em `tests/`, com `tests/common/mod.rs`
- Doc tests com `no_run`, `should_panic`, `compile_fail` e `text`
- Fixtures, builders, testes orientados a tabela e fakes via trait
- `clippy`, `rustfmt` e configuração de lints
- Cobertura com `cargo llvm-cov` e pipeline no GitHub Actions
- Laboratório: suíte de testes e CI no CRUD

### Módulo 10: Axum, HTTP, async e deploy

- Web framework com `axum 0.8` e `sqlx 0.9`
- Roteamento, extrators e `State`
- Manipulação de JSON e Problem Details (RFC 9457)
- Health checks (`/health/live`, `/health/ready`) e métricas (`/metrics`)
- Tracing, request ID e graceful shutdown
- Deploy com Dockerfile multi-stage e `docker compose`
- Laboratório: API completa de biblioteca (autores, livros, empréstimos)

## Recursos

- **Trilhas** básica, intermediária e avançada, mais a seção **Extras** para
  módulos opcionais fora das trilhas.
- **Editor interativo** com destaque de sintaxe, numeração de linhas e execução
  de código via [Rust Playground](https://play.rust-lang.org/).
- **Códigos das aulas** em projetos Cargo independentes no repositório
  [`lets-rust-codigo`](https://github.com/Daniel-Dos/lets-rust-codigo).
- **Laboratórios** opcionais, organizados em abas, com arquivos `.rs` carregados
  diretamente de `static/code/`, tarefas, dicas e critérios de aceite.
- **Certificado de conclusão em PDF** gerado no navegador, com nome do aluno,
  módulo e data de conclusão.
- **Progresso das aulas** salvo localmente, liberando o certificado quando todas
  as aulas obrigatórias do módulo forem concluídas. O laboratório é opcional.
- Tema claro/escuro, layout responsivo e navegação por sidebar.
- 100% estático: sem login, sem banco de dados e sem backend.

## Status do conteúdo

| Trilha | Status |
| --- | --- |
| Básico | Módulos 01 a 10 completos |
| Intermediário | Módulos 01 a 10 completos e projeto final opcional |
| Avançado | Módulos 01 a 10 completos e projeto final opcional |
| Extras | IA em Rust com Rig em construção, aulas 01 e 02 publicadas; mock de entrevista e WebAssembly planejados |

## Módulos extras

A página [Extras](src/pages/extras.tsx) reúne módulos opcionais fora das três
trilhas, com estado real de cada um. O primeiro é **IA em Rust com Rig**, em
construção, com as aulas 01 e 02 publicadas em `docs/rust-extra/ia/`. O projeto
condutor desse módulo é o `estante`, um CLI local para perguntar aos próprios
arquivos Markdown e PDF com fonte citada. Os demais extras são independentes e,
quando publicados, terão projeto próprio.

## Estrutura do projeto

```text
.
├── docs/
│   ├── rust-basic/          # trilha básica (módulos 01 a 10 publicados)
│   ├── rust-middle/         # trilha intermediária (módulos 01 a 10 e projeto final publicados)
│   ├── rust-advanced/       # trilha avançada (módulos 01 a 10 e projeto final publicados)
│   └── rust-extra/          # módulos extras (IA em Rust com Rig em construção)
├── src/
│   ├── components/
│   │   ├── CourseCertificate/    # certificado final do curso
│   │   ├── HomepageFeatures/    # seção de destaque da home
│   │   ├── LessonComplete/      # botão e barra de progresso das aulas
│   │   ├── LessonFigure/        # ilustrações do Ferris nas aulas
│   │   └── ModuleCertificate/   # formulário e geração do PDF
│   ├── lib/
│   │   ├── modules.js           # aulas exigidas por módulo
│   │   └── progress.js          # persistência do progresso no localStorage
│   ├── theme/
│   │   └── InteractiveCodeSnippet/  # editor de código com Prism
│   ├── css/custom.css           # identidade visual (paleta Rust)
│   └── pages/                   # homepage, Extras, Sobre, certificados e transparência
├── static/
│   ├── code/                # exemplos .rs das aulas e dos laboratórios
│   └── img/                 # Ferris, arte do certificado e imagens do site
├── docusaurus.config.ts
├── sidebars.ts
└── package.json
```

## Requisitos

- [Node.js](https://nodejs.org/) 20 ou superior
- npm

## Desenvolvimento local

```bash
git clone https://github.com/Daniel-Dos/rust.git
cd rust
npm ci
npm start
```

O site fica disponível em <http://localhost:3000/rust/>.

Se o Docusaurus reclamar de cache ou de módulos que acabaram de ser criados:

```bash
npm run clear
npm start
```

## Scripts

| Comando | Descrição |
| --- | --- |
| `npm ci` | Instala as dependências de forma reproduzível |
| `npm start` | Inicia o servidor de desenvolvimento |
| `npm run build` | Gera o site estático em `build/` |
| `npm run serve` | Serve localmente o conteúdo de `build/` |
| `npm run clear` | Limpa caches e artefatos gerados |
| `npm run typecheck` | Verifica os tipos TypeScript |
| `npm run deploy` | Faz o deploy via script do Docusaurus |

## Qualidade e validação

Antes de publicar qualquer alteração, rode:

```bash
npm run typecheck
npm run build
```

O `docusaurus.config.ts` usa `onBrokenLinks: 'throw'`, então um link quebrado
derruba o build. Os exemplos em `static/code/` devem compilar com edition 2024 e
sem warnings:

```bash
rustc --edition 2024 -o /tmp/exemplo static/code/mod2/vec.rs
```

## Certificado de conclusão

O certificado é gerado inteiramente no navegador, sem enviar dados para
servidores:

1. Em cada aula, o aluno usa o botão **"Marcar aula como concluída"**.
2. O progresso é salvo em `localStorage` na chave
   `lets-rust:progress:v1`.
3. Na página de conclusão, o componente `ModuleCertificate` verifica se todas
   as aulas obrigatórias do módulo foram marcadas. O laboratório é opcional.
4. Se estiver tudo concluído, o aluno informa o nome e baixa um **PDF A4
   paisagem** gerado com [jsPDF](https://github.com/parallax/jsPDF).
5. O certificado emitido fica salvo em `lets-rust:certificates:v1`, permitindo
   baixar novamente com a data original preservada.

O nome do aluno é guardado em `lets-rust:student-name`.

> Como não há backend, o progresso e o certificado ficam restritos àquele
> navegador. O certificado é uma declaração de conclusão do próprio aluno, sem
> validação externa.

###### Desafio final opcional

Além dos 10 módulos básicos, existe o
[desafio final](./docs/rust-basic/objetivo.md), que é opcional e não bloqueia a
emissão do certificado. Ele propõe uma API de
biblioteca com autores, livros e empréstimos, dividido em marcos e com rubrica
de autoavaliação. Pode ser feito a qualquer momento, mas costuma ser feito ao
final da trilha básica.

A trilha intermediária tem o
[projeto final opcional](./docs/rust-middle/projeto-final.md), com o mesmo
domínio de biblioteca em Postgres, autenticação, auditoria, mensageria, cache
Redis opcional com resiliência, testes avançados e entrega contínua com
rollback. Também não bloqueia o certificado.

A trilha avançada termina o Módulo 10 com o `armazem` integrado e tem o
[projeto final opcional](./docs/rust-advanced/projeto-final.md), que consolida
o serviço em um entregável de portfólio com camada de aplicação
compartilhada, WAL e perfil rápido, protocolo binário v2 com administração,
runtime próprio, `unsafe`/FFI/`mmap`, cluster TCP com consenso, sharding e
observabilidade no caminho real. A solução de referência fica em
[`desafio-final-rust/avancado`](https://github.com/Daniel-Dos/desafio-final-rust/tree/main/avancado).


### Adicionar o certificado a um novo módulo

1. Cadastre as aulas do módulo em `src/lib/modules.js`. Liste somente as aulas
   de conteúdo e o laboratório (com `optional: true`); a página de conclusão não
   entra em `lessons`:

   ```js
   'rust-basic-module-4': {
     name: 'Módulo 04: Ownership, borrowing e lifetimes',
     path: 'rust-basic/rust-module-4',
     lessons: [
       {id: '1-modelo-memoria', slug: 'modelo-memoria', title: 'Modelo de memória'},
       // ...
       {id: '7-laboratorio', slug: 'laboratorio', title: 'Laboratório', optional: true},
     ],
   },
   ```

2. Em cada aula, importe e renderize o `LessonComplete`:

   ```mdx
   import LessonComplete from '@site/src/components/LessonComplete';

   <LessonComplete
       moduleId="rust-basic-module-4"
       lessonId="1-modelo-memoria"
   />
   ```

3. Na página de conclusão, renderize o `ModuleCertificate`:

   ```mdx
   import ModuleCertificate from '@site/src/components/ModuleCertificate';

   <ModuleCertificate
       moduleId="rust-basic-module-4"
       moduleName="Módulo 04: Ownership, borrowing e lifetimes"
   />
   ```

## Deploy

O deploy no GitHub Pages é automático via GitHub Actions a cada push na branch
`main` (veja `.github/workflows/deploy.yml`).

Para validar o build localmente antes:

```bash
npm run build
npm run serve
```

## Licença

O repositório usa licença dupla:

- **Código-fonte** (exemplos em Rust, laboratórios, scripts, componentes do site
  e arquivos de configuração): [MIT](./LICENSE).
- **Conteúdo didático** (textos das aulas, exercícios, ementas e imagens
  didáticas): [CC BY-SA 4.0](./LICENSE-CONTENT.md), com links para o resumo e
  para o texto legal oficial em
  <https://creativecommons.org/licenses/by-sa/4.0/legalcode>.

## Créditos

- Mascote [Ferris](https://rustacean.net/), criado por Karen Rustad Tölva e
  disponibilizado sob CC0.
- Estrutura inspirada no curso [Let's Go](https://github.com/raywall/go).
- Execução de código nos exemplos via
  [Rust Playground](https://play.rust-lang.org/).
