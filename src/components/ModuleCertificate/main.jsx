import React, {useEffect, useId, useState} from 'react';
import Link from '@docusaurus/Link';

import styles from './styles.module.css';

import {
  buildCertificateFileName,
  formatCertificateDate,
  generateCertificatePdf,
} from './certificate';

import {
  buildLessonPath,
  getCourseForModule,
  getModuleConfig,
  getModuleLessons,
} from '@site/src/lib/modules';
import {
  getModuleProgress,
  PROGRESS_CHANGED_EVENT,
} from '@site/src/lib/progress';

const CERTIFICATES_KEY = 'lets-rust:certificates:v1';
const STUDENT_NAME_KEY = 'lets-rust:student-name';

const DIPLOMA_IMAGE =
  require('@site/static/img/ferris/web/ferris-diploma.webp').default;

const DIPLOMA_ALT =
  'Ferris usando capelo e segurando um diploma de Rust com laço vermelho.';

function loadCertificates() {
  try {
    const raw = window.localStorage.getItem(CERTIFICATES_KEY);
    return raw ? JSON.parse(raw) : {};
  } catch (error) {
    console.error('Não foi possível ler os certificados salvos.', error);
    return {};
  }
}

function persistCertificates(certificates) {
  try {
    window.localStorage.setItem(
      CERTIFICATES_KEY,
      JSON.stringify(certificates),
    );
  } catch (error) {
    console.error('Não foi possível salvar o certificado.', error);
  }
}

