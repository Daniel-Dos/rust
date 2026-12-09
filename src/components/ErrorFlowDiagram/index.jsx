import React, {useId} from 'react';

import styles from './styles.module.css';

// Diagramas de fluxo de erros para o Módulo 06.
// SVG estático, acessível e adaptado aos temas claro e escuro.

const SIZE_CLASSES = {
  full: styles.full,
  medium: styles.medium,
  small: styles.small,
};

const DESCRIPTIONS = {
  'question-mark':
    'O operador interrogação avalia o Result: no braço Ok o valor segue para a variável, no braço Err a função retorna o erro imediatamente.',
  'result-flow':
    'Um Result T E pode ser transformado em Result U F: o braço Ok aplica uma função ao valor e o braço Err converte o erro com From.',
  layers:
    'O erro nasce tipado no domínio com thiserror, ganha contexto na aplicação com anyhow e é convertido em resposta HTTP na borda com IntoResponse.',
};

function Panel({x, y, width, height, label}) {
  return (
    <g>
      <rect
        x={x}
        y={y}
        width={width}
        height={height}
        rx="10"
        className={styles.panel}
      />
      {label && (
        <text x={x + 14} y={y + 22} className={styles.panelLabel}>
          {label}
        </text>
      )}
    </g>
  );
}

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

function Arrow({from, to, tone, markerId}) {
  const id =
    tone === 'ok'
      ? markerId.ok
      : tone === 'bad'
        ? markerId.bad
        : markerId.default;

  return (
    <line
      x1={from[0]}
      y1={from[1]}
      x2={to[0]}
      y2={to[1]}
      className={`${styles.arrow} ${tone ? styles[tone] : ''}`}
      markerEnd={`url(#${id})`}
    />
  );
}

function QuestionMark({markerId}) {
  return (
    <>
      <text x={20} y={32} className={styles.value}>
        seu código
      </text>
      <Box x={20} y={52} width={250} height={38} tone="accent">
        idade.parse::&lt;u8&gt;()?
      </Box>

      <Arrow from={[272, 71]} to={[336, 71]} tone="ok" markerId={markerId} />
      <Arrow from={[272, 92]} to={[336, 158]} tone="bad" markerId={markerId} />

      <Panel x={340} y={40} width={320} height={156} label="o que o ? faz" />
      <Box x={356} y={64} width={288} height={34} tone="ok">
        Ok(valor): o valor segue
      </Box>
      <Box x={356} y={116} width={288} height={34} tone="bad">
        Err(erro): return Err(erro)
      </Box>
      <text x={356} y={174} className={styles.note}>
        O erro sai da função sem match manual.
      </text>

      <text x={20} y={224} className={styles.value}>
        let idade: u8 = idade.parse()?;
      </text>
      <text x={20} y={250} className={styles.mutedText}>
        Se o parse falhar, a linha seguinte nem executa.
      </text>
    </>
  );
}

function ResultFlow({markerId}) {
  return (
    <>
      <text x={20} y={32} className={styles.value}>
        transformar o resultado
      </text>

      <Box x={20} y={78} width={170} height={44} tone="accent" center>
        Result&lt;T, E&gt;
      </Box>

      <Arrow from={[192, 92]} to={[286, 66]} tone="ok" markerId={markerId} />
      <Arrow from={[192, 110]} to={[286, 168]} tone="bad" markerId={markerId} />

      <Box x={290} y={48} width={150} height={36} tone="ok" center>
        Ok(valor)
      </Box>
      <Box x={290} y={150} width={150} height={36} tone="bad" center>
        Err(erro)
      </Box>

      <Arrow from={[442, 66]} to={[514, 92]} tone="ok" markerId={markerId} />
      <Arrow from={[442, 168]} to={[514, 112]} tone="bad" markerId={markerId} />

      <Box x={518} y={70} width={140} height={44} tone="ok" center>
        Result&lt;U, F&gt;
      </Box>

      <text x={290} y={110} className={styles.mutedText}>
        map / and_then
      </text>
      <text x={290} y={208} className={styles.mutedText}>
        From&lt;E&gt; for F
      </text>

      <text x={20} y={258} className={styles.note}>
        O braço Ok transforma o valor; o braço Err converte o erro.
      </text>
    </>
  );
}

