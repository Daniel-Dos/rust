// Configuração dos módulos do curso.
//
// `lessonIds` são as aulas que o aluno precisa marcar como concluídas antes de
// liberar o certificado. O `slug` é usado apenas para montar o link da aula na
// lista de progresso do certificado.
export const MODULES = {
  'rust-basic-module-1': {
    name: 'Módulo 01 — Introdução e fundamentos da linguagem Rust',
    path: 'rust-basic/rust-module-1',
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
      },
    ],
  },
};

export function getModuleConfig(moduleId) {
  return MODULES[moduleId] ?? null;
}

export function getModuleLessons(moduleId) {
  return getModuleConfig(moduleId)?.lessons ?? [];
}

export function buildLessonPath(moduleId, slug) {
  const modulePath = getModuleConfig(moduleId)?.path;
  return modulePath ? `/docs/${modulePath}/${slug}` : null;
}
