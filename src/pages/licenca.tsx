import type {ReactNode} from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Layout from '@theme/Layout';
import Heading from '@theme/Heading';
import styles from './licenca.module.css';

const repoUrl = 'https://github.com/Daniel-Dos/rust';

export default function Licenca(): ReactNode {
  return (
    <Layout
      title="Licença do Let's Rust"
      description="Licenças do Let's Rust: código-fonte sob MIT e conteúdo didático sob CC BY-SA 4.0, com links para os textos oficiais.">
      <main className={styles.page}>
        <header className={clsx('container', styles.hero)}>
          <p className={styles.eyebrow}>Licença</p>
          <Heading as="h1" className={styles.title}>
            Licença do Let's Rust
          </Heading>
          <p className={styles.subtitle}>
            O repositório usa licença dupla: uma para o código-fonte e outra
            para o conteúdo didático. As duas permitem compartilhar e adaptar,
            com condições diferentes.
          </p>
        </header>

        <section
          className={clsx('container', styles.licenseGrid)}
          aria-label="Tipos de licença do projeto">
          <article className={styles.card}>
            <Link
              href="https://opensource.org/license/mit"
              className={styles.mitBadge}
              aria-label="Licença MIT">
              MIT
            </Link>
            <Heading as="h2" className={styles.cardTitle}>
              Código-fonte: MIT
            </Heading>
            <p>
              Vale para exemplos em Rust, laboratórios, scripts, componentes do
              site e arquivos de configuração. Você pode usar, copiar, modificar
              e redistribuir, inclusive comercialmente, mantendo o aviso de
              copyright e a permissão.
            </p>
            <p className={styles.links}>
              <Link href={`${repoUrl}/blob/main/LICENSE`}>Texto da licença no GitHub</Link>
              {' · '}
              <Link href="https://opensource.org/license/mit">Texto oficial da MIT</Link>
            </p>
          </article>

          <article className={styles.card}>
            <Link
              href="https://creativecommons.org/licenses/by-sa/4.0/"
              className={styles.ccBadge}
              aria-label="Licença CC BY-SA 4.0">
              <img
                src={useBaseUrl('/img/cc-by-sa-4.0.png')}
                alt="CC BY-SA 4.0"
                width={88}
                height={31}
              />
            </Link>
            <Heading as="h2" className={styles.cardTitle}>
              Conteúdo didático: CC BY-SA 4.0
            </Heading>
            <p>
              Vale para os textos das aulas em <code>docs/</code>, enunciados de
              exercícios e laboratórios, ementas, imagens e materiais do site.
              Você pode compartilhar e adaptar, inclusive comercialmente, desde
              que dê atribuição ao Let's Rust e a Daniel Dias, indique alterações
              e distribua a versão adaptada sob a mesma licença.
            </p>
            <p className={styles.links}>
              <Link href={`${repoUrl}/blob/main/LICENSE-CONTENT.md`}>
                Escopo da licença de conteúdo no GitHub
              </Link>
              {' · '}
              <Link href="https://creativecommons.org/licenses/by-sa/4.0/">
                Resumo oficial da CC BY-SA 4.0
              </Link>
              {' · '}
              <Link href="https://creativecommons.org/licenses/by-sa/4.0/legalcode">
                Texto legal completo
              </Link>
            </p>
          </article>
        </section>

        <section className={clsx('container', styles.closing)}>
          <Heading as="h2" className={styles.sectionTitle}>
            Por que duas licenças?
          </Heading>
          <p>
            Código e conteúdo didático têm necessidades diferentes. A MIT é
            simples e permite reutilizar os exemplos em qualquer projeto. A CC
            BY-SA 4.0 garante que aulas, exercícios e ilustrações continuem
            abertos e possam ser traduzidos ou melhorados, desde que com crédito
            e sob a mesma licença.
          </p>
        </section>
      </main>
    </Layout>
  );
}
