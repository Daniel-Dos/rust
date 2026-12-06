import type {ReactNode} from 'react';
import clsx from 'clsx';
import Heading from '@theme/Heading';
import styles from './styles.module.css';

type FeatureItem = {
  title: string;
  image: string;
  alt: string;
  width: number;
  height: number;
  description: ReactNode;
};

const FeatureList: FeatureItem[] = [
  {
    title: 'Seguro',
    image: require('@site/static/img/ferris/web/ferris-seguranca.webp').default,
    alt: 'Ferris segurando um escudo contra null pointers e segfaults.',
    width: 655,
    height: 370,
    description: (
      <>
        Ownership, borrowing e lifetimes eliminam categorias inteiras de bugs,
        como use-after-free e data races, em tempo de compilação e sem coletor
        de lixo.
      </>
    ),
  },
  {
    title: 'Rápido',
    image: require('@site/static/img/ferris/web/ferris-rapido.webp').default,
    alt: 'Ferris correndo dentro de um túnel com o rótulo 0-Cost.',
    width: 645,
    height: 397,
    description: (
      <>
        Compila diretamente para código de máquina e entrega performance
        comparável a C e C++, com inicialização quase instantânea e uso
        previsível de memória.
      </>
    ),
  },
  {
    title: 'Concorrente',
    image: require('@site/static/img/ferris/web/ferris-corrida.webp').default,
    alt: 'Quatro caranguejos Ferris correndo em raias numeradas, representando threads e concorrência.',
    width: 641,
    height: 380,
    description: (
      <>
        Concorrência sem medo: o compilador impede data races. Com threads,
        canais e async/await, você aproveita o hardware moderno com segurança.
      </>
    ),
  },
];

function Feature({title, image, alt, width, height, description}: FeatureItem) {
  return (
    <div className={clsx('col col--4')}>
      <div className="text--center">
        <img
          src={image}
          alt={alt}
          className={styles.featureImage}
          width={width}
          height={height}
          loading="lazy"
          decoding="async"
        />
      </div>
      <div className="text--center padding-horiz--md">
        <Heading as="h3">{title}</Heading>
        <p>{description}</p>
      </div>
    </div>
  );
}

export default function HomepageFeatures(): ReactNode {
  return (
    <section className={styles.features}>
      <div className="container">
        <div className="row">
          {FeatureList.map((props, idx) => (
            <Feature key={idx} {...props} />
          ))}
        </div>
      </div>
    </section>
  );
}