export default function ModuleCertificate({
  moduleId,
  moduleName,
  title = 'Certificado de conclusão',
}) {
  const inputId = useId();
  const moduleConfig = getModuleConfig(moduleId);
  const course = getCourseForModule(moduleId);
  const moduleLessons = getModuleLessons(moduleId);
  const requiredLessons = moduleLessons.filter((lesson) => !lesson.optional);

  const [studentName, setStudentName] = useState('');
  const [completion, setCompletion] = useState(null);
  const [progress, setProgress] = useState({
    completed: [],
    pending: requiredLessons,
    completedCount: 0,
    total: requiredLessons.length,
    isComplete: false,
  });
  const [isGenerating, setIsGenerating] = useState(false);
  const [error, setError] = useState('');
  const [success, setSuccess] = useState(false);

  useEffect(() => {
    const refresh = () => {
      const certificates = loadCertificates();
      const savedCompletion = certificates[moduleId] ?? null;
      setCompletion(savedCompletion);
      setProgress(getModuleProgress(moduleId, moduleLessons));

      let savedName = '';
      try {
        savedName = window.localStorage.getItem(STUDENT_NAME_KEY) ?? '';
      } catch (storageError) {
        console.error('Não foi possível ler o nome salvo.', storageError);
      }

      setStudentName(
        (current) => current || savedCompletion?.studentName || savedName,
      );
    };

    refresh();
    window.addEventListener(PROGRESS_CHANGED_EVENT, refresh);
    window.addEventListener('storage', refresh);

    return () => {
      window.removeEventListener(PROGRESS_CHANGED_EVENT, refresh);
      window.removeEventListener('storage', refresh);
    };
  }, [moduleId, moduleLessons]);

  const hasLessons = moduleLessons.length > 0;
  // Um certificado já emitido continua liberado para novo download.
  const unlocked = !hasLessons || progress.isComplete || Boolean(completion);
  const percentage =
    progress.total > 0
      ? Math.round((progress.completedCount / progress.total) * 100)
      : 0;

  const handleSubmit = async (event) => {
    event.preventDefault();

    if (!unlocked) {
      setError('Conclua todas as aulas do módulo para liberar o certificado.');
      setSuccess(false);
      return;
    }

    const normalizedName = studentName.trim().replace(/\s+/g, ' ');
    if (normalizedName.length < 3) {
      setError('Informe seu nome completo para gerar o certificado.');
      setSuccess(false);
      return;
    }

    setError('');
    setSuccess(false);
    setIsGenerating(true);

    // Preserva a data original caso o aluno apenas baixe o certificado de novo.
    const completionDate =
      completion?.completionDate ?? new Date().toISOString();
    const record = {
      studentName: normalizedName,
      moduleName,
      completionDate,
    };

    try {
      const doc = await generateCertificatePdf({
        ...record,
        courseName: course?.name,
        workloadHours: moduleConfig?.workloadHours,
        syllabus: moduleConfig?.syllabus,
        lab: moduleConfig?.lab,
      });
      doc.save(buildCertificateFileName(normalizedName, moduleId));

      const certificates = loadCertificates();
      certificates[moduleId] = record;
      persistCertificates(certificates);

      try {
        window.localStorage.setItem(STUDENT_NAME_KEY, normalizedName);
      } catch (storageError) {
        console.error('Não foi possível salvar o nome do aluno.', storageError);
      }

      setCompletion(record);
      setSuccess(true);
    } catch (generationError) {
      console.error('Falha ao gerar o certificado.', generationError);
      setError(
        'Não foi possível gerar o PDF. Tente novamente ou use outro navegador.',
      );
    } finally {
      setIsGenerating(false);
    }
  };

  return (
    <div className={styles.card}>
      <div className={styles.header}>
        <div className={styles.headerText}>
          <h3 className={styles.title}>{title}</h3>
          <p className={styles.subtitle}>
            {unlocked
              ? 'Informe seu nome completo para gerar o certificado em PDF com o nome do módulo, a carga horária, a ementa e a data de conclusão.'
              : 'O certificado é liberado depois que você conclui todas as aulas obrigatórias do módulo. O laboratório é opcional.'}
          </p>
        </div>
        <img
          src={DIPLOMA_IMAGE}
          alt={DIPLOMA_ALT}
          className={styles.illustration}
          width={700}
          height={560}
          loading="lazy"
          decoding="async"
        />
      </div>

      {!unlocked && hasLessons && (
        <div className={styles.locked}>
          <div className={styles.lockHeader}>
            <span aria-hidden="true">🔒</span>
            <strong>Certificado bloqueado</strong>
          </div>

          <div className={styles.progressRow}>
            <div
              className={styles.track}
              role="progressbar"
              aria-valuemin={0}
              aria-valuemax={progress.total}
              aria-valuenow={progress.completedCount}
              aria-label="Aulas obrigatórias concluídas no módulo">
              <div
                className={styles.fill}
                style={{width: `${percentage}%`}}
              />
            </div>
            <span className={styles.count}>
              {progress.completedCount}/{progress.total} aulas obrigatórias
            </span>
          </div>

          <ul className={styles.checklist}>
            {moduleLessons.map((lesson) => {
              const path = buildLessonPath(moduleId, lesson.slug);
              const isDone = progress.completed.some(
                (completedLesson) => completedLesson.id === lesson.id,
              );

              return (
                <li
                  key={lesson.id}
                  className={isDone ? styles.lessonDone : styles.lesson}>
                  <span className={styles.lessonMark} aria-hidden="true">
                    {isDone ? '✓' : '○'}
                  </span>
                  {path ? (
                    <Link to={path} className={styles.lessonLink}>
                      {lesson.title}
                    </Link>
                  ) : (
                    <span>{lesson.title}</span>
                  )}
                  {lesson.optional && (
                    <span className={styles.optionalTag}>opcional</span>
                  )}
                </li>
              );
            })}
          </ul>

          <p className={styles.hint}>
            Use o botão <strong>“Marcar aula como concluída”</strong> ao final de
            cada aula obrigatória. O laboratório é opcional e não conta para o
            certificado. Seu progresso fica salvo apenas neste navegador.
          </p>
        </div>
      )}

      {completion && (
        <div className={styles.completed}>
          <strong>Módulo concluído</strong>
          <span>
            {completion.studentName} ·{' '}
            {formatCertificateDate(completion.completionDate)}
          </span>
        </div>
      )}

      <form className={styles.form} onSubmit={handleSubmit}>
        <label className={styles.label} htmlFor={inputId}>
          Nome completo
        </label>
        <input
          id={inputId}
          className={styles.input}
          type="text"
          value={studentName}
          onChange={(event) => {
            setStudentName(event.target.value);
            setError('');
            setSuccess(false);
          }}
          placeholder="Ex.: Maria da Silva"
          autoComplete="name"
          minLength={3}
          required
          disabled={!unlocked}
        />
        <button
          type="submit"
          className={styles.button}
          disabled={isGenerating || !unlocked}>
          {!unlocked
            ? 'Conclua as aulas para liberar'
            : isGenerating
              ? 'Gerando PDF...'
              : completion
                ? 'Baixar certificado novamente'
                : 'Concluir módulo e baixar certificado'}
        </button>
      </form>

      {error && (
        <p className={styles.error} role="alert">
          {error}
        </p>
      )}
      {success && (
        <p className={styles.success} role="status">
          Certificado gerado! O download deve começar automaticamente.
        </p>
      )}

      <p className={styles.note}>
        Seu nome, o progresso e a data de conclusão ficam salvos apenas neste
        navegador. Nenhum dado é enviado para servidores.
      </p>
    </div>
  );
}
