import React, {useId} from 'react';

import styles from './styles.module.css';

// Diagrama do pipeline de iteradores para o Módulo 07.
// SVG estático, acessível e adaptado aos temas claro e escuro.

const DESCRIPTION =
  'A coleção origina um iterador; filter e map são adaptadores lazy e não executam nada; collect percorre o pipeline e produz um novo Vec, executando as etapas uma vez por item.';

function Box({x, y, width, height, children, tone, center}) {
  return (
    <g>
      <rect
        x={x}
        y={y}
        width={width}
        height={height}
        rx="6"
        className={`${styles.box} ${tone ? styles[tone] : ''}`}
      />
      <text
        x={center ? x + width / 2 : x + 12}
        y={y + height / 2 + 1}
        textAnchor={center ? 'middle' : 'start'}
        className={styles.value}>
        {children}
      </text>
    </g>
  );
}

function Arrow({from, to, markerId}) {
  return (
    <line
      x1={from[0]}
      y1={from[1]}
      x2={to[0]}
      y2={to[1]}
      className={styles.arrow}
      markerEnd={`url(#${markerId})`}
    />
  );
}

export default function IteratorPipelineDiagram({
  caption,
  alt,
  size = 'medium',
  align = 'center',
}) {
  const uid = useId().replace(/:/g, '');
  const titleId = `iterator-pipeline-title-${uid}`;
  const descId = `iterator-pipeline-desc-${uid}`;
  const markerId = `iterator-pipeline-arrow-${uid}`;

  if (!caption) {
    console.warn('IteratorPipelineDiagram: o diagrama está sem caption.');
  }

  const description = alt ?? DESCRIPTION;
  const alignClass =
    align === 'right'
      ? styles.floatRight
      : align === 'left'
        ? styles.floatLeft
        : '';

  return (
    <figure
      className={`${styles.figure} ${
        size === 'full' ? styles.full : size === 'small' ? styles.small : styles.medium
      } ${alignClass}`}>
      <svg
        viewBox="0 0 680 270"
        className={styles.svg}
        role="img"
        aria-labelledby={`${titleId} ${descId}`}>
        <title id={titleId}>
          {caption ?? 'Pipeline de iteradores'}
        </title>
        <desc id={descId}>{description}</desc>
        <defs>
          <marker
            id={markerId}
            viewBox="0 0 10 10"
            refX="9"
            refY="5"
            markerWidth="7"
            markerHeight="7"
            orient="auto-start-reverse">
            <path d="M 0 0 L 10 5 L 0 10 z" className={styles.arrowHead} />
          </marker>
        </defs>

        <text x={20} y={32} className={styles.value}>
          o pipeline
        </text>

        <Box x={20} y={70} width={100} height={44} center>
          numeros
        </Box>
        <Arrow from={[122, 92]} to={[148, 92]} markerId={markerId} />

        <Box x={152} y={70} width={96} height={44} tone="accent" center>
          iter()
        </Box>
        <Arrow from={[250, 92]} to={[276, 92]} markerId={markerId} />

        <Box x={280} y={70} width={120} height={44} tone="accent" center>
          filter(pares)
        </Box>
        <Arrow from={[402, 92]} to={[428, 92]} markerId={markerId} />

        <Box x={432} y={70} width={110} height={44} tone="accent" center>
          map(x10)
        </Box>
        <Arrow from={[544, 92]} to={[570, 92]} markerId={markerId} />

        <Box x={574} y={70} width={86} height={44} tone="ok" center>
          collect()
        </Box>

        <rect
          x={146}
          y={140}
          width={402}
          height={44}
          rx="10"
          className={styles.lazyPanel}
        />
        <text x={162} y={160} className={styles.note}>
          lazy: nada executa até o consumo
        </text>
        <text x={162} y={176} className={styles.mutedText}>
          filter e map só montam o pipeline
        </text>

        <text x={574} y={160} className={styles.note}>
          consome
        </text>
        <text x={574} y={176} className={styles.mutedText}>
          produz Vec
        </text>

        <text x={20} y={232} className={styles.mutedText}>
          Cada item percorre as etapas uma vez, sem Vec intermediário.
        </text>
      </svg>
      {caption && <figcaption className={styles.caption}>{caption}</figcaption>}
    </figure>
  );
}
