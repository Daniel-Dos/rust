import type {ReactNode} from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Layout from '@theme/Layout';
import Heading from '@theme/Heading';
import {
  IconGithub,
  IconGlobe,
  IconInstagram,
  IconLinkedin,
} from '@site/src/components/SocialIcons';
import styles from './sobre.module.css';

const blogUrl = 'https://daniel-dos.github.io/danieldias/';
const githubUrl = 'https://github.com/Daniel-Dos';
const linkedinUrl = 'https://www.linkedin.com/in/danieldiasds/';
const instagramUrl = 'https://www.instagram.com/letsrust.br/';
const codeRepo = 'https://github.com/Daniel-Dos/lets-rust-codigo';
const errataUrl = 'https://github.com/Daniel-Dos/rust/issues/new?template=errata.yml';

export default function Sobre(): ReactNode {
  return (
    <Layout
      title="Sobre o Let's Rust e Daniel Dias"
      description="Conheça o Let's Rust, curso gratuito de Rust em português, e Daniel Dias, engenheiro backend que trabalha com Java e Go e está aprendendo Rust.">
      <main className={styles.page}>
        <header className={clsx('container', styles.hero)}>
          <p className={styles.eyebrow}>Sobre</p>
          <Heading as="h1" className={styles.title}>
            Sobre o Let's Rust e sobre mim
          </Heading>
          <p className={styles.subtitle}>
            Quem faz o Let's Rust, por que o curso existe e por que você pode
            conferir cada aula rodando o código.
          </p>
        </header>

        <section
          className={clsx('container', styles.profile)}
          aria-labelledby="autor-titulo">
          <figure className={styles.photoFrame}>
            <img
              className={styles.photo}
              src={useBaseUrl('/img/daniel-dias.jpg')}
              alt="Foto de Daniel Dias, autor do Let's Rust"
              width={260}
              height={260}
              decoding="async"
            />
            <figcaption className={styles.photoCaption}>
              Daniel Dias, autor do Let's Rust
            </figcaption>
          </figure>
          <div className={styles.profileText}>
            <Heading as="h2" id="autor-titulo" className={styles.authorName}>
              Daniel Dias
            </Heading>
            <p>
              Engenheiro de software backend. No dia a dia trabalho com Java e
              Go no Itaú, e sou committer do Apache TomEE.
            </p>
            <div className={styles.honestBox}>
              <p>
                <strong>Sem atalhos:</strong> não trabalho com Rust
                profissionalmente. Estou aprendendo Rust e travo com frequência,
                inclusive nos tópicos básicos. O curso nasceu dessa dificuldade,
                não de uma posição de especialista.
              </p>
            </div>
            <p className={styles.secondaryLinks}>
              <Link href={linkedinUrl} className={styles.iconLink}>
                <IconLinkedin />
                LinkedIn
              </Link>
              <Link href={instagramUrl} className={styles.iconLink}>
                <IconInstagram />
                Instagram @letsrust.br
              </Link>
              <Link href={githubUrl} className={styles.iconLink}>
                <IconGithub />
                GitHub
              </Link>
            </p>
          </div>
        </section>

        <section className={clsx('container', styles.section)} aria-labelledby="origem-titulo">
          <Heading as="h2" id="origem-titulo" className={styles.sectionTitle}>
            Por que este curso existe
          </Heading>
          <p>
            Quando comecei a estudar Rust, quase todo o material que encontrava
            estava em inglês. Mesmo com boa vontade, não achava o caminho
            completo em português: direto ao ponto, com código comentado,
            laboratório em cada módulo e um projeto real do começo ao fim.
          </p>
          <p>
            O Let's Rust é o curso em português que eu queria ter encontrado.
            Ele começa pelos fundamentos, segue até concorrência, async, bancos
            de dados, mensageria, segurança e performance, e evolui um projeto
            condutor em cada trilha. Cada aula assume que você já programa e
            foca no que muda em Rust.
          </p>
        </section>

        <section className={clsx('container', styles.section)} aria-labelledby="feito-titulo">
          <Heading as="h2" id="feito-titulo" className={styles.sectionTitle}>
            Como ele foi feito
          </Heading>
          <p>
            O conteúdo foi construído com ajuda de IA e revisado por mim
            executando o código dos exemplos e dos laboratórios de cada módulo.
            Todo o código das lições está aberto no GitHub para clonar e
            conferir, e erros de conteúdo viram erratas públicas em issues.
          </p>
          <p>
            A verificação não vem de autoridade: vem de você poder rodar o
            código e ver o resultado. O histórico de commits e issues faz parte
            do material.
          </p>
          <p className={styles.inlineLinks}>
            <Link to="/transparencia">Ler a declaração completa de transparência</Link>
            {' · '}
            <Link href={codeRepo}>Ver o código no GitHub</Link>
            {' · '}
            <Link href={errataUrl}>Abrir uma errata</Link>
          </p>
        </section>

        <section className={clsx('container', styles.section)} aria-labelledby="mais-titulo">
          <Heading as="h2" id="mais-titulo" className={styles.sectionTitle}>
            O que mais eu faço
          </Heading>
          <div className={styles.cards}>
            <article className={styles.card}>
              <Heading as="h3" className={styles.cardTitle}>
                Crates publicadas
              </Heading>
              <p>
                Duas crates no crates.io:{' '}
                <Link href="https://crates.io/crates/faker-br">faker-br</Link> e{' '}
                <Link href="https://crates.io/crates/app-banner">app-banner</Link>.
              </p>
            </article>
            <article className={styles.card}>
              <Heading as="h3" className={styles.cardTitle}>
                Blog pessoal
              </Heading>
              <p>
                Escrevo sobre Rust, Java e Go em{' '}
                <Link href={blogUrl}>daniel-dos.github.io/danieldias</Link>.
              </p>
            </article>
            <article className={styles.card}>
              <Heading as="h3" className={styles.cardTitle}>
                Open source
              </Heading>
              <p>
                Contribuo em projetos da Apache e da Eclipse Foundation, incluindo{' '}
                <Link href="https://tomee.apache.org/">Apache TomEE</Link>,{' '}
                <Link href="https://jakarta.ee/specifications/mvc/">Jakarta MVC</Link> e{' '}
                <Link href="https://eclipse-ee4j.github.io/krazo/">Eclipse Krazo</Link>.
              </p>
            </article>
          </div>
        </section>

        <section className={clsx('container', styles.closing)} aria-labelledby="comecar-titulo">
          <Heading as="h2" id="comecar-titulo" className={styles.sectionTitle}>
            Vamos começar?
          </Heading>
          <p>
            Você não precisa saber tudo de Rust antes de começar. Se já programa
            em outra linguagem, pode seguir a trilha básica no seu ritmo, com
            laboratório e código aberto em cada módulo.
          </p>
          <div className={styles.buttons}>
            <Link
              className="button button--primary button--lg"
              to="/docs/rust-basic/rust-module-1/">
              Começar o curso
            </Link>
            <Link
              className="button button--outline button--primary button--lg"
              href={blogUrl}>
              <IconGlobe className={styles.buttonIcon} />
              Meu blog
            </Link>
            <Link
              className="button button--outline button--primary button--lg"
              href={githubUrl}>
              <IconGithub className={styles.buttonIcon} />
              GitHub
            </Link>
          </div>
        </section>
      </main>
    </Layout>
  );
}
