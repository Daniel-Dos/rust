import type {ReactNode} from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import Layout from '@theme/Layout';
import Heading from '@theme/Heading';
import styles from './extras.module.css';

type ExtraStatus = 'published' | 'progress' | 'planned';

type ExtraModule = {
  name: string;
  status: string;
  statusTone: ExtraStatus;
  meta: string;
  description: string;
  project?: string;
  prerequisite?: string;
  to?: string;
  cta?: string;
};

const extras: ExtraModule[] = [
  {
    name: 'IA em Rust com Rig',
    status: 'Em construção',
    statusTone: 'progress',
    meta: 'Aulas 01 e 02 publicadas · 8 aulas planejadas',
    description:
      'Construa o estante, um CLI local que responde perguntas sobre seus arquivos Markdown e PDF com fonte citada, usando Rig, Ollama e RAG.',
    project: 'estante',
    prerequisite: 'Trilha intermediária completa',
    to: '/docs/rust-extra/ia/estrutura',
    cta: 'Ver estrutura do módulo',
  },
  {
    name: 'Mock de entrevista',
    status: 'Planejado',
    statusTone: 'planned',
    meta: 'Ideia registrada',
    description:
      'Simulações de entrevista técnica em Rust, com perguntas, critérios de avaliação e devolutiva para o candidato.',
  },
  {
    name: 'WebAssembly',
    status: 'Planejado',
    statusTone: 'planned',
    meta: 'Ideia registrada',
    description:
      'Compilar Rust para o navegador e integrar com JavaScript, do primeiro módulo ao uso em produção.',
  },
];

const statusClass: Record<ExtraStatus, string> = {
  published: styles.statusPublished,
  progress: styles.statusProgress,
  planned: styles.statusPlanned,
};

function ExtraCard({
  name,
  status,
  statusTone,
  meta,
  description,
  project,
  prerequisite,
  to,
  cta,
}: ExtraModule) {
  return (
    <article className={styles.card}>
      <div className={styles.cardHeader}>
        <Heading as="h2" className={styles.cardName}>
          {to ? <Link to={to}>{name}</Link> : name}
        </Heading>
        <span className={clsx(styles.status, statusClass[statusTone])}>
          {status}
        </span>
      </div>
      <p className={styles.meta}>{meta}</p>
      <p className={styles.description}>{description}</p>
      {project && (
        <p className={styles.project}>
          <span className={styles.projectLabel}>Projeto condutor:</span>{' '}
          {project}
        </p>
      )}
      {prerequisite && (
        <p className={styles.project}>
          <span className={styles.projectLabel}>Pré-requisito:</span>{' '}
          {prerequisite}
        </p>
      )}
      {to ? (
        <Link className={styles.cardLink} to={to}>
          {cta ?? 'Ver módulo'}
        </Link>
      ) : (
        <span className={styles.soon}>Em breve</span>
      )}
    </article>
  );
}

export default function Extras(): ReactNode {
  return (
    <Layout
      title="Módulos extras do Let's Rust"
      description="Módulos extras do Let's Rust: conteúdo além das três trilhas, com estado real de cada módulo. O primeiro é IA em Rust com Rig.">
      <main className={styles.page}>
        <header className={clsx('container', styles.hero)}>
          <p className={styles.eyebrow}>Extras</p>
          <Heading as="h1" className={styles.title}>
            Módulos extras do Let's Rust
          </Heading>
          <p className={styles.subtitle}>
            Conteúdo além das três trilhas, para depois da trilha
            intermediária. Módulos extras são opcionais, não substituem as
            trilhas e cada um tem estrutura própria, projeto condutor e
            certificado de incentivo.
          </p>
        </header>

        <section
          className={clsx('container', styles.section)}
          aria-labelledby="extras-lista">
          <Heading as="h2" id="extras-lista" className={styles.sectionTitle}>
            Módulos extras
          </Heading>
          <p className={styles.sectionText}>
            O estado de cada módulo é o que está publicado hoje. Nada aqui é
            uma quarta trilha: as três trilhas continuam sendo o caminho
            principal.
          </p>
          <div className={styles.cards}>
            {extras.map((extra) => (
              <ExtraCard key={extra.name} {...extra} />
            ))}
          </div>
        </section>

        <section
          className={clsx('container', styles.section)}
          aria-labelledby="extras-como-funcionam">
          <Heading
            as="h2"
            id="extras-como-funcionam"
            className={styles.sectionTitle}>
            Como funcionam os extras
          </Heading>
          <div className={styles.notes}>
            <article className={styles.noteCard}>
              <Heading as="h3" className={styles.noteTitle}>
                Não é uma quarta trilha
              </Heading>
              <p className={styles.noteText}>
                Cada módulo extra é independente e aprofunda um tema que não
                cabe nas três trilhas. Ele pode ser feito depois da trilha
                intermediária ou da avançada.
              </p>
            </article>
            <article className={styles.noteCard}>
              <Heading as="h3" className={styles.noteTitle}>
                Pré-requisito honesto
              </Heading>
              <p className={styles.noteText}>
                IA em Rust com Rig pede a trilha intermediária completa. A
                trilha avançada ajuda, mas não é obrigatória para começar.
              </p>
            </article>
            <article className={styles.noteCard}>
              <Heading as="h3" className={styles.noteTitle}>
                Certificado de incentivo
              </Heading>
              <p className={styles.noteText}>
                Quando o módulo extra estiver completo, o aluno poderá gerar um
                certificado de incentivo, sem valor oficial, como nas demais
                trilhas.
              </p>
            </article>
          </div>
        </section>
      </main>
    </Layout>
  );
}
