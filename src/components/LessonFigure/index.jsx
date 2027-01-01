import React from 'react';

import styles from './styles.module.css';

// Versões web em static/img/ferris/web/.
const IMAGES = {
  axum: {
    src: require('@site/static/img/ferris/web/ferris-web-axum.webp').default,
    width: 1344,
    height: 756,
  },
  cargo: {
    src: require('@site/static/img/ferris/web/ferris-cargo.webp').default,
    width: 694,
    height: 453,
  },
  corrida: {
    src: require('@site/static/img/ferris/web/ferris-corrida.webp').default,
    width: 641,
    height: 380,
  },
  embarcado: {
    src: require('@site/static/img/ia/web/embarcado.webp').default,
    width: 1248,
    height: 832,
  },
  erros: {
    src: require('@site/static/img/ferris/web/ferris-erros-optional.webp')
      .default,
    width: 667,
    height: 422,
  },
  estante: {
    src: require('@site/static/img/ia/web/estante.webp').default,
    width: 1248,
    height: 832,
  },
  ia: {
    src: require('@site/static/img/ia/web/ia.webp').default,
    width: 1248,
    height: 832,
  },
  lab: {
    src: require('@site/static/img/ferris/web/ferris-lab.webp').default,
    width: 627,
    height: 405,
  },
  lifetimes: {
    src: require('@site/static/img/ferris/web/ferris-lifetimes.webp').default,
    width: 657,
    height: 400,
  },
  match: {
    src: require('@site/static/img/ferris/web/ferris-match.webp').default,
    width: 676,
    height: 430,
  },
  mcp: {
    src: require('@site/static/img/ia/web/mcp.webp').default,
    width: 1248,
    height: 832,
  },
  owner: {
    src: require('@site/static/img/ferris/web/ferris-owner.webp').default,
    width: 662,
    height: 405,
  },
  'quadro-negro': {
    src: require('@site/static/img/ferris/web/ferris-quadro-negro.webp').default,
    width: 649,
    height: 402,
  },
  rag: {
    src: require('@site/static/img/ia/web/rag.webp').default,
    width: 1248,
    height: 832,
  },
  rapido: {
    src: require('@site/static/img/ferris/web/ferris-rapido.webp').default,
    width: 645,
    height: 397,
  },
  seguranca: {
    src: require('@site/static/img/ferris/web/ferris-seguranca.webp').default,
    width: 655,
    height: 370,
  },
};

const SIZE_CLASSES = {
  full: styles.full,
  medium: styles.medium,
  small: styles.small,
};

export default function LessonFigure({
  name,
  alt,
  caption,
  size = 'medium',
  align = 'center',
}) {
  const image = IMAGES[name];

  if (!image) {
    console.warn(`LessonFigure: imagem "${name}" não encontrada.`);
    return null;
  }

  if (!alt) {
    console.warn(`LessonFigure: a imagem "${name}" está sem alt.`);
  }

  const alignClass =
    align === 'right'
      ? styles.floatRight
      : align === 'left'
        ? styles.floatLeft
        : '';

  return (
    <figure
      className={`${styles.figure} ${
        SIZE_CLASSES[size] ?? styles.medium
      } ${alignClass}`}>
      <img
        src={image.src}
        alt={alt ?? ''}
        className={styles.image}
        width={image.width}
        height={image.height}
        loading="lazy"
        decoding="async"
      />
      {caption && <figcaption className={styles.caption}>{caption}</figcaption>}
    </figure>
  );
}
