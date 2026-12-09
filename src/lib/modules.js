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
    published: false,
    syllabus: [
      '`panic!` e `Result`',
      'O operador `?`',
      'Erros customizados',
      '`thiserror` e `anyhow`',
      'Logging com `log` e `tracing`',
    ],
    lab: 'Criar funções com tratamento de erros e logging estruturado.',
    lessons: [],
  },
  'rust-basic-module-7': {
    name: 'Módulo 07: Coleções e iteradores',
    path: 'rust-basic/rust-module-7',
    published: false,
    syllabus: [
      '`Vec`, `HashMap`, `HashSet` e `BTreeMap`',
      'Closures',
      'Iteradores e adaptadores',
      '`collect` e consumo de iteradores',
    ],
    lab: 'Construir um pipeline de processamento de dados com `Iterator`.',
    lessons: [],
  },
  'rust-basic-module-8': {
    name: 'Módulo 08: Módulos, crates e Cargo',
    path: 'rust-basic/rust-module-8',
    published: false,
    syllabus: [
      '`mod` e visibilidade com `pub`',
      'Organização de projetos (`bin` e `lib`)',
      '`Cargo.toml`, features e workspaces',
      'Gerenciamento de dependências',
    ],
    lab: 'Organizar o projeto CRUD em múltiplos módulos e um workspace.',
    lessons: [],
  },
  'rust-basic-module-9': {
    name: 'Módulo 09: Testes e qualidade de código',
    path: 'rust-basic/rust-module-9',
    published: false,
    syllabus: [
      'Testes unitários',
      'Testes de integração',
      'Doc tests',
      '`clippy` e `rustfmt`',
      'Cobertura de código',
    ],
    lab: 'Criar testes unitários e de integração para o CRUD.',
    lessons: [],
  },
  'rust-basic-module-10': {
    name: 'Módulo 10: Web, async e deploy',
    path: 'rust-basic/rust-module-10',
    published: false,
    syllabus: [
      'HTTP com `axum`',
      'JSON, status codes e validação',
      '`async`/`await` com `tokio`',
      'Banco de dados com `sqlx`',
      'Docker, `tracing` e observabilidade',
    ],
    lab: 'Containerizar o serviço e expor métricas, traces e logs.',
    lessons: [],
  },
};

export const COURSES = {
  'rust-basic': {
    name: 'Curso Básico de Rust',
    path: 'rust-basic',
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

export function buildLessonPath(moduleId, slug) {
  const modulePath = getModuleConfig(moduleId)?.path;
  return modulePath ? `/docs/${modulePath}/${slug}` : null;
}
