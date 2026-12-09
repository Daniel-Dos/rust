import React, {useEffect, useState} from 'react';

import styles from './styles.module.css';

import {getModuleLessons} from '@site/src/lib/modules';
import {
  getModuleProgress,
  isLessonComplete,
  markLessonComplete,
  PROGRESS_CHANGED_EVENT,
} from '@site/src/lib/progress';

export default function LessonComplete({moduleId, lessonId}) {
  const [completed, setCompleted] = useState(false);
  const [progress, setProgress] = useState({completedCount: 0, total: 0});
  const isOptional = getModuleLessons(moduleId).some(
    (lesson) => lesson.id === lessonId && lesson.optional,
  );

  useEffect(() => {
    const refresh = () => {
      setCompleted(isLessonComplete(moduleId, lessonId));
      const moduleProgress = getModuleProgress(
        moduleId,
        getModuleLessons(moduleId),
      );
      setProgress({
        completedCount: moduleProgress.completedCount,
        total: moduleProgress.total,
      });
    };

    refresh();
    window.addEventListener(PROGRESS_CHANGED_EVENT, refresh);
    window.addEventListener('storage', refresh);

    return () => {
      window.removeEventListener(PROGRESS_CHANGED_EVENT, refresh);
      window.removeEventListener('storage', refresh);
    };
  }, [moduleId, lessonId]);

  const percentage =
    progress.total > 0
      ? Math.round((progress.completedCount / progress.total) * 100)
      : 0;

  return (
    <section className={styles.box} aria-label="Progresso do módulo">
      <div className={styles.text}>
        <strong className={styles.heading}>
          {isOptional
            ? completed
              ? 'Laboratório concluído 🦀'
              : 'Laboratório opcional'
            : completed
              ? 'Aula concluída 🦀'
              : 'Concluiu esta aula?'}
        </strong>
        <span className={styles.description}>
          {isOptional
            ? completed
              ? 'Bom trabalho! O laboratório é opcional e não conta para o certificado.'
              : 'Marcar ajuda a acompanhar seus estudos, mas não é exigido para liberar o certificado.'
            : completed
              ? 'Bom trabalho! Continue para a próxima aula.'
              : 'Marque a aula como concluída para acompanhar seu progresso no módulo.'}
        </span>
      </div>

      <div className={styles.progressRow}>
        <div
          className={styles.track}
          role="progressbar"
          aria-valuemin={0}
          aria-valuemax={progress.total}
          aria-valuenow={progress.completedCount}
          aria-label="Aulas obrigatórias concluídas no módulo">
          <div className={styles.fill} style={{width: `${percentage}%`}} />
        </div>
        <span className={styles.count}>
          {progress.completedCount} de {progress.total} aulas obrigatórias
        </span>
      </div>

      <div className={styles.actions}>
        {completed ? (
          <button
            type="button"
            className={styles.undo}
            onClick={() => markLessonComplete(moduleId, lessonId, false)}>
            Desmarcar esta aula
          </button>
        ) : (
          <button
            type="button"
            className={styles.button}
            onClick={() => markLessonComplete(moduleId, lessonId, true)}>
            Marcar aula como concluída
          </button>
        )}
      </div>
    </section>
  );
}