function Layers({markerId}) {
  return (
    <>
      <text x={20} y={32} className={styles.value}>
        onde cada erro vive
      </text>

      <Panel x={20} y={56} width={190} height={150} label="domínio" />
      <Box x={36} y={92} width={158} height={40} tone="accent" center>
        ErroProduto
      </Box>
      <text x={36} y={156} className={styles.mutedText}>
        thiserror
      </text>
      <text x={36} y={178} className={styles.mutedText}>
        variantes tipadas
      </text>

      <Panel x={245} y={56} width={190} height={150} label="aplicação" />
      <Box x={261} y={92} width={158} height={40} tone="ok" center>
        anyhow::Error
      </Box>
      <text x={261} y={156} className={styles.mutedText}>
        contexto
      </text>
      <text x={261} y={178} className={styles.mutedText}>
        causa encadeada
      </text>

      <Panel x={470} y={56} width={190} height={150} label="borda HTTP" />
      <Box x={486} y={92} width={158} height={40} tone="bad" center>
        IntoResponse
      </Box>
      <text x={486} y={156} className={styles.mutedText}>
        400 / 404 / 500
      </text>
      <text x={486} y={178} className={styles.mutedText}>
        JSON de erro
      </text>

      <Arrow from={[212, 112]} to={[243, 112]} tone="ok" markerId={markerId} />
      <Arrow from={[437, 112]} to={[468, 112]} tone="ok" markerId={markerId} />

      <text x={20} y={248} className={styles.note}>
        O domínio não conhece HTTP; a borda traduz o erro para o cliente.
      </text>
    </>
  );
}

const VARIANTS = {
  'question-mark': QuestionMark,
  'result-flow': ResultFlow,
  layers: Layers,
};

export default function ErrorFlowDiagram({
  variant,
  caption,
  alt,
  size = 'medium',
  align = 'center',
}) {
  const uid = useId().replace(/:/g, '');
  const titleId = `error-flow-title-${uid}`;
  const descId = `error-flow-desc-${uid}`;
  const markerId = {
    default: `error-flow-arrow-${uid}`,
    ok: `error-flow-arrow-ok-${uid}`,
    bad: `error-flow-arrow-bad-${uid}`,
  };

  const Diagram = VARIANTS[variant];

  if (!Diagram) {
    console.warn(`ErrorFlowDiagram: variante "${variant}" não encontrada.`);
    return null;
  }

  if (!caption) {
    console.warn(`ErrorFlowDiagram: a variante "${variant}" está sem caption.`);
  }

  const description = alt ?? DESCRIPTIONS[variant] ?? caption ?? '';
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
      <svg
        viewBox="0 0 680 300"
        className={styles.svg}
        role="img"
        aria-labelledby={`${titleId} ${descId}`}>
        <title id={titleId}>
          {caption ?? `Diagrama de erros: ${variant}`}
        </title>
        <desc id={descId}>{description}</desc>
        <defs>
          <marker
            id={markerId.default}
            viewBox="0 0 10 10"
            refX="9"
            refY="5"
            markerWidth="7"
            markerHeight="7"
            orient="auto-start-reverse">
            <path d="M 0 0 L 10 5 L 0 10 z" className={styles.arrowHead} />
          </marker>
          <marker
            id={markerId.ok}
            viewBox="0 0 10 10"
            refX="9"
            refY="5"
            markerWidth="7"
            markerHeight="7"
            orient="auto-start-reverse">
            <path d="M 0 0 L 10 5 L 0 10 z" className={styles.arrowHeadOk} />
          </marker>
          <marker
            id={markerId.bad}
            viewBox="0 0 10 10"
            refX="9"
            refY="5"
            markerWidth="7"
            markerHeight="7"
            orient="auto-start-reverse">
            <path d="M 0 0 L 10 5 L 0 10 z" className={styles.arrowHeadBad} />
          </marker>
        </defs>
        <Diagram markerId={markerId} />
      </svg>
      {caption && <figcaption className={styles.caption}>{caption}</figcaption>}
    </figure>
  );
}
