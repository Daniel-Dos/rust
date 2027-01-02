// Configuração dos módulos e trilhas do curso.
//
// `lessons` são as aulas exibidas no progresso e no checklist do certificado.
// Liste apenas as aulas de conteúdo e o laboratório: a página de conclusão não
// entra na lista. `optional: true` marca uma aula que não bloqueia o
// certificado, como o laboratório. O `slug` é usado para montar o link da aula
// na lista de progresso do certificado.
//
// `syllabus` e `lab` alimentam a página e o PDF do certificado do curso.
// `published` indica se o módulo já tem aulas disponíveis.
export const MODULES = {
  'rust-basic-module-1': {
    name: 'Módulo 01: Introdução e fundamentos da linguagem Rust',
    path: 'rust-basic/rust-module-1',
    published: true,
    workloadHours: 4,
    syllabus: [
      'História e propósito do Rust',
      'Características da linguagem',
      'Instalação com rustup, cargo e o primeiro projeto',
      'Estrutura básica de um programa',
      'Variáveis, mutabilidade, shadowing e constantes',
      'Tipos primitivos, tuplas e arrays',
      'Operadores',
    ],
    lab: 'Hello world, manipulação de variáveis, tipos, tuplas e arrays com `cargo run`.',
    lessons: [
      {
        id: '1-historia-proposito',
        slug: 'historia-proposito',
        title: 'História e propósito',
      },
      {
        id: '2-caracteristicas',
        slug: 'caracteristicas',
        title: 'Características da linguagem',
      },
      {
        id: '3-instalacao',
        slug: 'instalacao',
        title: 'Instalação e primeiro projeto',
      },
      {
        id: '4-estrutura-basica',
        slug: 'estrutura-basica',
        title: 'Estrutura básica de um programa',
      },
      {
        id: '5-variaveis-tipos',
        slug: 'variaveis-tipos',
        title: 'Variáveis, constantes e tipos',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-basic-module-2': {
    name: 'Módulo 02: Controle de fluxo, coleções e modelagem de dados',
    path: 'rust-basic/rust-module-2',
    published: true,
    workloadHours: 4,
    syllabus: [
      '`if` como expressão, `loop`, `while` e `for`',
      'Vetores (`Vec<T>`)',
      'Mapas (`HashMap`)',
      'Structs, métodos e organização de dados',
      'Enums, `Option<T>`, `match` e `if let`',
    ],
    lab: 'CRUD de produtos em memória com `Vec` e `HashMap`, incluindo estoque e `enum Status`.',
    lessons: [
      {
        id: '1-controle-fluxo',
        slug: 'controle-fluxo',
        title: 'Controle de fluxo',
      },
      {
        id: '2-vetores',
        slug: 'vetores',
        title: 'Vetores (`Vec<T>`)',
      },
      {
        id: '3-mapas',
        slug: 'mapas',
        title: 'Mapas (`HashMap`)',
      },
      {
        id: '4-structs',
        slug: 'structs',
        title: 'Structs',
      },
      {
        id: '5-enums-option',
        slug: 'enums-option',
        title: 'Enums e `Option`',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório: CRUD',
        optional: true,
      },
    ],
  },
  'rust-basic-module-3': {
    name: 'Módulo 03: Funções, métodos e pattern matching',
    path: 'rust-basic/rust-module-3',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Funções com parâmetros, retorno e escopo',
      'Métodos, funções associadas e os três receptores: `self`, `&self` e `&mut self`',
      'Pattern matching com destructuring, guards, `|`, faixas e `@`',
      '`if let`, `while let` e `let else`',
      'Design idiomático com tipos: enums, newtypes e validação no construtor',
    ],
    lab: 'Refatorar o CRUD em funções e métodos, validando entradas com `match` e `let else`.',
    lessons: [
      {
        id: '1-funcoes',
        slug: 'funcoes',
        title: 'Funções',
      },
      {
        id: '2-metodos',
        slug: 'metodos',
        title: 'Métodos e funções associadas',
      },
      {
        id: '3-pattern-matching',
        slug: 'pattern-matching',
        title: 'Pattern matching',
      },
      {
        id: '4-if-let-while-let',
        slug: 'if-let-while-let',
        title: '`if let`, `while let` e `let else`',
      },
      {
        id: '5-design-tipos',
        slug: 'design-tipos',
        title: 'Design idiomático com tipos',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-basic-module-4': {
    name: 'Módulo 04: Ownership, borrowing e lifetimes',
    path: 'rust-basic/rust-module-4',
    published: true,
    workloadHours: 4,
    syllabus: [
      'O modelo de memória: stack, heap e a representação de `String`',
      'Ownership, `move`, `Copy`, `clone` e `drop`',
      'Borrowing, NLL e as regras que o borrow checker aplica',
      'Slices: `&str`, `&[T]` e APIs que aceitam empréstimo',
      'Lifetimes: anotação, elision e o borrow checker na prática',
      "Lifetimes em structs e métodos, `'static` e pegadinhas da edition 2024",
    ],
    lab: 'Exercícios de empréstimo, referências e slices sobre o CRUD, com um struct que guarda referência.',
    lessons: [
      {
        id: '1-modelo-memoria',
        slug: 'modelo-memoria',
        title: 'Modelo de memória',
      },
      {
        id: '2-ownership-move',
        slug: 'ownership-move',
        title: 'Ownership e move',
      },
      {
        id: '3-borrowing',
        slug: 'borrowing',
        title: 'Borrowing e referências',
      },
      {
        id: '4-slices',
        slug: 'slices',
        title: 'Slices',
      },
      {
        id: '5-lifetimes-funcoes',
        slug: 'lifetimes-funcoes',
        title: 'Lifetimes e o borrow checker',
      },
      {
        id: '6-lifetimes-structs',
        slug: 'lifetimes-structs',
        title: 'Lifetimes em structs e métodos',
      },
      {
        id: '7-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-basic-module-5': {
    name: 'Módulo 05: Traits e generics',
    path: 'rust-basic/rust-module-5',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Generics em funções, structs e enums, com monomorphization',
      'Traits: contratos, métodos default e implementação',
      'Trait bounds, `where` e `impl Trait`',
      'Traits da biblioteca padrão e a orphan rule',
      'Trait objects, dispatch dinâmico e dyn compatibility',
      'Associated types, supertraits e quando escolher generics ou `dyn`',
    ],
    lab: 'Repositório genérico com traits, dispatch estático e trait objects, mais um relatório heterogêneo.',
    lessons: [
      {
        id: '1-generics',
        slug: 'generics',
        title: 'Generics',
      },
      {
        id: '2-traits',
        slug: 'traits',
        title: 'Traits',
      },
      {
        id: '3-trait-bounds',
        slug: 'trait-bounds',
        title: 'Trait bounds e impl Trait',
      },
      {
        id: '4-traits-std',
        slug: 'traits-std',
        title: 'Traits da biblioteca padrão',
      },
      {
        id: '5-trait-objects',
        slug: 'trait-objects',
        title: 'Trait objects',
      },
      {
        id: '6-arquitetura-traits',
        slug: 'arquitetura-traits',
        title: 'Arquitetura: generics, dyn e associated types',
      },
      {
        id: '7-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-basic-module-6': {
    name: 'Módulo 06: Tratamento de erros',
    path: 'rust-basic/rust-module-6',
    published: true,
    workloadHours: 4,
    syllabus: [
      '`panic!`, `Result` e `Option`: quando abortar e quando retornar',
      'O operador `?`, `From` e propagação de erros',
      'Erros customizados com `Display`, `Error` e `source`',
      '`thiserror` em bibliotecas e `anyhow` em aplicações',
      'Logging estruturado com `log` e `tracing`',
      'Erros em APIs: `Box<dyn Error>`, erro opaco e fronteiras de camada',
    ],
    lab: 'CRUD falível com erros tipados, contexto e logging estruturado.',
    lessons: [
      {
        id: '1-panic-result-option',
        slug: 'panic-result-option',
        title: 'panic!, Result e Option',
      },
      {
        id: '2-operador-interrogacao',
        slug: 'operador-interrogacao',
        title: 'O operador ?',
      },
      {
        id: '3-erros-customizados',
        slug: 'erros-customizados',
        title: 'Erros customizados',
      },
      {
        id: '4-thiserror-anyhow',
        slug: 'thiserror-anyhow',
        title: 'thiserror e anyhow',
      },
      {
        id: '5-logging',
        slug: 'logging',
        title: 'Logging com log e tracing',
      },
      {
        id: '6-erros-api',
        slug: 'erros-api',
        title: 'Erros em APIs e arquitetura',
      },
      {
        id: '7-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-basic-module-7': {
    name: 'Módulo 07: Coleções e iteradores',
    path: 'rust-basic/rust-module-7',
    published: true,
    workloadHours: 4,
    syllabus: [
      '`Vec` e slices: operações avançadas',
      '`HashMap`, `HashSet`, `BTreeMap` e `BTreeSet`: escolha e operações',
      'Closures, captura e `move`',
      '`Iterator`, adaptadores e laziness',
      'Consumo com `collect`, `fold`, `sum` e `partition`',
      'Iteradores customizados, `impl Iterator` e `IntoIterator`',
    ],
    lab: 'Pipeline de pedidos com coleções, closures e iteradores.',
    lessons: [
      {
        id: '1-vec-avancado',
        slug: 'vec-avancado',
        title: 'Vec e slices além do básico',
      },
      {
        id: '2-mapas-conjuntos',
        slug: 'mapas-conjuntos',
        title: 'Mapas e conjuntos além do HashMap',
      },
      {
        id: '3-closures',
        slug: 'closures',
        title: 'Closures',
      },
      {
        id: '4-iterator',
        slug: 'iterator',
        title: 'O trait Iterator',
      },
      {
        id: '5-consumo-coleta',
        slug: 'consumo-coleta',
        title: 'Consumo e coleta',
      },
      {
        id: '6-iteradores-customizados',
        slug: 'iteradores-customizados',
        title: 'Iteradores customizados',
      },
      {
        id: '7-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-basic-module-8': {
    name: 'Módulo 08: Módulos, crates e Cargo',
    path: 'rust-basic/rust-module-8',
    published: true,
    workloadHours: 4,
    syllabus: [
      '`mod` e visibilidade com `pub`, `pub(crate)` e `pub(super)`',
      'Organização de projetos (`bin` e `lib`)',
      '`Cargo.toml`, dependências e `Cargo.lock`',
      'Features e `#[cfg]`',
      'Workspaces e `resolver = "3"`',
      'Publicação, rustdoc e MSRV',
    ],
    lab: 'Organizar o projeto CRUD em múltiplos módulos e um workspace.',
    lessons: [
      {
        id: '1-modulos-visibilidade',
        slug: 'modulos-visibilidade',
        title: 'Módulos e visibilidade',
      },
      {
        id: '2-crates-lib-bin',
        slug: 'crates-lib-bin',
        title: 'Crates de biblioteca e binário',
      },
      {
        id: '3-cargo-toml-dependencias',
        slug: 'cargo-toml-dependencias',
        title: 'Cargo.toml e dependências',
      },
      {
        id: '4-features-cfg',
        slug: 'features-cfg',
        title: 'Features e cfg',
      },
      {
        id: '5-workspaces',
        slug: 'workspaces',
        title: 'Workspaces',
      },
      {
        id: '6-publicacao-tooling',
        slug: 'publicacao-tooling',
        title: 'Publicação e tooling',
      },
      {
        id: '7-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-basic-module-9': {
    name: 'Módulo 09: Testes e qualidade de código',
    path: 'rust-basic/rust-module-9',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Testes unitários',
      'Testes de integração',
      'Doc tests',
      'Fixtures, builders e testes orientados a tabela',
      '`clippy` e `rustfmt`',
      'Cobertura de código e CI',
    ],
    lab: 'Criar testes unitários e de integração para o CRUD.',
    lessons: [
      {
        id: '1-testes-unitarios',
        slug: 'testes-unitarios',
        title: 'Testes unitários',
      },
      {
        id: '2-testes-integracao',
        slug: 'testes-integracao',
        title: 'Testes de integração',
      },
      {
        id: '3-doc-tests',
        slug: 'doc-tests',
        title: 'Doc tests',
      },
      {
        id: '4-fixtures-e-padroes',
        slug: 'fixtures-e-padroes',
        title: 'Fixtures e padrões',
      },
      {
        id: '5-clippy-rustfmt',
        slug: 'clippy-rustfmt',
        title: 'clippy e rustfmt',
      },
      {
        id: '6-cobertura-ci',
        slug: 'cobertura-ci',
        title: 'Cobertura e CI',
      },
      {
        id: '7-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-basic-module-10': {
    name: 'Módulo 10: Web, async e deploy',
    path: 'rust-basic/rust-module-10',
    published: true,
    workloadHours: 4,
    syllabus: [
      '`async`/`await` e Tokio: Future lazy, runtime, tasks, `join!`, `select!`, timeout e `Send`',
      'HTTP com `axum`: Router, handlers, `State`, extractors, fallback e middleware',
      'JSON, validação e erros HTTP: `serde`, status codes e Problem Details (RFC 9457)',
      'Banco de dados com `sqlx`: pool, migrations com `sqlx-cli`, `FromRow`, transações e `RETURNING`',
      'Observabilidade: `tracing`, request id, métricas Prometheus, health checks e graceful shutdown',
      'Docker e deploy: multi-stage, imagem non-root, compose com Postgres e CI para GHCR',
    ],
    lab: 'Construir a API `catalogo-api` com axum, SQLite, observabilidade e imagem Docker.',
    lessons: [
      {
        id: '1-async-tokio',
        slug: 'async-tokio',
        title: 'Async/await e Tokio',
      },
      {
        id: '2-axum-http',
        slug: 'axum-http',
        title: 'HTTP com axum',
      },
      {
        id: '3-json-validacao',
        slug: 'json-validacao',
        title: 'JSON, validação e erros HTTP',
      },
      {
        id: '4-sqlx-banco',
        slug: 'sqlx-banco',
        title: 'Banco com sqlx',
      },
      {
        id: '5-observabilidade',
        slug: 'observabilidade',
        title: 'Observabilidade',
      },
      {
        id: '6-docker-deploy',
        slug: 'docker-deploy',
        title: 'Docker e deploy',
      },
      {
        id: '7-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-middle-module-1': {
    name: 'Módulo 01: Threads e sincronização',
    path: 'rust-middle/rust-module-1',
    published: true,
    workloadHours: 4,
    syllabus: [
      '`thread::spawn`, `JoinHandle` e propagação de panic',
      '`thread::scope`: emprestar dados locais com segurança',
      '`mpsc` e `sync_channel`: fila limitada, backpressure e desconexão',
      '`Arc<Mutex<T>>` e `Arc<RwLock<T>>`: guard, poisoning e lock ordering',
      'Atomics (`AtomicUsize`, `AtomicBool`) e `Ordering` na prática',
      '`Send`/`Sync`, erro E0277 e uma amostra de `rayon`',
    ],
    lab: 'Worker pool `importador-produtos`: fila limitada, N workers, contagens exatas via atomics e resultado ordenado.',
    lessons: [
      {
        id: '1-threads-escopo',
        slug: 'threads-escopo',
        title: 'Threads, JoinHandle e escopo',
      },
      {
        id: '2-canais-backpressure',
        slug: 'canais-backpressure',
        title: 'Canais e backpressure',
      },
      {
        id: '3-estado-compartilhado',
        slug: 'estado-compartilhado',
        title: 'Estado compartilhado',
      },
      {
        id: '4-atomics-coordenacao',
        slug: 'atomics-coordenacao',
        title: 'Atomics e coordenação',
      },
      {
        id: '5-send-sync-paralelismo',
        slug: 'send-sync-paralelismo',
        title: 'Send, Sync e paralelismo',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-middle-module-2': {
    name: 'Módulo 02: Async e Tokio avançados',
    path: 'rust-middle/rust-module-2',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Runtime `multi_thread` vs `current_thread`, tasks, `JoinSet` e `spawn_blocking`',
      'Cancelamento com `abort` e `select!`, cancel-safety e parada cooperativa',
      'Timeouts por tentativa, retries com limite, backoff exponencial e jitter',
      'Canais e sincronização do Tokio: `mpsc`, `watch`, `Notify` e `Semaphore`',
      '`Send` entre `await`s, futures `!Send`, `LocalSet` e runtime manual',
    ],
    lab: 'Importador assíncrono com fila limitada, consumidores concorrentes, timeout/retry, semáforo e parada coordenada.',
    lessons: [
      {
        id: '1-runtime-tasks',
        slug: 'runtime-tasks',
        title: 'Runtime e tasks',
      },
      {
        id: '2-cancelamento',
        slug: 'cancelamento',
        title: 'Cancelamento',
      },
      {
        id: '3-timeouts-retries-backoff',
        slug: 'timeouts-retries-backoff',
        title: 'Timeouts, retries e backoff',
      },
      {
        id: '4-canais-tokio',
        slug: 'canais-tokio',
        title: 'Canais e sincronização do Tokio',
      },
      {
        id: '5-send-local-runtime',
        slug: 'send-local-runtime',
        title: 'Send, futures locais e runtime manual',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-middle-module-3': {
    name: 'Módulo 03: Macros',
    path: 'rust-middle/rust-module-3',
    published: true,
    workloadHours: 4,
    syllabus: [
      '`macro_rules!`: braços, fragmentos e expansão em compilação',
      'Repetição `$( ... ),*`, separadores e higiene com `$crate`',
      '`#[macro_export]`, `cargo expand` e limites da macro declarativa',
      'Proc-macros: derive, attribute e function-like com `syn` e `quote`',
      'Macros do ecossistema e o critério para não criar uma',
    ],
    lab: 'Macros de validação `validar_campos!` e `validar_ou_erro!` no `catalogo-core`, acumulando erros e mapeando para a borda HTTP.',
    lessons: [
      {
        id: '1-macro-rules',
        slug: 'macro-rules',
        title: 'Fundamentos de macro_rules!',
      },
      {
        id: '2-repeticao-higiene',
        slug: 'repeticao-higiene',
        title: 'Repetição e higiene',
      },
      {
        id: '3-exportacao-manutencao',
        slug: 'exportacao-manutencao',
        title: 'Exportação e manutenção',
      },
      {
        id: '4-proc-macros',
        slug: 'proc-macros',
        title: 'Proc-macros',
      },
      {
        id: '5-ecossistema-quando-nao-usar',
        slug: 'ecossistema-quando-nao-usar',
        title: 'Ecossistema e quando não usar',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-middle-module-4': {
    name: 'Módulo 04: Persistência avançada com Postgres e sqlx',
    path: 'rust-middle/rust-module-4',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Do SQLite ao Postgres: dialeto, tipos, `PgPool` e compose',
      'Pool, conexões, `PgPoolOptions` e migrations de Postgres aplicadas pelo código com `sqlx::migrate!`',
      'Queries compile-time com `query!`/`query_as!`, cache `.sqlx` e `QueryBuilder`',
      'Transações, isolamento, `RETURNING` e retry em conflito de serialização',
      'Upserts, constraints, SQLSTATE e mapeamento de erros',
    ],
    lab: 'Migrar o `catalogo-api` para Postgres com pool, migrations próprias de Postgres aplicadas pelo código, queries verificadas em compilação, transação no pedido e erros mapeados.',
    lessons: [
      {
        id: '1-sqlite-para-postgres',
        slug: 'sqlite-para-postgres',
        title: 'Do SQLite ao Postgres',
      },
      {
        id: '2-pool-migrations',
        slug: 'pool-migrations',
        title: 'Pool e migrations no código',
      },
      {
        id: '3-queries-compile-time',
        slug: 'queries-compile-time',
        title: 'Queries verificadas em compilação',
      },
      {
        id: '4-transacoes-isolamento',
        slug: 'transacoes-isolamento',
        title: 'Transações, isolamento e RETURNING',
      },
      {
        id: '5-upserts-erros',
        slug: 'upserts-erros',
        title: 'Upserts, constraints e erros',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-middle-module-5': {
    name: 'Módulo 05: Arquitetura e serde avançado',
    path: 'rust-middle/rust-module-5',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Camadas e domínio puro no `catalogo-core` e no `catalogo-api`',
      'Composition root, portas, adaptadores e injeção de dependência',
      '`serde` avançado: `flatten`, renomes, aliases, `try_from` e formatos',
      'Configuração tipada por arquivo e ambiente, com segredos fora do código',
      'Erros por camada e Problem Details (RFC 9457) sem vazar detalhes internos',
    ],
    lab: 'Reorganizar o `catalogo-api` com domínio puro, DTOs em `serde`, configuração tipada, composição explícita e erros por camada.',
    lessons: [
      {
        id: '1-camadas-dominio',
        slug: 'camadas-dominio',
        title: 'Camadas e domínio',
      },
      {
        id: '2-composition-root',
        slug: 'composition-root',
        title: 'Composition root',
      },
      {
        id: '3-serde-avancado',
        slug: 'serde-avancado',
        title: 'serde avançado',
      },
      {
        id: '4-configuracao-tipada',
        slug: 'configuracao-tipada',
        title: 'Configuração tipada',
      },
      {
        id: '5-erros-por-camada',
        slug: 'erros-por-camada',
        title: 'Erros por camada',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-middle-module-6': {
    name: 'Módulo 06: Mensageria com RabbitMQ e SQS',
    path: 'rust-middle/rust-module-6',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Fundamentos de mensageria: fila, ack/nack, redelivery, DLQ e at-least-once',
      'RabbitMQ com `lapin`: topologia durável, publisher confirm, prefetch e DLX',
      'SQS com Floci: fila e DLQ, long polling, visibilidade, FIFO e batching',
      'Idempotência no Postgres, `correlation_id`, poison message e ordem',
      'Shutdown gracioso com `CancellationToken`, testes com fila real e operação',
    ],
    lab: 'Publicar e consumir a importação do catálogo em SQS via Floci, com ack/nack, DLQ, inbox idempotente no Postgres e shutdown gracioso.',
    lessons: [
      {
        id: '1-fundamentos-brokers',
        slug: 'fundamentos-brokers',
        title: 'Fundamentos e brokers',
      },
      {
        id: '2-rabbitmq-lapin',
        slug: 'rabbitmq-lapin',
        title: 'RabbitMQ com lapin',
      },
      {
        id: '3-sqs-floci',
        slug: 'sqs-floci',
        title: 'SQS com Floci',
      },
      {
        id: '4-idempotencia-correlacao-ordem',
        slug: 'idempotencia-correlacao-ordem',
        title: 'Idempotência e ordem',
      },
      {
        id: '5-shutdown-testes-operacao',
        slug: 'shutdown-testes-operacao',
        title: 'Shutdown e operação',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-middle-module-7': {
    name: 'Módulo 07: Segurança',
    path: 'rust-middle/rust-module-7',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Validação na fronteira, binds parametrizados, allowlist de ordenação e menor privilégio',
      'Segredos com `secrecy`, headers de segurança, CORS por allowlist e headers sensíveis',
      'Autenticação com Argon2id e JWT bearer, autorização por papel e `401`/`403`',
      'Auditoria de dependências com `cargo audit`/`cargo deny`, `deny.toml`, CI e checklist de hardening',
      'Logs sem segredos nem PII, auditoria separada e teste de redação',
    ],
    lab: 'Endurecer o `catalogo-api` contra Postgres real em quatro etapas (fronteira e role mínima, segredos/CORS/headers, login JWT com papéis, logs redigidos e auditoria) e fechar com `cargo deny check`.',
    lessons: [
      {
        id: '1-fronteira-entrada',
        slug: 'fronteira-entrada',
        title: 'Validação e menor privilégio',
      },
      {
        id: '2-segredos-headers-cors',
        slug: 'segredos-headers-cors',
        title: 'Segredos, headers e CORS',
      },
      {
        id: '3-autenticacao-autorizacao',
        slug: 'autenticacao-autorizacao',
        title: 'Autenticação e autorização',
      },
      {
        id: '4-auditoria-hardening',
        slug: 'auditoria-hardening',
        title: 'Auditoria e hardening',
      },
      {
        id: '5-logs-sem-segredos',
        slug: 'logs-sem-segredos',
        title: 'Logs sem segredos nem PII',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-middle-module-8': {
    name: 'Módulo 08: Performance e profiling',
    path: 'rust-middle/rust-module-8',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Medir antes de otimizar: benches com `criterion`, warm-up, amostras e `black_box`',
      'Profiling: flame graphs, `perf`/`cargo flamegraph`/`samply`/`pprof`, `dhat` e counters do runtime',
      'Alocações, clones e bloqueios escondidos em async',
      'Paralelismo com `rayon` quando compensa, e quando não compensa',
      'Profile de release: LTO, `codegen-units`, `strip` e medição pós-otimização',
    ],
    lab: 'Benchmarkar o pipeline de importação do catálogo em quatro etapas cumulativas (baseline com criterion, diagnóstico de alocações e fases, otimização com empréstimos e rayon, release com LTO e validação), mantendo checksum e contagem iguais.',
    lessons: [
      {
        id: '1-medir-antes-criterion',
        slug: 'medir-antes-criterion',
        title: 'Medir antes de otimizar',
      },
      {
        id: '2-profiling-flamegraph-counters',
        slug: 'profiling-flamegraph-counters',
        title: 'Profiling, flame graphs e counters',
      },
      {
        id: '3-alocacoes-clones-async',
        slug: 'alocacoes-clones-async',
        title: 'Alocações, clones e bloqueios em async',
      },
      {
        id: '4-paralelismo-rayon',
        slug: 'paralelismo-rayon',
        title: 'Paralelismo com rayon',
      },
      {
        id: '5-release-lto-medicao',
        slug: 'release-lto-medicao',
        title: 'Release, LTO e pós-otimização',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-middle-module-9': {
    name: 'Módulo 09: Cache, Redis e resiliência',
    path: 'rust-middle/rust-module-9',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Fundamentos de cache: cache-aside, TTL, invalidação, cache negativo e stampede',
      'Redis com `redis`: conexão, comandos, `SET NX PX`, pipeline e scripts Lua',
      'Cache distribuído no catálogo: chaves versionadas, JSON, jitter e invalidação na escrita',
      'Resiliência: timeout, circuit breaker, bulkhead, fallback e health checks',
      'Observabilidade e testes com Redis real, isolamento de chaves e operação de memória',
    ],
    lab: 'Cache do catálogo em quatro etapas: memória com TTL, Redis com invalidação, circuit breaker com fallback e métricas com testes isolados.',
    lessons: [
      {
        id: '1-cache-fundamentos',
        slug: 'cache-fundamentos',
        title: 'Fundamentos de cache',
      },
      {
        id: '2-redis-comandos',
        slug: 'redis-comandos',
        title: 'Redis na prática',
      },
      {
        id: '3-cache-distribuido',
        slug: 'cache-distribuido',
        title: 'Cache distribuído no catálogo',
      },
      {
        id: '4-resiliencia-falhas',
        slug: 'resiliencia-falhas',
        title: 'Resiliência e degradação',
      },
      {
        id: '5-observabilidade-testes',
        slug: 'observabilidade-testes',
        title: 'Observabilidade e testes',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-middle-module-10': {
    name: 'Módulo 10: Testes avançados e entrega contínua',
    path: 'rust-middle/rust-module-10',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Estratégia de testes, isolamento, determinismo, relógio injetado e fakes',
      'Integração com Postgres e Redis reais, feature gate, schema e prefixo isolados e limpeza',
      'Property-based tests com `proptest`, contrato de `serde` e tempo pausado no Tokio',
      'Qualidade em CI: `fmt`, `clippy`, matriz, cache, `cargo llvm-cov` e `cargo deny`',
      'Entrega contínua: imagem por digest, environments e OIDC, smoke test, rollback e `sqlx migrate` operacional',
    ],
    lab: 'Testes confiáveis em quatro etapas: determinismo com relógio injetado, propriedades e contrato, tempo pausado com retry e integração isolada em Postgres e Redis.',
    lessons: [
      {
        id: '1-estrategia-testes',
        slug: 'estrategia-testes',
        title: 'Estratégia, isolamento e determinismo',
      },
      {
        id: '2-integracao-infra',
        slug: 'integracao-infra',
        title: 'Testes de integração com infraestrutura real',
      },
      {
        id: '3-propriedades-tempo',
        slug: 'propriedades-tempo',
        title: 'Propriedades, contratos e tempo pausado',
      },
      {
        id: '4-qualidade-ci',
        slug: 'qualidade-ci',
        title: 'Qualidade e cobertura em CI',
      },
      {
        id: '5-entrega-operacao',
        slug: 'entrega-operacao',
        title: 'Entrega contínua e operação',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-advanced-module-1': {
    name: 'Módulo 01: Arquitetura de sistemas e APIs em Rust',
    path: 'rust-advanced/rust-module-1',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Fronteiras de crates e workspaces em escala, dependências acíclicas e features',
      'Design de API pública e semver: tipos validados, `#[non_exhaustive]`, trait selada e erros',
      'Ownership como fronteira de concorrência: handles, `Arc`, `Send + Sync` e ausência de lock guard na API',
      'Topologia: monólito modular, atores, comandos moveis, backpressure e supervisão',
      'Operação como requisito de arquitetura: configuração tipada, prontidão, shutdown e ADRs',
    ],
    lab: 'Montar o workspace `armazem` em quatro etapas cumulativas: domínio e porta validados, adapter em memória sob contrato, configuração tipada e CLI com prontidão, encerramento gracioso e códigos de saída.',
    lessons: [
      {
        id: '1-fronteiras-crates',
        slug: 'fronteiras-crates',
        title: 'Fronteiras de crates e workspaces',
      },
      {
        id: '2-design-api-publica-semver',
        slug: 'design-api-publica-semver',
        title: 'Design de API pública e semver',
      },
      {
        id: '3-ownership-concorrencia',
        slug: 'ownership-concorrencia',
        title: 'Ownership como fronteira de concorrência',
      },
      {
        id: '4-topologia-atores',
        slug: 'topologia-atores',
        title: 'Topologia: monólito modular, atores e supervisão',
      },
      {
        id: '5-operacao-arquitetura',
        slug: 'operacao-arquitetura',
        title: 'Operação como requisito de arquitetura',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-advanced-module-2': {
    name: 'Módulo 02: Concorrência avançada (memória, lock-free e atores)',
    path: 'rust-advanced/rust-module-2',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Modelo de memória: happens-before, data races, `Ordering` e publicação segura',
      'Atomics, CAS, ABA, tagged pointers e spinlock com contrato de guard',
      'Estruturas lock-free, filas limitadas e crates `crossbeam-queue`, `flume` e `arc-swap`',
      'Sharding, atores, backpressure, contenção de cache e supervisão',
      'Testes de concorrência determinísticos com `loom`, estresse e invariantes',
    ],
    lab: 'Evoluir o `armazem` com `ArmazemSharded`, métricas atômicas, ator de importação com fila limitada, CLI com `importar` e `metricas`, testes de estresse e modelo `loom`.',
    lessons: [
      {
        id: '1-modelo-memoria-ordering',
        slug: 'modelo-memoria-ordering',
        title: 'Modelo de memória e `Ordering`',
      },
      {
        id: '2-atomics-cas-aba-spinlock',
        slug: 'atomics-cas-aba-spinlock',
        title: 'Atomics, CAS, ABA e spinlock',
      },
      {
        id: '3-lock-free-filas-limitadas',
        slug: 'lock-free-filas-limitadas',
        title: 'Estruturas lock-free e filas limitadas',
      },
      {
        id: '4-sharding-atores-contencao',
        slug: 'sharding-atores-contencao',
        title: 'Sharding, atores e contenção',
      },
      {
        id: '5-testes-concorrencia-loom-estresse',
        slug: 'testes-concorrencia-loom-estresse',
        title: 'Testes de concorrência com `loom` e estresse',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-advanced-module-3': {
    name: 'Módulo 03: Internals de async (Future, Pin, runtime e reactor)',
    path: 'rust-advanced/rust-module-3',
    published: true,
    workloadHours: 4,
    syllabus: [
      '`Future::poll` manual, `Context`, `Waker` e executor mínimo',
      '`Pin`/`Unpin`, auto-referências e combinadores seguros',
      'Cancelamento, `Drop`, cancel-safety e timeout',
      'Reactor com `mio`, readiness, timers e integração com o executor',
      'Como o Tokio organiza runtime, I/O, tempo e trabalho bloqueante; testes determinísticos em ambos os runtimes',
    ],
    lab: 'Evoluir o `armazem` com `armazem-runtime` (executor, reactor `mio`, timers, rede TCP) e `armazem-server` concorrente com protocolo textual temporário, timeout, cancelamento e shutdown gracioso.',
    lessons: [
      {
        id: '1-future-poll-waker',
        slug: 'future-poll-waker',
        title: '`Future`, `poll` e `Waker`',
      },
      {
        id: '2-pin-unpin-combinadores',
        slug: 'pin-unpin-combinadores',
        title: '`Pin`, `Unpin` e combinadores seguros',
      },
      {
        id: '3-cancelamento-drop-cancel-safety',
        slug: 'cancelamento-drop-cancel-safety',
        title: 'Cancelamento, `Drop` e cancel-safety',
      },
      {
        id: '4-reactor-mio-timers',
        slug: 'reactor-mio-timers',
        title: 'Reactor com `mio` e timers',
      },
      {
        id: '5-runtime-tokio-testes',
        slug: 'runtime-tokio-testes',
        title: 'Runtime, Tokio e testes determinísticos',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-advanced-module-4': {
    name: 'Módulo 04: Redes e protocolos binários',
    path: 'rust-advanced/rust-module-4',
    published: true,
    workloadHours: 4,
    syllabus: [
      'TCP versus UDP, stream versus mensagem e framing por tamanho',
      'Cabeçalho binário, big-endian, payloads prefixados e codec incremental',
      'Handshake de versão, máquina de estados da sessão e compatibilidade',
      'Leitura e escrita parciais, timeouts, fila limitada, backpressure e half-close',
      'Codec sans-I/O, testes com fluxo simulado e integração TCP com cliente e servidor',
    ],
    lab: 'Evoluir o `armazem` com `armazem-proto` e `armazem-client`: protocolo binário versionado com `GET`, `PUT`, `DELETE` e `SCAN`, handshake, sessão, limites, backpressure, half-close e testes determinísticos.',
    lessons: [
      {
        id: '1-stream-framing',
        slug: 'stream-framing',
        title: 'Do stream ao frame',
      },
      {
        id: '2-codec-binario',
        slug: 'codec-binario',
        title: 'Codec binário do protocolo',
      },
      {
        id: '3-handshake-sessao',
        slug: 'handshake-sessao',
        title: 'Handshake de versão e sessão',
      },
      {
        id: '4-io-robusto',
        slug: 'io-robusto',
        title: 'I/O parcial, timeout, backpressure e half-close',
      },
      {
        id: '5-cliente-testes',
        slug: 'cliente-testes',
        title: 'Cliente e testes com fluxo simulado',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-advanced-module-5': {
    name: 'Módulo 05: Persistência de baixo nível',
    path: 'rust-advanced/rust-module-5',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Durabilidade: write, page cache, sync_data, sync_all, escrita parcial e rename atômico',
      'Formato do WAL: LSN, tipo, tamanho, payload, CRC32C, cauda truncada e corrupção',
      'Segmentos, snapshot atômico, replay idempotente e descarte seguro',
      'Índice LSM: memtable, SSTable, índice esparso, tombstones e compactação',
      'Testes de crash com disco simulado, corte em todo o registro e verificação',
    ],
    lab: 'Evoluir o `armazem` com `armazem-wal` e `armazem-persist`: WAL com CRC, fsync configurável, snapshot com rotação de segmentos, servidor com `--data-dir` e verificação de corrupção.',
    lessons: [
      {
        id: '1-durabilidade-fsync',
        slug: 'durabilidade-fsync',
        title: 'Durabilidade e fsync',
      },
      {
        id: '2-formato-wal',
        slug: 'formato-wal',
        title: 'Formato do WAL',
      },
      {
        id: '3-segmentos-recuperacao',
        slug: 'segmentos-recuperacao',
        title: 'Segmentos e recuperação',
      },
      {
        id: '4-indice-lsm',
        slug: 'indice-lsm',
        title: 'Índice LSM e compactação',
      },
      {
        id: '5-testes-crash',
        slug: 'testes-crash',
        title: 'Testes de crash e corrupção',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-advanced-module-6': {
    name: 'Módulo 06: unsafe, memória e FFI',
    path: 'rust-advanced/rust-module-6',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Contratos de unsafe, UB e encapsulamento em APIs seguras',
      'MaybeUninit, ManuallyDrop, repr(C), offset_of!, alinhamento e padding',
      'Abstrações seguras com UnsafeCell, atomics e auditoria de Send e Sync',
      'FFI com C via cc: ownership na travessia, callbacks, catch_unwind e bindgen',
      'mmap com memmap2: arquivo vazio, imutabilidade, SIGBUS e validação de limites',
    ],
    lab: 'Evoluir o `armazem` com `armazem-ffi` e `armazem-mmap`: wrapper seguro sobre lib C de CRC32C e RLE, snapshot comprimido `ARMZ`, verificação por `mmap` com `--mmap` na CLI e no servidor, e testes de robustez.',
    lessons: [
      {
        id: '1-contratos-unsafe-ub',
        slug: 'contratos-unsafe-ub',
        title: 'Contratos de unsafe e UB',
      },
      {
        id: '2-maybeuninit-layout',
        slug: 'maybeuninit-layout',
        title: 'MaybeUninit, layout e ManuallyDrop',
      },
      {
        id: '3-abstracoes-seguras-send-sync',
        slug: 'abstracoes-seguras-send-sync',
        title: 'Abstrações seguras e Send/Sync',
      },
      {
        id: '4-ffi-c-ownership-callbacks',
        slug: 'ffi-c-ownership-callbacks',
        title: 'FFI com C: ownership e callbacks',
      },
      {
        id: '5-mmap-memmap2-auditoria',
        slug: 'mmap-memmap2-auditoria',
        title: 'mmap com memmap2 e auditoria',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-advanced-module-7': {
    name: 'Módulo 07: performance e data-oriented design',
    path: 'rust-advanced/rust-module-7',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Cache lines, AoS versus SoA, layout de structs, padding e false sharing',
      'Alocação no caminho quente: arenas, Cow, SmallVec, Bytes e offsets',
      'Parsing zero-copy com fatias, validação de limites e memchr',
      'SIMD com std::arch, autovectorização, detecção em runtime, PGO, BOLT e cachegrind',
      'Medição com baseline, aquecimento, mediana, black_box e teste de desempenho',
    ],
    lab: 'Otimizar o caminho quente do `armazem` com `armazem-fast`: CRC32C via SSE4.2 com fallback, parsing zero-copy do WAL, índice compacto SoA com busca binária e benchmark `armazem-bench` comparado ao baseline do `armazem-wal`.',
    lessons: [
      {
        id: '1-cache-linhas-layout',
        slug: 'cache-linhas-layout',
        title: 'Cache lines e layout de dados',
      },
      {
        id: '2-alocacao-arenas',
        slug: 'alocacao-arenas',
        title: 'Alocação, arenas e Cow',
      },
      {
        id: '3-parsing-zero-copy',
        slug: 'parsing-zero-copy',
        title: 'Parsing zero-copy e memchr',
      },
      {
        id: '4-simd-runtime',
        slug: 'simd-runtime',
        title: 'SIMD, runtime e ferramentas de perfil',
      },
      {
        id: '5-medicao-baseline',
        slug: 'medicao-baseline',
        title: 'Medição, baseline e benchmark',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-advanced-module-8': {
    name: 'Módulo 08: Sistemas distribuídos I (falhas, tempo e consistência)',
    path: 'rust-advanced/rust-module-8',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Modelos de falha, timeout, retry idempotente, jitter e circuit breaker',
      'Relógios monotônicos versus parede, Lamport e HLC',
      'Linearizabilidade, consistência causal, eventual e CAP na prática',
      'Quórum de escrita e leitura, leases com expiração e fencing tokens',
      'Testes determinísticos com relógio manual, rede simulada e injeção de falhas',
    ],
    lab: 'Construir o cluster simulado do `armazem` em quatro etapas: transporte e relógio determinísticos, quórum de escrita/leitura, leases com expiração e fencing tokens, e injeção de falhas com cenário completo reproduzível.',
    lessons: [
      {
        id: '1-falhas-timeout-retry',
        slug: 'falhas-timeout-retry',
        title: 'Falhas, timeout, retry e disjuntor',
      },
      {
        id: '2-relogios-lamport-hlc',
        slug: 'relogios-lamport-hlc',
        title: 'Relógios, Lamport e HLC',
      },
      {
        id: '3-consistencia-cap',
        slug: 'consistencia-cap',
        title: 'Consistência e CAP na prática',
      },
      {
        id: '4-quorum-leases-fencing',
        slug: 'quorum-leases-fencing',
        title: 'Quórum, leases e fencing tokens',
      },
      {
        id: '5-injecao-falhas-testes',
        slug: 'injecao-falhas-testes',
        title: 'Injeção de falhas e testes determinísticos',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-advanced-module-9': {
    name: 'Módulo 09: Sistemas distribuídos II (replicação, consenso e rebalanceamento)',
    path: 'rust-advanced/rust-module-9',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Replicação de máquina de estados: líder-seguidor, log indexado, commit_index e applied_index',
      'Raft: termos, eleição, log matching, commit por maioria e segurança',
      'Snapshot com checksum, compactação do log, recuperação e seguidor atrasado',
      'Consistent hashing com nós virtuais, plano de migração e operação de membros',
      'Cluster em localhost e testes de invariantes de consenso e rebalanceamento',
    ],
    lab: 'Construir o cluster replicado em quatro etapas cumulativas: log líder-seguidor com commit por maioria, eleição e termos no estilo Raft, snapshot com compactação e recuperação, e consistent hashing com rebalanceamento.',
    lessons: [
      {
        id: '1-replicacao-log-lider-seguidor',
        slug: 'replicacao-log-lider-seguidor',
        title: 'Replicação líder-seguidor e log indexado',
      },
      {
        id: '2-raft-eleicao-termos-commit',
        slug: 'raft-eleicao-termos-commit',
        title: 'Raft: termos, eleição e commit',
      },
      {
        id: '3-snapshot-recovery-compactacao',
        slug: 'snapshot-recovery-compactacao',
        title: 'Snapshot, recuperação e compactação',
      },
      {
        id: '4-consistent-hashing-rebalanceamento',
        slug: 'consistent-hashing-rebalanceamento',
        title: 'Consistent hashing e rebalanceamento',
      },
      {
        id: '5-operacao-membros-testes-seguranca',
        slug: 'operacao-membros-testes-seguranca',
        title: 'Operação de membros, cluster em localhost e testes',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-advanced-module-10': {
    name: 'Módulo 10: Observabilidade, operação e caos',
    path: 'rust-advanced/rust-module-10',
    published: true,
    workloadHours: 4,
    syllabus: [
      'Traces, spans, contexto W3C traceparent, propagação e amostragem',
      'Métricas e histogramas, cardinalidade, RED/USE e SLO',
      'Logs correlacionados, auditoria e feature flags',
      'Readiness/liveness, degradação, carga, caos e runbooks',
      'Operação de incidentes, burn rate e postmortem sem culpa',
    ],
    lab: 'Instrumentar o `armazem` em quatro etapas cumulativas: tracing com contexto W3C, métricas/histogramas/SLO, logs/auditoria/feature flags e máquina de estados de operação com experimento de caos determinístico.',
    lessons: [
      {
        id: '1-tracing-spans-w3c-sampling',
        slug: 'tracing-spans-w3c-sampling',
        title: 'Traces, spans, contexto W3C e amostragem',
      },
      {
        id: '2-metricas-histogramas-slo',
        slug: 'metricas-histogramas-slo',
        title: 'Métricas, histogramas, cardinalidade e SLO',
      },
      {
        id: '3-logs-correlacionados-auditoria-feature-flags',
        slug: 'logs-correlacionados-auditoria-feature-flags',
        title: 'Logs correlacionados, auditoria e feature flags',
      },
      {
        id: '4-operacao-readiness-carga-runbooks',
        slug: 'operacao-readiness-carga-runbooks',
        title: 'Readiness, liveness, degradação e runbooks',
      },
      {
        id: '5-caos-carga-slo-incidentes',
        slug: 'caos-carga-slo-incidentes',
        title: 'Caos, carga, SLO e operação de incidentes',
      },
      {
        id: '6-laboratorio',
        slug: 'laboratorio',
        title: 'Laboratório',
        optional: true,
      },
    ],
  },
  'rust-extra-ia': {
    name: 'Módulo Extra: IA em Rust com Rig',
    path: 'rust-extra/ia',
    published: true,
    workloadHours: 4,
    syllabus: [
      'IA generativa, modelos de fundação, tokens, janela de contexto, amostragem e alucinação',
      'Prompt, RAG, ferramentas, agentes, memória, MCP e finetune: o mapa das aplicações',
      'Onde o Rust entra e comparação com Spring AI, LangChain4j, LangChainGo, Genkit Go e Eino',
      'Testes de IA com `rig::test_utils` e `rig-cassette`, e primeiro contato com Ollama local (`gemma4:e2b`)',
      'Primeiro agente com Rig: provider, prompt de sistema e pergunta, com Ollama como padrão e DeepSeek, OpenAI e Gemini opcionais por variável de ambiente',
      'Contexto, streaming, tokens e escolha de modelo',
      'Saída estruturada com tipos Rust: esquema, `serde` e validação',
      'Embeddings e busca semântica',
      'RAG para arquivos Markdown com `rig-sqlite` e fonte citada',
      'PDF e documentos reais: leitura, extração de texto e divisão em trechos',
      'Ferramentas com `#[rig_tool]`, agentes e memória entre execuções',
      'Avaliação, custo e operação: qualidade, latência, limites e telemetria',
      'Segurança, prompt injection, validação de ferramentas e MCP com `rig-rmcp`',
    ],
    lab: 'Laboratório opcional em construção: evoluir o `estante` com indexação de Markdown e PDF, busca semântica, RAG com fonte citada, ferramentas, memória entre execuções e uma pequena suíte de avaliação local.',
    lessons: [
      {
        id: '1-o-que-e-ia-generativa',
        slug: 'o-que-e-ia-generativa',
        title: 'O que é IA generativa e onde o Rust entra',
      },
      {
        id: '2-primeiro-agente-com-rig',
        slug: 'primeiro-agente-com-rig',
        title: 'Primeiro agente com Rig e Ollama',
      },
    ],
  },
};

export const COURSES = {
  'rust-basic': {
    name: 'Curso Básico de Rust',
    path: 'rust-basic',
    workloadHours: 40,
    modules: [
      'rust-basic-module-1',
      'rust-basic-module-2',
      'rust-basic-module-3',
      'rust-basic-module-4',
      'rust-basic-module-5',
      'rust-basic-module-6',
      'rust-basic-module-7',
      'rust-basic-module-8',
      'rust-basic-module-9',
      'rust-basic-module-10',
    ],
  },
  'rust-middle': {
    name: 'Curso Intermediário de Rust',
    path: 'rust-middle',
    workloadHours: 40,
    modules: [
      'rust-middle-module-1',
      'rust-middle-module-2',
      'rust-middle-module-3',
      'rust-middle-module-4',
      'rust-middle-module-5',
      'rust-middle-module-6',
      'rust-middle-module-7',
      'rust-middle-module-8',
      'rust-middle-module-9',
      'rust-middle-module-10',
    ],
  },
  'rust-advanced': {
    name: 'Curso Avançado de Rust',
    path: 'rust-advanced',
    workloadHours: 40,
    modules: [
      'rust-advanced-module-1',
      'rust-advanced-module-2',
      'rust-advanced-module-3',
      'rust-advanced-module-4',
      'rust-advanced-module-5',
      'rust-advanced-module-6',
      'rust-advanced-module-7',
      'rust-advanced-module-8',
      'rust-advanced-module-9',
      'rust-advanced-module-10',
    ],
  },
};

export function getModuleConfig(moduleId) {
  return MODULES[moduleId] ?? null;
}

export function getModuleLessons(moduleId) {
  return getModuleConfig(moduleId)?.lessons ?? [];
}

export function getCourseConfig(courseId) {
  return COURSES[courseId] ?? null;
}

export function getCourseModules(courseId) {
  const course = getCourseConfig(courseId);
  if (!course) {
    return [];
  }

  return course.modules
    .map((moduleId) => {
      const config = getModuleConfig(moduleId);
      return config ? {id: moduleId, ...config} : null;
    })
    .filter(Boolean);
}

export function getCourseForModule(moduleId) {
  for (const [courseId, course] of Object.entries(COURSES)) {
    if (course.modules.includes(moduleId)) {
      return {id: courseId, ...course};
    }
  }
  return null;
}

export function buildLessonPath(moduleId, slug) {
  const modulePath = getModuleConfig(moduleId)?.path;
  return modulePath ? `/docs/${modulePath}/${slug}` : null;
}
