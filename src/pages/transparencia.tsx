import type {ReactNode} from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import Layout from '@theme/Layout';
import Heading from '@theme/Heading';
import styles from './transparencia.module.css';

const codeRepo = 'https://github.com/Daniel-Dos/lets-rust-codigo';
const ciWorkflow = `${codeRepo}/actions/workflows/ci.yml`;
const ciBadge = `${ciWorkflow}/badge.svg`;
const issueTemplate = 'https://github.com/Daniel-Dos/rust/issues/new?template=errata.yml';

export default function Transparencia(): ReactNode {
  return (
    <Layout
      title="Como este curso foi feito"
      description="Transparência do Let's Rust: conteúdo construído com ajuda de IA, código revisado rodando exemplos e laboratórios, CI pública e erratas registradas no GitHub.">
      <main className={styles.page}>
        <header className={clsx('container', styles.hero)}>
          <p className={styles.eyebrow}>Transparência</p>
          <Heading as="h1" className={styles.title}>
            Como este curso foi feito
          </Heading>
          <p className={styles.subtitle}>
            O conteúdo foi construído com ajuda de IA e revisado pelo autor
            executando o código de cada módulo. A verificação não vem de
            autoridade: vem do código aberto, da CI e das erratas públicas.
          </p>
        </header>

        <section className={clsx('container', styles.cards)} aria-label="Princípios de construção do curso">
          <article className={styles.card}>
            <Heading as="h2" className={styles.cardTitle}>
              IA na construção
            </Heading>
            <p>
              As aulas, exemplos e laboratórios foram escritos com apoio de IA.
              Não escondo isso: é parte do que torna possível cobrir tópicos que
              costumam ficar de fora de cursos em português, de internals de
              async a concorrência lock-free.
            </p>
            <p>
              O curso nasceu da prática do autor, que trabalha com Java e Go no
              dia a dia e continua aprendendo Rust, travando inclusive em
              tópicos básicos. Quase todo o material que encontrava estava em
              inglês; este é o curso que ele queria ter encontrado.{' '}
              <Link to="/sobre">Conheça o autor e a história do curso</Link>.
            </p>
          </article>

          <article className={styles.card}>
            <Heading as="h2" className={styles.cardTitle}>
              Revisão rodando o código
            </Heading>
            <p>
              Cada módulo foi revisado executando os exemplos e os laboratórios.
              Quando um trecho não compila, não roda ou diverge do texto, ele é
              corrigido antes de a aula ficar publicada. O código de todas as
              lições está aberto para você clonar e conferir.
            </p>
            <p>
              Para o aluno, isso significa que a profundidade do conteúdo vem de
              verificabilidade, não de confiança cega. Se algo estiver errado,
              você pode provar com um comando e abrir uma errata.
            </p>
          </article>

          <article className={styles.card}>
            <Heading as="h2" className={styles.cardTitle}>
              Erro vira errata pública
            </Heading>
            <p>
              Erros de conteúdo são reportados como issues no repositório do
              site, com trilha, módulo, aula, o que está errado e o que seria o
              certo. As correções ficam registradas no histórico público, sem
              apagar o erro em silêncio.
            </p>
            <p>
              Dúvidas recorrentes viram melhoria da aula, não só resposta
              pontual. O histórico de issues e commits é parte do material.
            </p>
          </article>
        </section>

        <section className={clsx('container', styles.ciSection)} aria-labelledby="ci-titulo">
          <div className={styles.ciText}>
            <Heading as="h2" id="ci-titulo" className={styles.sectionTitle}>
              Código testado em CI
            </Heading>
            <p>
              O repositório{' '}
              <a href={codeRepo}>lets-rust-codigo</a> compila e testa os
              exemplos e laboratórios a cada push, em pull requests e também
              semanalmente, para pegar quebras com versões novas do Rust. Se
              algum exemplo parar de compilar, a CI quebra em público e vira
              correção prioritária.
            </p>
            <p>
              Para rodar tudo localmente, clone o repositório e execute o script
              de validação:
            </p>
            <pre className={styles.codeBlock}>
              <code>{`git clone https://github.com/Daniel-Dos/lets-rust-codigo
cd lets-rust-codigo
./scripts/validar.sh`}</code>
            </pre>
            <p className={styles.ciLinks}>
              <Link href={ciWorkflow}>Ver o workflow de CI</Link>
              {' · '}
              <Link href={`${codeRepo}/blob/main/README.md`}>README do repositório</Link>
            </p>
          </div>
          <Link href={ciWorkflow} className={styles.ciBadge}>
            <img
              src={ciBadge}
              alt="Status da CI do repositório lets-rust-codigo"
              loading="lazy"
              decoding="async"
            />
          </Link>
        </section>

        <section className={clsx('container', styles.closing)} aria-labelledby="fechamento-titulo">
          <Heading as="h2" id="fechamento-titulo" className={styles.sectionTitle}>
            Não confie na minha palavra. Clone, rode e confira.
          </Heading>
          <p>
            Encontrou um erro em uma aula, exemplo ou laboratório? Abra uma
            errata e ajude a melhorar o curso para quem vem depois.
          </p>
          <div className={styles.buttons}>
            <Link className="button button--primary button--lg" href={codeRepo}>
              Ver o código no GitHub
            </Link>
            <Link
              className="button button--outline button--primary button--lg"
              href={issueTemplate}>
              Abrir uma errata
            </Link>
          </div>
        </section>
      </main>
    </Layout>
  );
}
