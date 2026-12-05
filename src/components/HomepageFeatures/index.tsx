import type {ReactNode} from 'react';
import clsx from 'clsx';
import Heading from '@theme/Heading';
import styles from './styles.module.css';

type FeatureItem = {
  title: string;
  Svg: React.ComponentType<React.ComponentProps<'svg'>>;
  description: ReactNode;
};

const FeatureList: FeatureItem[] = [
  {
    title: 'Seguro',
    Svg: require('@site/static/img/ferris-happy.svg').default,
    description: (
      <>
        Ownership, borrowing e lifetimes eliminam classes inteiras de bugs —
        como use-after-free e data races — já em tempo de compilação, sem
        coletor de lixo.
      </>
    ),
  },
  {
    title: 'Rápido',
    Svg: require('@site/static/img/ferris-gesture.svg').default,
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
    Svg: require('@site/static/img/ferris.svg').default,
    description: (
      <>
        Concorrência sem medo: o compilador impede data races. Com threads,
        canais e async/await, você aproveita o hardware moderno com segurança.
      </>
    ),
  },
];

function Feature({title, Svg, description}: FeatureItem) {
  return (
    <div className={clsx('col col--4')}>
      <div className="text--center">
        <Svg className={styles.featureSvg} role="img" />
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
