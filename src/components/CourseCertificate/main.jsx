import React, {useEffect, useId, useState} from 'react';
import Link from '@docusaurus/Link';

import baseStyles from '../ModuleCertificate/styles.module.css';
import styles from './styles.module.css';

import {
  buildCourseCertificateFileName,
  formatCertificateDate,
  generateCourseCertificatePdf,
} from '../ModuleCertificate/certificate';

import {getCourseConfig, getCourseModules} from '@site/src/lib/modules';
import {
  getCourseProgress,
  PROGRESS_CHANGED_EVENT,
} from '@site/src/lib/progress';

const COURSE_CERTIFICATES_KEY = 'lets-rust:course-certificates:v1';
const STUDENT_NAME_KEY = 'lets-rust:student-name';

const DIPLOMA_IMAGE =
  require('@site/static/img/ferris/web/ferris-diploma.webp').default;

const DIPLOMA_ALT =
  'Ferris usando capelo e segurando um diploma de Rust com laço vermelho.';

function loadCourseCertificates() {
  try {
    const raw = window.localStorage.getItem(COURSE_CERTIFICATES_KEY);
    return raw ? JSON.parse(raw) : {};
  } catch (error) {
    console.error('Não foi possível ler os certificados do curso.', error);
    return {};
  }
}

function persistCourseCertificates(certificates) {
  try {
    window.localStorage.setItem(
      COURSE_CERTIFICATES_KEY,
      JSON.stringify(certificates),
    );
  } catch (error) {
    console.error('Não foi possível salvar o certificado do curso.', error);
  }
}

