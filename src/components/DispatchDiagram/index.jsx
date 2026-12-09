import React, {useId} from 'react';

import styles from './styles.module.css';

// Diagramas de dispatch para o Módulo 05.
// SVG estático, acessível e com cores vindas de variáveis CSS dos temas.

const SIZE_CLASSES = {
  full: styles.full,
  medium: styles.medium,
  small: styles.small,
};

const DESCRIPTIONS = {
  generics:
    'Duas chamadas da função genérica maior geram duas versões especializadas em tempo de compilação, uma para i32 e outra para String, sem consulta em tempo de execução.',
  dyn:
    'Um Box dyn Resumo guarda um ponteiro para os dados e um ponteiro para a vtable. A chamada de resumo consulta a vtable em tempo de execução.',
};

function Panel({x, y, width, height, label, tone}) {
  return (
    <g>
      <rect
        x={x}
        y={y}
        width={width}
        height={height}
        rx="10"
        className={`${styles.panel} ${tone ? styles[tone] : ''}`}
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
  return (
    <line
      x1={from[0]}
      y1={from[1]}
      x2={to[0]}
      y2={to[1]}
      className={`${styles.arrow} ${tone ? styles[tone] : ''}`}
      markerEnd={`url(#${markerId})`}
    />
  );
}

function Generics({markerId}) {
  return (
    <>
      <text x={20} y={36} className={styles.value}>
        seu código
      </text>

      <Box x={20} y={52} width={280} height={38} tone="accent">
        maior(&amp;[3, 1, 4])
      </Box>
      <Box x={20} y={112} width={280} height={38} tone="accent">
        maior(&amp;[String::from(&quot;a&quot;)])
      </Box>

      <Arrow from={[302, 71]} to={[388, 96]} tone="ok" markerId={markerId} />
      <Arrow from={[302, 131]} to={[388, 148]} tone="ok" markerId={markerId} />

      <Panel x={390} y={44} width={270} height={132} label="gerado na compilação" />
      <Box x={406} y={72} width={238} height={34} tone="ok">
        maior::&lt;i32&gt;
      </Box>
      <Box x={406} y={120} width={238} height={34} tone="ok">
        maior::&lt;String&gt;
      </Box>

      <text x={20} y={196} className={styles.note}>
        Cada tipo usado ganha uma versão própria: não há consulta em runtime.
      </text>
      <text x={20} y={220} className={styles.mutedText}>
        Monomorphization: mais código no binário, zero custo por chamada.
      </text>
      <text x={20} y={262} className={styles.value}>
        fn maior&lt;T: PartialOrd&gt;(lista: &amp;[T]) -&gt; Option&lt;&amp;T&gt;
      </text>
      <text x={20} y={286} className={styles.mutedText}>
        O bound garante que a comparação existe para todo T aceito.
      </text>
    </>
  );
}

function Dyn({markerId}) {
  return (
    <>
      <Panel x={20} y={40} width={250} height={128} label="stack" />
      <text x={36} y={76} className={styles.value}>
        Box&lt;dyn Resumo&gt;
      </text>
      <Box x={36} y={88} width={218} height={28}>
        ptr dados
      </Box>
      <Box x={36} y={122} width={218} height={28}>
        ptr vtable
      </Box>

      <Panel x={400} y={40} width={260} height={92} label="heap" />
      <Box x={416} y={72} width={228} height={40} tone="accent" center>
        Produto {`{ ... }`}
      </Box>

      <Panel x={400} y={168} width={260} height={120} label="vtable de Produto" />
      <text x={416} y={204} className={styles.value}>
        resumo
      </text>
      <text x={416} y={228} className={styles.value}>
        drop
      </text>
      <text x={416} y={252} className={styles.value}>
        size
      </text>

      <Arrow from={[254, 102]} to={[398, 92]} tone="ok" markerId={markerId} />
      <Arrow from={[254, 136]} to={[398, 210]} tone="bad" markerId={markerId} />

      <text x={20} y={286} className={styles.note}>
        A chamada de resumo consulta a vtable em tempo de execução.
      </text>
    </>
  );
}

const VARIANTS = {
  generics: Generics,
  dyn: Dyn,
};

export default function DispatchDiagram({
  variant,
  caption,
  alt,
  size = 'medium',
  align = 'center',
}) {
  const uid = useId().replace(/:/g, '');
  const titleId = `dispatch-title-${uid}`;
  const descId = `dispatch-desc-${uid}`;
  const markerId = `dispatch-arrow-${uid}`;

  const Diagram = VARIANTS[variant];

  if (!Diagram) {
    console.warn(`DispatchDiagram: variante "${variant}" não encontrada.`);
    return null;
  }

  if (!caption) {
    console.warn(`DispatchDiagram: a variante "${variant}" está sem caption.`);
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
        viewBox="0 0 680 310"
        className={styles.svg}
        role="img"
        aria-labelledby={`${titleId} ${descId}`}>
        <title id={titleId}>
          {caption ?? `Diagrama de dispatch: ${variant}`}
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
        <Diagram markerId={markerId} />
      </svg>
      {caption && <figcaption className={styles.caption}>{caption}</figcaption>}
    </figure>
  );
}
