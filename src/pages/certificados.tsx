import type {ReactNode} from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Layout from '@theme/Layout';
import Heading from '@theme/Heading';
import styles from './certificados.module.css';

const previews = [
  {
    src: '/img/certificados/certificado-curso.webp',
    alt: 'Capa de exemplo do certificado de curso do Let\'s Rust, com o nome Nome do Estudante, o Curso Básico de Rust, carga horária de 40 horas, data de conclusão e a rubrica de Daniel Dias.',
    caption: 'Capa do certificado de curso',
  },
  {
    src: '/img/certificados/certificado-modulo.webp',
    alt: 'Capa de exemplo do certificado de módulo do Let\'s Rust, com o nome Nome do Estudante, o Módulo 01 do Curso Básico de Rust, carga horária de 4 horas, data de conclusão e a rubrica de Daniel Dias.',
    caption: 'Capa do certificado de módulo',
  },
  {
    src: '/img/certificados/certificado-ementa.webp',
    alt: 'Página de conteúdo programático do certificado de curso, com os módulos, a carga horária de cada um, a ementa e o laboratório.',
    caption: 'Página de conteúdo programático',
  },
  {
    src: '/img/certificados/certificado-sobre.webp',
    alt: 'Página sobre o certificado, com informações de curso livre, carga horária estimada, emissão local, privacidade e contato.',
    caption: 'Página sobre o certificado',
  },
];

export default function Certificados(): ReactNode {
  const baseUrl = useBaseUrl('/');

  return (
    <Layout
      title="Certificados do Let's Rust"
      description="Como funcionam os certificados do Let's Rust: campos incluídos, carga horária estimada, natureza de curso livre, emissão local, privacidade e uso do certificado.">
      <main className={styles.page}>
        <header className={clsx('container', styles.hero)}>
          <p className={styles.eyebrow}>Certificados</p>
          <Heading as="h1" className={styles.title}>
            Certificados do Let's Rust
          </Heading>
          <p className={styles.subtitle}>
            Os certificados de módulo e de curso são gerados pelo próprio
            estudante, direto no navegador, depois de concluir as aulas
            obrigatórias. Cada PDF reúne os dados do curso, a carga horária
            estimada e a ementa estudada.
          </p>
        </header>

        <section
          className={clsx('container', styles.previewSection)}
          aria-labelledby="formato-titulo">
          <Heading as="h2" id="formato-titulo" className={styles.sectionTitle}>
            Formato do certificado
          </Heading>
          <p className={styles.sectionText}>
            Os exemplos abaixo usam o nome fictício “Nome do Estudante”. O PDF
            emitido traz o seu nome, a data da sua conclusão e as páginas
            correspondentes ao curso ou ao módulo concluído.
          </p>
          <div className={styles.gallery}>
            {previews.map((preview) => (
              <figure key={preview.src} className={styles.figure}>
                <img
                  src={`${baseUrl}${preview.src.replace(/^\//, '')}`}
                  alt={preview.alt}
                  width={1200}
                  height={849}
                  loading="lazy"
                  decoding="async"
                />
                <figcaption>{preview.caption}</figcaption>
              </figure>
            ))}
          </div>
        </section>

        <section
          className={clsx('container', styles.grid)}
          aria-label="Informações sobre os certificados">
          <article className={styles.card}>
            <Heading as="h2" className={styles.cardTitle}>
              O que o certificado traz
            </Heading>
            <ul className={styles.list}>
              <li>Nome completo informado pelo estudante.</li>
              <li>Nome do curso e, no certificado de módulo, o módulo concluído.</li>
              <li>Carga horária estimada do módulo ou do curso.</li>
              <li>Ementa e laboratório do módulo ou de todos os módulos do curso.</li>
              <li>Data de conclusão e identificação do responsável pelo Let's Rust.</li>
            </ul>
          </article>

          <article className={styles.card}>
            <Heading as="h2" className={styles.cardTitle}>
              Carga horária estimada
            </Heading>
            <p>
              Cada módulo tem 4 horas estimadas de estudo, considerando a
              leitura das aulas, os exemplos, os exercícios e o laboratório. O
              Curso Básico de Rust soma 40 horas e o Curso Intermediário de
              Rust soma 32 horas.
            </p>
            <p>
              É uma estimativa de dedicação, não uma carga horária regulada. O
              aproveitamento para horas complementares, progressão funcional ou
              outros fins depende da instituição ou do órgão destinatário.
            </p>
          </article>

          <article className={styles.card}>
            <Heading as="h2" className={styles.cardTitle}>
              Curso livre
            </Heading>
            <p>
              O Let's Rust oferece cursos livres de formação inicial e
              continuada em programação. Os certificados não correspondem a
              curso técnico, de graduação ou de pós-graduação e não são
              reconhecidos pelo Ministério da Educação (MEC).
            </p>
            <p>
              Isso não impede o uso do certificado como comprovante de estudo.
              Antes de apresentá-lo a uma instituição, empresa ou concurso,
              confirme as regras de aceite do destinatário.
            </p>
          </article>

          <article className={styles.card}>
            <Heading as="h2" className={styles.cardTitle}>
              Emissão e privacidade
            </Heading>
            <p>
              O PDF é montado no navegador com os dados informados na hora e o
              progresso salvo no <code>localStorage</code>. O Let's Rust não
              recebe o nome nem o progresso e não mantém registro central dos
              certificados emitidos.
            </p>
            <p>
              Para corrigir o nome ou gerar uma nova via, basta preencher o nome
              correto e gerar o PDF novamente. O certificado anterior não fica
              arquivado no site.
            </p>
          </article>

          <article className={styles.card}>
            <Heading as="h2" className={styles.cardTitle}>
              Onde gerar
            </Heading>
            <ul className={styles.list}>
              <li>
                <Link to="/docs/rust-basic/certificado">
                  Certificado do Curso Básico de Rust
                </Link>
              </li>
              <li>
                <Link to="/docs/rust-middle/certificado">
                  Certificado do Curso Intermediário de Rust
                </Link>
              </li>
            </ul>
            <p>
              Os certificados de módulo ficam nas páginas de conclusão de cada
              módulo. Para dúvidas ou correções, abra uma issue no{' '}
              <Link href="https://github.com/Daniel-Dos/rust/issues/new?template=errata.yml">
                repositório do curso
              </Link>
              .
            </p>
          </article>
        </section>
      </main>
    </Layout>
  );
}
