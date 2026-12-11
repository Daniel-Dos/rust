import React, {useId} from 'react';

import styles from './styles.module.css';

// Diagramas de system design do desafio final: um workspace Rust com a
// biblioteca-core (lib) e a biblioteca-api (bin) sobre um banco relacional.
// SVG estático, acessível e adaptado aos temas claro e escuro.

const DESCRIPTIONS = {
  system:
    'O cliente envia HTTP e JSON para a biblioteca-api. A API percorre Router e extractors, Routes, Service, Repo e SQLx, guarda o AppState e transforma falhas em ApiError com Problem Details. Ela usa a biblioteca-core com Autor, Livro e Emprestimo, fala SQL com SQLite ou Postgres, emite telemetria e é entregue com Docker, CI e compose.',
  layers:
    'O workspace tem dois crates. A biblioteca-core reúne os módulos autor, livro, emprestimo, erro e validacao. A biblioteca-api reúne main, app, config, db, error, state, telemetry, dto, routes, service e repo. A seta única mostra que a API depende do core.',
};

const PIPELINE = [
  {x: 56, label: 'Router e extractors'},
  {x: 230, label: 'Routes'},
  {x: 404, label: 'Service'},
  {x: 578, label: 'Repo'},
  {x: 752, label: 'SQLx'},
];

const CORE_MODULES = ['Autor', 'Livro', 'Emprestimo'];

const CORE_FILES = ['autor', 'livro', 'emprestimo', 'erro', 'validacao'];

const API_FILES = [
  ['main', 'app', 'config', 'db', 'error', 'state'],
  ['telemetry', 'dto', 'routes', 'service', 'repo'],
];

function Box({x, y, width, height, label, sub, tone, dashed, small}) {
  const className = [
    styles.box,
    dashed ? styles.dashed : '',
    tone ? styles[tone] : '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <g>
      <rect
        x={x}
        y={y}
        width={width}
        height={height}
        rx="8"
        className={className}
      />
      <text
        x={x + width / 2}
        y={y + height / 2 + (sub ? -6 : 4)}
        textAnchor="middle"
        className={small ? styles.smallValue : styles.value}>
        {label}
      </text>
      {sub && (
        <text
          x={x + width / 2}
          y={y + height / 2 + 12}
          textAnchor="middle"
          className={styles.subValue}>
          {sub}
        </text>
      )}
    </g>
  );
}

