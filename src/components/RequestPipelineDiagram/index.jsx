import React, {useId} from 'react';

import styles from './styles.module.css';

// Diagramas do caminho de uma requisição HTTP no Módulo 10.
// SVG estático, acessível e adaptado aos temas claro e escuro.

const DESCRIPTIONS = {
  flow:
    'A requisição passa pelo middleware, pelos extractors, pelo handler, pelo service e pelo repositório antes de virar resposta HTTP.',
  layers:
    'Quatro camadas empilhadas: axum e tower no transporte HTTP, o domínio com validação, o banco com sqlx e migrations, e a observabilidade com tracing, métricas e health checks.',
};

function Box({x, y, width, height, children, tone, center, small}) {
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
        className={small ? styles.smallValue : styles.value}>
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

function FlowDiagram({markerId}) {
  const boxes = [
    {x: 16, label: 'requisição', tone: 'request'},
    {x: 120, label: 'middleware', tone: 'accent'},
    {x: 224, label: 'extractor', tone: 'accent'},
    {x: 328, label: 'handler', tone: 'accent'},
    {x: 432, label: 'service', tone: 'accent'},
    {x: 536, label: 'repositório', tone: 'accent'},
    {x: 640, label: 'resposta', tone: 'ok'},
  ];

  return (
    <>
      <text x={16} y={32} className={styles.value}>
        o caminho de uma requisição
      </text>

      {boxes.map((box, index) => (
        <React.Fragment key={box.label}>
          <Box
            x={box.x}
            y={70}
            width={92}
            height={46}
            tone={box.tone}
            center
            small>
            {box.label}
          </Box>
          {index < boxes.length - 1 && (
            <Arrow
              from={[box.x + 94, 93]}
              to={[boxes[index + 1].x - 2, 93]}
              markerId={markerId}
            />
          )}
        </React.Fragment>
      ))}

      <rect
        x={120}
        y={142}
        width={300}
        height={52}
        rx="10"
        className={styles.notePanel}
      />
      <text x={134} y={162} className={styles.note}>
        middleware: trace, request id, métricas
      </text>
      <text x={134} y={180} className={styles.mutedText}>
        extractor: path, query, body e estado
      </text>

      <rect
        x={432}
        y={142}
        width={300}
        height={52}
        rx="10"
        className={styles.notePanel}
      />
      <text x={446} y={162} className={styles.note}>
        handler: valida e monta a resposta
      </text>
      <text x={446} y={180} className={styles.mutedText}>
        service e repositório: regra e persistência
      </text>

      <text x={16} y={232} className={styles.mutedText}>
        Cada camada tem uma responsabilidade; o handler não fala SQL direto.
      </text>
    </>
  );
}

function LayersDiagram({markerId}) {
  const layers = [
    {
      y: 58,
      title: 'axum e tower',
      items: 'Router · extractors · middleware',
      tone: 'accent',
    },
    {
      y: 126,
      title: 'domínio',
      items: 'catalogo-core · validação · regras',
      tone: 'accent',
    },
    {
      y: 194,
      title: 'banco',
      items: 'sqlx · pool · migrations',
      tone: 'accent',
    },
    {
      y: 262,
      title: 'observabilidade',
      items: 'tracing · métricas · health checks',
      tone: 'ok',
    },
  ];

  return (
    <>
      <text x={16} y={32} className={styles.value}>
        as camadas do serviço
      </text>

      {layers.map((layer, index) => (
        <React.Fragment key={layer.title}>
          <rect
            x={16}
            y={layer.y}
            width={728}
            height={50}
            rx="8"
            className={`${styles.layer} ${styles[layer.tone]}`}
          />
          <text x={34} y={layer.y + 30} className={styles.layerTitle}>
            {layer.title}
          </text>
          <text x={220} y={layer.y + 30} className={styles.value}>
            {layer.items}
          </text>
          {index < layers.length - 1 && (
            <Arrow
              from={[48, layer.y + 52]}
              to={[48, layers[index + 1].y - 2]}
              markerId={markerId}
            />
          )}
        </React.Fragment>
      ))}

      <text x={16} y={342} className={styles.mutedText}>
        As setas indicam dependência: HTTP chama o domínio, que usa o banco.
      </text>
    </>
  );
}

export default function RequestPipelineDiagram({
  variant = 'flow',
  caption,
  alt,
  size = 'medium',
  align = 'center',
}) {
  const uid = useId().replace(/:/g, '');
  const titleId = `request-pipeline-title-${uid}`;
  const descId = `request-pipeline-desc-${uid}`;
  const markerId = `request-pipeline-arrow-${uid}`;
  const isLayers = variant === 'layers';

  if (!caption) {
    console.warn('RequestPipelineDiagram: o diagrama está sem caption.');
  }

  const description = alt ?? DESCRIPTIONS[isLayers ? 'layers' : 'flow'];
  const alignClass =
    align === 'right'
      ? styles.floatRight
      : align === 'left'
        ? styles.floatLeft
        : '';

  return (
    <figure
      className={`${styles.figure} ${
        size === 'full'
          ? styles.full
          : size === 'small'
            ? styles.small
            : styles.medium
      } ${alignClass}`}>
      <svg
        viewBox={isLayers ? '0 0 760 360' : '0 0 760 250'}
        className={styles.svg}
        role="img"
        aria-labelledby={`${titleId} ${descId}`}>
        <title id={titleId}>
          {caption ??
            (isLayers ? 'Camadas do serviço' : 'Caminho de uma requisição')}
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

        {isLayers ? (
          <LayersDiagram markerId={markerId} />
        ) : (
          <FlowDiagram markerId={markerId} />
        )}
      </svg>
      {caption && <figcaption className={styles.caption}>{caption}</figcaption>}
    </figure>
  );
}