export default function CourseCertificate({
  courseId,
  courseName,
  title = 'Certificado de conclusão do curso',
}) {
  const inputId = useId();
  const course = getCourseConfig(courseId);
  const courseModules = getCourseModules(courseId);
  const displayCourseName = courseName ?? course?.name ?? 'Curso Básico de Rust';

  const [studentName, setStudentName] = useState('');
  const [completion, setCompletion] = useState(null);
  const [progress, setProgress] = useState(() => getCourseProgress(courseId));
  const [isGenerating, setIsGenerating] = useState(false);
  const [error, setError] = useState('');
  const [success, setSuccess] = useState(false);

  useEffect(() => {
    const refresh = () => {
      const certificates = loadCourseCertificates();
      const savedCompletion = certificates[courseId] ?? null;
      setCompletion(savedCompletion);
      setProgress(getCourseProgress(courseId));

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
  }, [courseId]);

  const hasModules = courseModules.length > 0;
  const unlocked = progress.allComplete || Boolean(completion);
  const percentage =
    progress.totalLessons > 0
      ? Math.round((progress.completedLessons / progress.totalLessons) * 100)
      : 0;

  const handleSubmit = async (event) => {
    event.preventDefault();

    if (!unlocked) {
      setError('Conclua todos os módulos do curso para liberar o certificado.');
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
      courseName: displayCourseName,
      completionDate,
    };

    try {
      const doc = await generateCourseCertificatePdf({
        studentName: normalizedName,
        courseName: displayCourseName,
        completionDate,
        modules: progress.modules,
        workloadHours: course?.workloadHours,
      });
      doc.save(buildCourseCertificateFileName(normalizedName, courseId));

      const certificates = loadCourseCertificates();
      certificates[courseId] = record;
      persistCourseCertificates(certificates);

      try {
        window.localStorage.setItem(STUDENT_NAME_KEY, normalizedName);
      } catch (storageError) {
        console.error('Não foi possível salvar o nome do aluno.', storageError);
      }

      setCompletion(record);
      setSuccess(true);
    } catch (generationError) {
      console.error('Falha ao gerar o certificado do curso.', generationError);
      setError(
        'Não foi possível gerar o PDF. Tente novamente ou use outro navegador.',
      );
    } finally {
      setIsGenerating(false);
    }
  };

  return (
    <div className={baseStyles.card}>
      <div className={baseStyles.header}>
        <div className={baseStyles.headerText}>
          <h3 className={baseStyles.title}>{title}</h3>
          <p className={baseStyles.subtitle}>
            {unlocked
              ? 'Informe seu nome completo para gerar o certificado do curso em PDF, com a carga horária e a ementa completa de cada módulo.'
              : 'O certificado do curso é liberado depois que todos os módulos forem publicados e concluídos.'}
          </p>
        </div>
        <img
          src={DIPLOMA_IMAGE}
          alt={DIPLOMA_ALT}
          className={baseStyles.illustration}
          width={700}
          height={560}
          loading="lazy"
          decoding="async"
        />
      </div>

      {!unlocked && hasModules && (
        <div className={baseStyles.locked}>
          <div className={baseStyles.lockHeader}>
            <span aria-hidden="true">🔒</span>
            <strong>
              {progress.allPublished
                ? 'Certificado bloqueado'
                : 'Curso em construção'}
            </strong>
          </div>

          <div className={baseStyles.progressRow}>
            <div
              className={baseStyles.track}
              role="progressbar"
              aria-valuemin={0}
              aria-valuemax={progress.totalLessons}
              aria-valuenow={progress.completedLessons}
              aria-label="Aulas concluídas no curso">
              <div
                className={baseStyles.fill}
                style={{width: `${percentage}%`}}
              />
            </div>
            <span className={baseStyles.count}>
              {progress.completedLessons}/{progress.totalLessons} aulas
              obrigatórias
            </span>
          </div>

          <p className={styles.progressMeta}>
            {progress.publishedCount}/{courseModules.length} módulos publicados
          </p>

          <ul className={styles.moduleList}>
            {progress.modules.map((module) => {
              const status = !module.published
                ? 'Em breve'
                : module.progress.isComplete
                  ? 'Concluído'
                  : `${module.progress.completedCount}/${module.progress.total} aulas`;
              const statusClass = !module.published
                ? styles.badgeComing
                : module.progress.isComplete
                  ? styles.badgeDone
                  : styles.badgeProgress;

              return (
                <li key={module.id} className={styles.moduleItem}>
                  <div className={styles.moduleHeader}>
                    <Link
                      to={`/docs/${module.path}`}
                      className={styles.moduleLink}>
                      {module.name}
                    </Link>
                    <span className={`${styles.badge} ${statusClass}`}>
                      {status}
                    </span>
                  </div>

                  <details className={styles.syllabus}>
                    <summary className={styles.syllabusSummary}>
                      Ver ementa
                    </summary>
                    <ul className={styles.syllabusList}>
                      {(module.syllabus ?? []).map((topic) => (
                        <li key={topic}>{topic}</li>
                      ))}
                      {module.lab && (
                        <li className={styles.lab}>
                          <em>Laboratório: {module.lab}</em>
                        </li>
                      )}
                    </ul>
                  </details>
                </li>
              );
            })}
          </ul>

          <p className={baseStyles.hint}>
            O certificado final será liberado quando todos os{' '}
            {courseModules.length} módulos forem publicados e concluídos. Os
            laboratórios são opcionais e não entram na contagem.
          </p>
        </div>
      )}

      {!hasModules && (
        <p className={baseStyles.hint}>
          Nenhum módulo configurado para este curso.
        </p>
      )}

      {completion && (
        <div className={baseStyles.completed}>
          <strong>Curso concluído</strong>
          <span>
            {completion.studentName} ·{' '}
            {formatCertificateDate(completion.completionDate)}
          </span>
        </div>
      )}

      <form className={baseStyles.form} onSubmit={handleSubmit}>
        <label className={baseStyles.label} htmlFor={inputId}>
          Nome completo
        </label>
        <input
          id={inputId}
          className={baseStyles.input}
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
          className={baseStyles.button}
          disabled={isGenerating || !unlocked}>
          {!unlocked
            ? 'Conclua todos os módulos para liberar'
            : isGenerating
              ? 'Gerando PDF...'
              : completion
                ? 'Baixar certificado novamente'
                : 'Concluir curso e baixar certificado'}
        </button>
      </form>

      {error && (
        <p className={baseStyles.error} role="alert">
          {error}
        </p>
      )}
      {success && (
        <p className={baseStyles.success} role="status">
          Certificado gerado! O download deve começar automaticamente.
        </p>
      )}

      <p className={baseStyles.note}>
        Seu nome, o progresso e a data de conclusão ficam salvos apenas neste
        navegador. Nenhum dado é enviado para servidores.
      </p>
    </div>
  );
}
