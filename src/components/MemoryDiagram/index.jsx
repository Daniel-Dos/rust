import React, {useId} from 'react';

import styles from './styles.module.css';

// Diagramas didáticos de memória para o Módulo 04.
// Cada variante é um SVG estático: sem JavaScript, escala no zoom e imprime bem.
// As cores vêm de variáveis CSS para funcionar nos temas claro e escuro.

const SIZE_CLASSES = {
  full: styles.full,
  medium: styles.medium,
  small: styles.small,
};

const DESCRIPTIONS = {
  'stack-heap':
    'A variável texto fica na stack com ponteiro, tamanho e capacidade, e o ponteiro aponta para os bytes de hello no heap.',
  move:
    'Depois de mover p1 para p2, p1 fica inválida e apenas p2 aponta para os bytes no heap.',
  borrow:
    'Vários empréstimos imutáveis podem coexistir sobre o mesmo valor, mas um empréstimo mutável não pode coexistir com outro empréstimo.',
  slice:
    'A variável fatia guarda um ponteiro para o byte de índice 6 da String e um tamanho de 5, sem copiar os bytes.',
  scope:
    'A variável r vive no escopo externo e recebe um empréstimo de x, que vive no escopo interno; o borrow checker rejeita porque x é destruída antes do uso de r.',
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

function Arrow({from, to, tone, dashed, markerId}) {
  return (
    <line
      x1={from[0]}
      y1={from[1]}
      x2={to[0]}
      y2={to[1]}
      className={`${styles.arrow} ${tone ? styles[tone] : ''}`}
      markerEnd={`url(#${markerId})`}
      strokeDasharray={dashed ? '6 5' : undefined}
    />
  );
}

function Cross({x, y, size = 12}) {
  return (
    <g className={styles.bad}>
      <line x1={x - size} y1={y - size} x2={x + size} y2={y + size} />
      <line x1={x - size} y1={y + size} x2={x + size} y2={y - size} />
    </g>
  );
}

function StackHeap({markerId}) {
  const bytes = ['h', 'e', 'l', 'l', 'o'];

  return (
    <>
      <Panel x={20} y={40} width={250} height={152} label="stack" />
      <text x={40} y={82} className={styles.value}>
        texto: String
      </text>
      <Box x={40} y={92} width={210} height={28}>
        ptr
      </Box>
      <Box x={40} y={124} width={210} height={28}>
        len = 5
      </Box>
      <Box x={40} y={156} width={210} height={28}>
        cap = 5
      </Box>

      <Panel x={410} y={40} width={250} height={152} label="heap" />
      <text x={430} y={82} className={styles.mutedText}>
        bytes de &quot;hello&quot;
      </text>
      {bytes.map((byte, index) => (
        <Box
          key={`${byte}-${index}`}
          x={430 + index * 40}
          y={100}
          width={34}
          height={36}
          center
          tone="accent">
          {byte}
        </Box>
      ))}

      <Arrow from={[250, 106]} to={[428, 118]} markerId={markerId} />
      <text x={20} y={232} className={styles.note}>
        Os três campos ficam na stack; o texto fica no heap.
      </text>
    </>
  );
}

function Move({markerId}) {
  const bytes = ['h', 'e', 'l', 'l', 'o'];

  return (
    <>
      <Panel x={20} y={40} width={270} height={170} label="stack" />
      <Box x={36} y={74} width={238} height={32} tone="muted">
        p1 · ptr · len 5 · cap 5
      </Box>
      <Cross x={155} y={90} size={18} />
      <Box x={36} y={130} width={238} height={32} tone="accent">
        p2 · ptr · len 5 · cap 5
      </Box>

      <Panel x={430} y={40} width={230} height={130} label="heap" />
      {bytes.map((byte, index) => (
        <Box
          key={`${byte}-${index}`}
          x={450 + index * 36}
          y={96}
          width={30}
          height={34}
          center
          tone="accent">
          {byte}
        </Box>
      ))}

      <Arrow from={[274, 146]} to={[448, 120]} tone="ok" markerId={markerId} />
      <Arrow
        from={[274, 90]}
        to={[448, 108]}
        tone="bad"
        dashed
        markerId={markerId}
      />
      <text x={20} y={244} className={styles.note}>
        Depois do move, só p2 pode acessar o heap. Um dono por vez, sem double
        free.
      </text>
    </>
  );
}

function Borrow({markerId}) {
  return (
    <>
      <Panel
        x={20}
        y={40}
        width={310}
        height={200}
        label="permitido: vários &"
        tone="okBorder"
      />
      <Box x={60} y={80} width={230} height={30} center>
        &amp;a
      </Box>
      <Box x={60} y={124} width={230} height={30} center>
        &amp;b
      </Box>
      <Box x={60} y={184} width={230} height={32} center tone="accent">
        valor
      </Box>
      <Arrow from={[175, 110]} to={[175, 182]} tone="ok" markerId={markerId} />
      <Arrow from={[175, 154]} to={[175, 182]} tone="ok" markerId={markerId} />

      <Panel
        x={360}
        y={40}
        width={300}
        height={200}
        label="proibido: & com &mut"
        tone="badBorder"
      />
      <Box x={400} y={80} width={220} height={30} center>
        &amp; (leitura)
      </Box>
      <Box x={400} y={124} width={220} height={30} center>
        &amp;mut (escrita)
      </Box>
      <Box x={400} y={184} width={220} height={32} center tone="accent">
        valor
      </Box>
      <Arrow from={[510, 110]} to={[510, 182]} tone="ok" markerId={markerId} />
      <Arrow
        from={[510, 154]}
        to={[510, 182]}
        tone="bad"
        dashed
        markerId={markerId}
      />
      <Cross x={510} y={168} size={10} />

      <text x={20} y={272} className={styles.note}>
        Em cada momento: um &amp;mut ou vários &amp;, nunca os dois.
      </text>
    </>
  );
}

function Slice({markerId}) {
  const bytes = ['h', 'e', 'l', 'l', 'o', ' ', 'w', 'o', 'r', 'l', 'd'];

  return (
    <>
      <text x={20} y={36} className={styles.value}>
        texto: String
      </text>
      <Box x={20} y={48} width={210} height={30}>
        ptr · len 11 · cap 11
      </Box>

      <Panel x={270} y={40} width={390} height={92} label="heap" />
      {bytes.map((byte, index) => (
        <Box
          key={`${byte}-${index}`}
          x={286 + index * 33}
          y={78}
          width={30}
          height={34}
          center
          tone={index >= 6 ? 'accent' : undefined}>
          {byte === ' ' ? '␣' : byte}
        </Box>
      ))}

      <text x={20} y={186} className={styles.value}>
        fatia: &amp;str
      </text>
      <Box x={20} y={198} width={210} height={30} tone="accent">
        ptr offset 6 · len 5
      </Box>
      <Arrow from={[230, 213]} to={[496, 120]} tone="ok" markerId={markerId} />

      <line
        x1={484}
        y1={130}
        x2={648}
        y2={130}
        className={`${styles.arrow} ${styles.ok}`}
      />
      <text x={484} y={150} className={styles.note}>
        fatia = &amp;texto[6..11]
      </text>

      <text x={20} y={264} className={styles.note}>
        A fatia não copia bytes: guarda um ponteiro e um tamanho.
      </text>
    </>
  );
}

function Scope({markerId}) {
  return (
    <>
      <Panel x={20} y={40} width={600} height={220} label="escopo externo: 'a" />
      <Panel x={140} y={104} width={260} height={128} label="escopo interno: 'b" />

      <Box x={44} y={92} width={64} height={30} center>
        r
      </Box>
      <Box x={160} y={150} width={64} height={30} center tone="accent">
        x
      </Box>

      <Arrow from={[108, 107]} to={[188, 148]} tone="bad" markerId={markerId} />
      <Cross x={140} y={126} size={11} />

      <text x={430} y={130} className={styles.value}>
        r = &amp;x
      </text>
      <text x={430} y={154} className={styles.mutedText}>
        &apos;b termina antes de &apos;a
      </text>
      <text x={430} y={178} className={styles.badText}>
        error[E0597]
      </text>

      <text x={20} y={284} className={styles.note}>
        O borrow checker compara os escopos: o dado tem de viver mais que a
        referência.
      </text>
    </>
  );
}

const VARIANTS = {
  'stack-heap': StackHeap,
  move: Move,
  borrow: Borrow,
  slice: Slice,
  scope: Scope,
};

export default function MemoryDiagram({
  variant,
  caption,
  alt,
  size = 'medium',
  align = 'center',
}) {
  const uid = useId().replace(/:/g, '');
  const titleId = `memory-title-${uid}`;
  const descId = `memory-desc-${uid}`;
  const markerId = `memory-arrow-${uid}`;

  const Diagram = VARIANTS[variant];

  if (!Diagram) {
    console.warn(`MemoryDiagram: variante "${variant}" não encontrada.`);
    return null;
  }

  if (!caption) {
    console.warn(`MemoryDiagram: a variante "${variant}" está sem caption.`);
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
          {caption ?? `Diagrama de memória: ${variant}`}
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
