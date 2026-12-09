import {getCourseModules} from './modules';

const PROGRESS_KEY = 'lets-rust:progress:v1';
export const PROGRESS_CHANGED_EVENT = 'lets-rust:progress-changed';

export function loadProgress() {
  if (typeof window === 'undefined') {
    return {};
  }

  try {
    const raw = window.localStorage.getItem(PROGRESS_KEY);
    return raw ? JSON.parse(raw) : {};
  } catch (error) {
    console.error('Não foi possível ler o progresso salvo.', error);
    return {};
  }
}

export function saveProgress(progress) {
  if (typeof window === 'undefined') {
    return;
  }

  try {
    window.localStorage.setItem(PROGRESS_KEY, JSON.stringify(progress));
    window.dispatchEvent(new CustomEvent(PROGRESS_CHANGED_EVENT));
  } catch (error) {
    console.error('Não foi possível salvar o progresso.', error);
  }
}

export function isLessonComplete(moduleId, lessonId) {
  const progress = loadProgress();
  return Boolean(progress[moduleId]?.[lessonId]);
}

export function markLessonComplete(moduleId, lessonId, completed = true) {
  const progress = loadProgress();
  const moduleProgress = {...(progress[moduleId] ?? {})};

  if (completed) {
    moduleProgress[lessonId] = new Date().toISOString();
  } else {
    delete moduleProgress[lessonId];
  }

  saveProgress({...progress, [moduleId]: moduleProgress});
}

export function getModuleProgress(moduleId, lessons = []) {
  const progress = loadProgress();
  const moduleProgress = progress[moduleId] ?? {};
  const isDone = (lesson) => Boolean(moduleProgress[lesson.id]);

  // Aulas com `optional: true` (como o laboratório) aparecem no checklist, mas
  // não bloqueiam o certificado.
  const requiredLessons = lessons.filter((lesson) => !lesson.optional);
  const optionalLessons = lessons.filter((lesson) => lesson.optional);
  const completed = lessons.filter(isDone);
  const completedRequired = requiredLessons.filter(isDone);
  const pending = requiredLessons.filter((lesson) => !isDone(lesson));

  return {
    completed,
    completedRequired,
    pending,
    optional: optionalLessons,
    optionalCompletedCount: optionalLessons.filter(isDone).length,
    optionalTotal: optionalLessons.length,
    completedCount: completedRequired.length,
    total: requiredLessons.length,
    isComplete: lessons.length > 0 && pending.length === 0,
  };
}

export function getLessonCompletionDate(moduleId, lessonId) {
  const progress = loadProgress();
  return progress[moduleId]?.[lessonId] ?? null;
}

export function getCourseProgress(courseId) {
  const modules = getCourseModules(courseId).map((module) => ({
    ...module,
    progress: getModuleProgress(module.id, module.lessons),
  }));

  const totalLessons = modules.reduce(
    (total, module) => total + module.progress.total,
    0,
  );
  const completedLessons = modules.reduce(
    (total, module) => total + module.progress.completedCount,
    0,
  );
  const publishedModules = modules.filter((module) => module.published);
  const allPublished =
    modules.length > 0 && publishedModules.length === modules.length;
  const allComplete =
    allPublished && modules.every((module) => module.progress.isComplete);

  return {
    modules,
    totalLessons,
    completedLessons,
    publishedCount: publishedModules.length,
    allPublished,
    allComplete,
  };
}
