import type {ReactNode} from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Heading from '@theme/Heading';
import styles from './styles.module.css';

type Track = {
  name: string;
  modules: string;
  status: string;
  statusTone: 'complete' | 'progress';
  description: string;
  project: string;
  to: string;
};

const tracks: Track[] = [
  {
    name: 'Básica',
    modules: '10 módulos',
    status: 'Completa',
    statusTone: 'complete',
    description:
      'Fundamentos, ownership e borrowing, lifetimes, traits, erros, iteradores, Cargo, testes e uma API web com axum.',
    project: 'catalogo-api',
    to: '/docs/rust-basic/estrutura',
  },
  {
    name: 'Intermediária',
    modules: '10 módulos',
    status: 'Completa',
    statusTone: 'complete',
    description:
      'Threads e sincronização, async e Tokio avançados, macros, Postgres com sqlx, arquitetura e serde, mensageria com RabbitMQ e SQS, segurança, performance e profiling, cache com Redis e resiliência, testes e entrega contínua.',
    project: 'evolução do catalogo-api',
    to: '/docs/rust-middle/estrutura',
  },
  {
    name: 'Avançada',
    modules: '10 módulos',
    status: 'Completa',
    statusTone: 'complete',
    description:
      'Arquitetura e APIs, concorrência e lock-free, async com runtime próprio, protocolo binário, WAL e LSM, unsafe/FFI/mmap, performance, sistemas distribuídos com Raft em TCP e observabilidade/operação. Os 10 módulos estão publicados e o projeto final opcional integra tudo no armazém.',
    project: 'armazem (com projeto final opcional)',
    to: '/docs/rust-advanced/estrutura',
  },
];

function TrackCard({name, modules, status, statusTone, description, project, to}: Track) {
  return (
    <article className={styles.trackCard}>
      <div className={styles.trackHeader}>
        <Heading as="h3" className={styles.trackName}>
          <Link to={to}>{name}</Link>
        </Heading>
        <span
          className={clsx(
            styles.status,
            statusTone === 'complete' ? styles.statusComplete : styles.statusProgress,
          )}>
          {status}
        </span>
      </div>
      <p className={styles.trackMeta}>{modules}</p>
      <p className={styles.trackDescription}>{description}</p>
      <p className={styles.trackProject}>
        <span className={styles.trackProjectLabel}>Projeto condutor:</span> {project}
      </p>
      <Link className={styles.trackLink} to={to}>
        Ver estrutura da trilha
      </Link>
    </article>
  );
}

export default function CourseShowcase(): ReactNode {
  const codeRepo = 'https://github.com/Daniel-Dos/lets-rust-codigo';
  const ciWorkflow = `${codeRepo}/actions/workflows/ci.yml`;
  const ciBadge = `${ciWorkflow}/badge.svg`;

  return (
    <section className={styles.showcase} aria-labelledby="inicio-trilhas">
      <div className={clsx('container', styles.hero)}>
        <div className={styles.heroText}>
          <p className={styles.eyebrow}>Gratuito · Sem cadastro · Código aberto</p>
          <Heading as="h1" className={styles.title}>
            Let's Rust
          </Heading>
          <p className={styles.subtitle}>
            Curso gratuito de Rust em português, do básico ao avançado
          </p>
          <p className={styles.lead}>
            Para quem já programa em Java, Go, Python, C# ou JavaScript e quer
            aprender Rust construindo projetos reais. Cada trilha assume a
            anterior, e todo o código das lições está aberto no GitHub para
            clonar e rodar antes de confiar no conteúdo. As três trilhas estão
            completas, com os 10 módulos da trilha avançada publicados.
          </p>
          <div className={styles.buttons}>
            <Link
              className="button button--primary button--lg"
              to="/docs/rust-basic/rust-module-1/">
              Começar agora
            </Link>
            <Link
              className="button button--outline button--primary button--lg"
              href={codeRepo}>
              Ver o código no GitHub
            </Link>
          </div>
        </div>
        <img
          className={styles.heroFerris}
          src={useBaseUrl('/img/ferris-happy.svg')}
          alt="Ferris, o mascote do Rust"
          width={260}
          height={260}
          decoding="async"
        />
      </div>

      <div className={clsx('container', styles.tracksSection)}>
        <Heading as="h2" id="inicio-trilhas" className={styles.sectionTitle}>
          Três trilhas para ir do básico ao avançado
        </Heading>
        <div className={styles.tracksGrid}>
          {tracks.map((track) => (
            <TrackCard key={track.name} {...track} />
          ))}
        </div>
        <p className={styles.origin}>
          <strong>Por que este curso existe:</strong> o autor trabalha com Java
          e Go no dia a dia e trava em Rust com frequência, até nos tópicos
          básicos. Quase todo o material que encontrava estava em inglês. Este
          curso é o que ele queria ter encontrado.{' '}
          <Link to="/sobre">Conheça o autor e a história do curso</Link>.
        </p>
      </div>

      <aside
        className={clsx('container', styles.extrasBand)}
        aria-label="Módulos extras">
        <div className={styles.extrasText}>
          <p className={styles.extrasLabel}>Módulos extras</p>
          <p className={styles.extrasTitle}>IA em Rust com Rig</p>
          <p className={styles.extrasDescription}>
            Depois das três trilhas, módulos extras opcionais. O primeiro é o
            IA em Rust com Rig, com as aulas 01 e 02 publicadas.
          </p>
        </div>
        <Link
          className="button button--outline button--primary"
          to="/extras">
          Ver módulos extras
        </Link>
      </aside>

      <div className={clsx('container', styles.strip)}>
        <div className={styles.stripItem}>
          <strong>Certificados</strong>
          <p>
            Certificado por módulo e consolidado ao final de cada trilha, como
            incentivo para concluir. Sem valor oficial.
          </p>
        </div>
        <div className={styles.stripItem}>
          <strong>Transparência</strong>
          <p>
            O conteúdo foi construído com ajuda de IA e revisado rodando o
            código de cada módulo.{' '}
            <Link to="/transparencia">Como este curso foi feito</Link>
          </p>
        </div>
        <div className={styles.stripItem}>
          <strong>Código testado em CI</strong>
          <p>
            Exemplos e laboratórios compilam e passam nos testes a cada
            alteração.{' '}
            <Link href={ciWorkflow}>Ver workflow</Link>
          </p>
          <Link href={ciWorkflow} className={styles.ciBadge}>
            <img
              src={ciBadge}
              alt="Status da CI do repositório de códigos"
              loading="lazy"
              decoding="async"
            />
          </Link>
        </div>
      </div>
    </section>
  );
}