function Chip({x, y, width, height, label, center}) {
  return (
    <g>
      <rect
        x={x}
        y={y}
        width={width}
        height={height}
        rx="6"
        className={styles.chip}
      />
      <text
        x={center ? x + width / 2 : x + 16}
        y={y + height / 2 + 4}
        textAnchor={center ? 'middle' : 'start'}
        className={styles.chipLabel}>
        {label}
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

function SystemDiagram({markerId}) {
  return (
    <>
      <text x={40} y={30} className={styles.diagramTitle}>
        system design do desafio final
      </text>

      <Box
        x={380}
        y={52}
        width={200}
        height={56}
        label="cliente"
        sub="curl ou frontend"
        tone="client"
      />
      <Arrow from={[480, 110]} to={[480, 144]} markerId={markerId} />
      <text x={494} y={134} className={styles.mutedText}>
        HTTP/JSON
      </text>

      <rect
        x={40}
        y={148}
        width={880}
        height={212}
        rx="12"
        className={`${styles.band} ${styles.accent}`}
      />
      <text x={60} y={176} className={styles.crateTitle}>
        biblioteca-api (bin)
      </text>

      {PIPELINE.map((step, index) => (
        <React.Fragment key={step.label}>
          <Box
            x={step.x}
            y={192}
            width={152}
            height={48}
            label={step.label}
            small
          />
          {index < PIPELINE.length - 1 && (
            <Arrow
              from={[step.x + 154, 216]}
              to={[PIPELINE[index + 1].x - 2, 216]}
              markerId={markerId}
            />
          )}
        </React.Fragment>
      ))}

      <rect
        x={56}
        y={258}
        width={408}
        height={72}
        rx="8"
        className={styles.notePanel}
      />
      <text x={74} y={282} className={styles.panelLabel}>
        AppState
      </text>
      <text x={74} y={302} className={styles.mutedText}>
        pool, config e telemetria
      </text>
      <text x={74} y={320} className={styles.mutedText}>
        compartilhado entre as rotas
      </text>

      <rect
        x={488}
        y={258}
        width={416}
        height={72}
        rx="8"
        className={styles.notePanel}
      />
      <text x={506} y={282} className={styles.panelLabel}>
        ApiError
      </text>
      <text x={506} y={302} className={styles.mutedText}>
        Problem Details em JSON
      </text>
      <text x={506} y={320} className={styles.mutedText}>
        status, tipo e detalhe estáveis
      </text>

      <Arrow from={[230, 362]} to={[230, 406]} markerId={markerId} />
      <text x={242} y={386} className={styles.mutedText}>
        usa o core
      </text>

      <Arrow from={[550, 362]} to={[550, 406]} markerId={markerId} />
      <text x={562} y={386} className={styles.mutedText}>
        SQL
      </text>

      <Arrow from={[800, 362]} to={[800, 406]} markerId={markerId} />
      <text x={812} y={386} className={styles.mutedText}>
        instrumenta
      </text>

      <rect
        x={40}
        y={410}
        width={380}
        height={152}
        rx="12"
        className={`${styles.band} ${styles.accent}`}
      />
      <text x={58} y={436} className={styles.crateTitle}>
        biblioteca-core (lib)
      </text>
      {CORE_MODULES.map((module, index) => (
        <Chip
          key={module}
          x={56 + index * 122}
          y={452}
          width={104}
          height={36}
          label={module}
          center
        />
      ))}
      <text x={58} y={512} className={styles.mutedText}>
        validação e erros de domínio
      </text>
      <text x={58} y={530} className={styles.mutedText}>
        sem conhecer HTTP nem SQL
      </text>

      <rect
        x={440}
        y={410}
        width={220}
        height={152}
        rx="12"
        className={styles.band}
      />
      <text x={458} y={436} className={styles.crateTitle}>
        banco de dados
      </text>
      <text x={458} y={468} className={styles.value}>
        SQLite ou Postgres
      </text>
      <text x={458} y={492} className={styles.mutedText}>
        persistência relacional
      </text>
      <text x={458} y={510} className={styles.mutedText}>
        sqlx e migrations
      </text>

      <rect
        x={680}
        y={410}
        width={240}
        height={152}
        rx="12"
        className={styles.band}
      />
      <text x={698} y={436} className={styles.crateTitle}>
        telemetria
      </text>
      <text x={698} y={462} className={styles.mutedText}>
        tracing
      </text>
      <text x={698} y={480} className={styles.mutedText}>
        request id
      </text>
      <text x={698} y={498} className={styles.mutedText}>
        métricas
      </text>
      <text x={698} y={516} className={styles.mutedText}>
        health checks
      </text>

      <text x={40} y={588} className={styles.mutedText}>
        A entrega empacota a API e o core no mesmo binário.
      </text>

      <Box
        x={40}
        y={606}
        width={286}
        height={66}
        label="entrega"
        sub="Docker, CI e compose"
        tone="accent"
      />
      <Arrow from={[330, 639]} to={[386, 639]} markerId={markerId} />
      <Box x={390} y={606} width={200} height={66} label="build" sub="imagem da API" />
      <Arrow from={[594, 639]} to={[650, 639]} markerId={markerId} />
      <Box
        x={654}
        y={606}
        width={266}
        height={66}
        label="deploy"
        sub="container publicado"
        tone="ok"
      />
    </>
  );
}

function LayersDiagram({markerId}) {
  return (
    <>
      <text x={40} y={30} className={styles.diagramTitle}>
        o workspace em dois crates
      </text>

      <rect
        x={40}
        y={52}
        width={320}
        height={310}
        rx="12"
        className={`${styles.band} ${styles.accent}`}
      />
      <text x={58} y={80} className={styles.crateTitle}>
        biblioteca-core (lib)
      </text>
      {CORE_FILES.map((file, index) => (
        <Chip
          key={file}
          x={58}
          y={100 + index * 52.5}
          width={284}
          height={36}
          label={file}
        />
      ))}

      <rect
        x={540}
        y={52}
        width={320}
        height={310}
        rx="12"
        className={`${styles.band} ${styles.accent}`}
      />
      <text x={558} y={80} className={styles.crateTitle}>
        biblioteca-api (bin)
      </text>
      {API_FILES.map((column, columnIndex) =>
        column.map((file, index) => (
          <Chip
            key={file}
            x={558 + columnIndex * 146}
            y={100 + index * 42}
            width={136}
            height={36}
            label={file}
          />
        )),
      )}

      <Arrow from={[536, 207]} to={[364, 207]} markerId={markerId} />
      <text
        x={450}
        y={196}
        textAnchor="middle"
        className={styles.smallValue}>
        usa biblioteca-core
      </text>

      <text x={40} y={400} className={styles.mutedText}>
        O core não depende de HTTP, SQL nem axum e roda sem servidor.
      </text>
      <text x={40} y={418} className={styles.mutedText}>
        A dependência vai em uma direção só.
      </text>
    </>
  );
}

export default function SystemDesignDiagram({
  variant = 'system',
  caption,
  alt,
  size = 'medium',
  align = 'center',
}) {
  const uid = useId().replace(/:/g, '');
  const titleId = `system-design-title-${uid}`;
  const descId = `system-design-desc-${uid}`;
  const markerId = `system-design-arrow-${uid}`;
  const isLayers = variant === 'layers';

  if (!caption) {
    console.warn('SystemDesignDiagram: o diagrama está sem caption.');
  }

  const description = alt ?? DESCRIPTIONS[isLayers ? 'layers' : 'system'];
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
        viewBox={isLayers ? '0 0 900 440' : '0 0 960 700'}
        className={styles.svg}
        role="img"
        aria-labelledby={`${titleId} ${descId}`}>
        <title id={titleId}>
          {caption ??
            (isLayers
              ? 'Separação do workspace em dois crates'
              : 'System design do desafio final')}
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
          <SystemDiagram markerId={markerId} />
        )}
      </svg>
      {caption && <figcaption className={styles.caption}>{caption}</figcaption>}
    </figure>
  );
}
