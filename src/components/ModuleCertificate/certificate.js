const RUST_ORANGE = [206, 66, 43]; // #CE422B, cor oficial do Rust
const RUST_DARK = [43, 26, 22]; // #2B1A16
const RUST_MUTED = [128, 106, 97];
const RUST_CREAM = [255, 249, 245];
const RUST_SOFT = [246, 222, 214];
const RUST_WATERMARK = [253, 235, 229];

const BACKGROUND_URL =
  require('@site/static/img/certificate-rust-scene.jpg').default;
const FERRIS_URL =
  require('@site/static/img/rustacean-flat-happy.png').default;
const RUBRIC_URL =
  require('@site/static/img/rubrica-daniel.png').default;

const CERTIFICATES_URL = 'daniel-dos.github.io/rust/certificados';

function slugify(value) {
  return value
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
}

export function formatCertificateDate(isoDate) {
  return new Date(isoDate).toLocaleDateString('pt-BR', {
    day: '2-digit',
    month: 'long',
    year: 'numeric',
  });
}

export function formatWorkload(hours) {
  return `${hours} ${hours === 1 ? 'hora' : 'horas'}`;
}

function formatGeneratedAt(date) {
  return date.toLocaleString('pt-BR', {
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

export function buildCertificateFileName(studentName, moduleId) {
  const slug = slugify(studentName);
  return `certificado-${moduleId}${slug ? `-${slug}` : ''}.pdf`;
}

export function buildCourseCertificateFileName(studentName, courseId) {
  const slug = slugify(studentName);
  return `certificado-${courseId}${slug ? `-${slug}` : ''}.pdf`;
}

async function loadImageAsDataUrl(url) {
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`Falha ao carregar a imagem (${response.status}).`);
  }
  const blob = await response.blob();
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(reader.result);
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(blob);
  });
}

async function loadPdfAssets() {
  return Promise.all([
    import('jspdf'),
    loadImageAsDataUrl(BACKGROUND_URL).catch((imageError) => {
      console.warn('Não foi possível carregar a arte de fundo.', imageError);
      return null;
    }),
    loadImageAsDataUrl(FERRIS_URL).catch((imageError) => {
      console.warn('Não foi possível carregar o mascote no PDF.', imageError);
      return null;
    }),
    loadImageAsDataUrl(RUBRIC_URL).catch((imageError) => {
      console.warn('Não foi possível carregar a rubrica no PDF.', imageError);
      return null;
    }),
  ]);
}

// Fundo clássico (fallback caso a arte não carregue).
function drawClassicBackground(doc, pageWidth, pageHeight, centerX) {
  doc.setFillColor(...RUST_CREAM);
  doc.rect(0, 0, pageWidth, pageHeight, 'F');

  const innerRadius = 50;
  const outerRadius = 62;
  const teeth = 12;

  doc.setDrawColor(...RUST_WATERMARK);
  doc.setLineWidth(5);
  doc.circle(centerX, 105, innerRadius, 'S');
  for (let index = 0; index < teeth; index += 1) {
    const angle = (index / teeth) * Math.PI * 2;
    doc.line(
      centerX + Math.cos(angle) * innerRadius,
      105 + Math.sin(angle) * innerRadius,
      centerX + Math.cos(angle) * outerRadius,
      105 + Math.sin(angle) * outerRadius,
    );
  }
  doc.setLineWidth(2.5);
  doc.circle(centerX, 105, 22, 'S');

  doc.setDrawColor(...RUST_ORANGE);
  doc.setLineWidth(2.2);
  doc.rect(8, 8, pageWidth - 16, pageHeight - 16);

  doc.setDrawColor(...RUST_SOFT);
  doc.setLineWidth(0.5);
  doc.rect(12.5, 12.5, pageWidth - 25, pageHeight - 25);
}

function drawCoverBackground(doc, {
  backgroundDataUrl,
  ferrisDataUrl,
  pageWidth,
  pageHeight,
  centerX,
}) {
  if (backgroundDataUrl) {
    // Arte ilustrada em página inteira (já inclui moldura, engrenagens e Ferris).
    doc.addImage(backgroundDataUrl, 'JPEG', 0, 0, pageWidth, pageHeight);
    return true;
  }

  drawClassicBackground(doc, pageWidth, pageHeight, centerX);
  if (ferrisDataUrl) {
    doc.addImage(ferrisDataUrl, 'PNG', 19, 17, 32, 21.4);
  }
  return false;
}

function drawBrand(doc, pageWidth, vivid) {
  const brandX = vivid ? pageWidth - 47 : pageWidth - 20;

  doc.setFont('helvetica', 'bold');
  doc.setFontSize(vivid ? 13 : 17);
  doc.setTextColor(...RUST_ORANGE);
  doc.text("LET'S RUST", brandX, vivid ? 34 : 27, {align: 'right'});

  doc.setFont('courier', 'normal');
  doc.setFontSize(7.5);
  doc.setTextColor(...RUST_MUTED);
  doc.text('curso intensivo de Rust', brandX, vivid ? 39.5 : 33, {
    align: 'right',
  });
}

function drawRibbon(doc, centerX, vivid) {
  const ribbonWidth = 150;
  const ribbonHeight = 16;
  const ribbonX = centerX - ribbonWidth / 2;
  const ribbonY = vivid ? 46 : 45;

  doc.setFillColor(...RUST_ORANGE);
  doc.roundedRect(ribbonX, ribbonY, ribbonWidth, ribbonHeight, 3, 3, 'F');

  doc.setFont('helvetica', 'bold');
  doc.setFontSize(17);
  doc.setTextColor(255, 255, 255);
  doc.text('CERTIFICADO DE CURSO LIVRE', centerX, ribbonY + 10.6, {
    align: 'center',
  });
}

function drawCertificateBody(doc, {
  studentName,
  completionDate,
  intro,
  highlight,
  workloadHours,
  vivid,
  centerX,
}) {
  let y = vivid ? 73 : 74;

  doc.setFont('helvetica', 'normal');
  doc.setFontSize(13.5);
  doc.setTextColor(...RUST_MUTED);
  doc.text("O Let's Rust certifica que", centerX, y, {align: 'center'});

  y += 13;
  doc.setFont('helvetica', 'bold');
  doc.setFontSize(27);
  doc.setTextColor(...RUST_DARK);
  const nameLines = doc.splitTextToSize(studentName, 210);
  doc.text(nameLines, centerX, y, {align: 'center'});
  y += (nameLines.length - 1) * 10 + 11;

  doc.setFont('helvetica', 'normal');
  doc.setFontSize(13);
  doc.setTextColor(...RUST_MUTED);
  doc.text(intro, centerX, y, {align: 'center'});

  y += 11;
  doc.setFont('helvetica', 'bold');
  doc.setFontSize(16.5);
  doc.setTextColor(...RUST_ORANGE);
  const highlightLines = doc.splitTextToSize(highlight, 210);
  doc.text(highlightLines, centerX, y, {align: 'center'});
  y += (highlightLines.length - 1) * 8 + 10.5;

  if (workloadHours) {
    doc.setFont('helvetica', 'normal');
    doc.setFontSize(10.5);
    doc.setTextColor(...RUST_MUTED);
    doc.text(
      `Carga horária estimada: ${formatWorkload(workloadHours)}`,
      centerX,
      y,
      {align: 'center'},
    );
    y += 9;
  }

  doc.setFont('courier', 'normal');
  doc.setFontSize(10.5);
  doc.setTextColor(...RUST_MUTED);
  doc.text(
    `Concluído em ${formatCertificateDate(completionDate)}`,
    centerX,
    y,
    {align: 'center'},
  );
}

function drawSignature(doc, centerX, vivid, rubricDataUrl) {
  const signatureY = vivid ? 160 : 163;

  // A rubrica é uma assinatura visual do responsável pelo curso.
  if (rubricDataUrl) {
    const rubricWidth = 43;
    const rubricHeight = rubricWidth * (408 / 1402);
    doc.addImage(
      rubricDataUrl,
      'PNG',
      centerX - rubricWidth / 2,
      signatureY - rubricHeight - 1.2,
      rubricWidth,
      rubricHeight,
    );
  }

  doc.setDrawColor(...RUST_ORANGE);
  doc.setLineWidth(0.5);
  doc.line(centerX - 27, signatureY, centerX + 27, signatureY);

  doc.setFont('helvetica', 'bold');
  doc.setFontSize(11);
  doc.setTextColor(...RUST_DARK);
  doc.text('Daniel Dias', centerX, signatureY + 6, {align: 'center'});

  doc.setFont('helvetica', 'normal');
  doc.setFontSize(9);
  doc.setTextColor(...RUST_MUTED);
  doc.text("Responsável pelo Let's Rust", centerX, signatureY + 11.5, {
    align: 'center',
  });
}

function drawFooter(doc, pageWidth, vivid, generatedAt) {
  const footerY = vivid ? 189 : 195;
  const footerLeft = vivid ? 42 : 20;
  const footerRight = vivid ? pageWidth - 45 : pageWidth - 20;

  doc.setFont('courier', 'normal');
  doc.setFontSize(7.5);
  doc.setTextColor(...RUST_MUTED);
  doc.text(
    `documento gerado em ${formatGeneratedAt(generatedAt)}`,
    footerLeft,
    footerY,
  );
  doc.setTextColor(...RUST_ORANGE);
  doc.text(CERTIFICATES_URL, footerRight, footerY, {align: 'right'});
}

function drawCoverPage(doc, {
  backgroundDataUrl,
  ferrisDataUrl,
  rubricDataUrl,
  studentName,
  completionDate,
  intro,
  highlight,
  workloadHours,
  generatedAt,
}) {
  const pageWidth = doc.internal.pageSize.getWidth();
  const pageHeight = doc.internal.pageSize.getHeight();
  const centerX = pageWidth / 2;
  const vivid = drawCoverBackground(doc, {
    backgroundDataUrl,
    ferrisDataUrl,
    pageWidth,
    pageHeight,
    centerX,
  });

  drawBrand(doc, pageWidth, vivid);
  drawRibbon(doc, centerX, vivid);
  drawCertificateBody(doc, {
    studentName,
    completionDate,
    intro,
    highlight,
    workloadHours,
    vivid,
    centerX,
  });
  drawSignature(doc, centerX, vivid, rubricDataUrl);
  drawFooter(doc, pageWidth, vivid, generatedAt);
}

function stripMarkdown(text) {
  return text.replace(/`/g, '').replace(/\*\*/g, '');
}

function drawContentPageBackground(doc, pageWidth, pageHeight) {
  doc.setFillColor(...RUST_CREAM);
  doc.rect(0, 0, pageWidth, pageHeight, 'F');

  doc.setDrawColor(...RUST_ORANGE);
  doc.setLineWidth(1.2);
  doc.rect(10, 10, pageWidth - 20, pageHeight - 20);

  doc.setDrawColor(...RUST_SOFT);
  doc.setLineWidth(0.4);
  doc.rect(14, 14, pageWidth - 28, pageHeight - 28);
}

function drawContentHeader(doc, pageWidth, title, subtitle) {
  doc.setFont('helvetica', 'bold');
  doc.setFontSize(16);
  doc.setTextColor(...RUST_ORANGE);
  doc.text(title, 20, 24);

  doc.setFont('helvetica', 'normal');
  doc.setFontSize(10);
  doc.setTextColor(...RUST_MUTED);
  const subtitleLines = doc.splitTextToSize(subtitle, pageWidth - 40);
  doc.text(subtitleLines, 20, 31);

  const headerBottom = 31 + (subtitleLines.length - 1) * 4.4;
  doc.setDrawColor(...RUST_SOFT);
  doc.setLineWidth(0.5);
  doc.line(20, headerBottom + 3.5, pageWidth - 20, headerBottom + 3.5);

  return headerBottom + 3.5 + 6;
}

function drawPageFooters(doc, pageWidth, pageHeight) {
  const totalPages = doc.internal.getNumberOfPages();
  for (let page = 2; page <= totalPages; page += 1) {
    doc.setPage(page);
    doc.setFont('courier', 'normal');
    doc.setFontSize(7.5);
    doc.setTextColor(...RUST_MUTED);
    doc.text(`Página ${page} de ${totalPages}`, pageWidth - 20, pageHeight - 16, {
      align: 'right',
    });
    doc.text("Let's Rust", 20, pageHeight - 16);
  }
}

function drawSyllabus(doc, {
  syllabus,
  lab,
  left,
  contentWidth,
  bottomLimit,
  startY,
  startPage,
}) {
  let y = startY;
  const ensureSpace = (blockHeight, redraw) => {
    if (y + blockHeight > bottomLimit) {
      y = startPage();
      redraw?.();
    }
  };

  for (const topic of syllabus ?? []) {
    doc.setFont('helvetica', 'normal');
    doc.setFontSize(10);
    const lines = doc.splitTextToSize(
      `• ${stripMarkdown(topic)}`,
      contentWidth - 4,
    );
    const blockHeight = lines.length * 5.2;
    ensureSpace(blockHeight, () => {
      doc.setFont('helvetica', 'normal');
      doc.setFontSize(10);
      doc.setTextColor(...RUST_DARK);
    });
    doc.setTextColor(...RUST_DARK);
    doc.text(lines, left + 2, y);
    y += blockHeight;
  }

  if (lab) {
    doc.setFont('courier', 'italic');
    doc.setFontSize(9);
    const lines = doc.splitTextToSize(
      `Laboratório: ${stripMarkdown(lab)}`,
      contentWidth - 4,
    );
    const blockHeight = lines.length * 4.8;
    ensureSpace(blockHeight, () => {
      doc.setFont('courier', 'italic');
      doc.setFontSize(9);
      doc.setTextColor(...RUST_MUTED);
    });
    doc.setTextColor(...RUST_MUTED);
    doc.text(lines, left + 2, y);
    y += blockHeight;
  }

  return y;
}

function drawModuleContentPage(doc, {
  moduleName,
  courseName,
  syllabus,
  lab,
  workloadHours,
}) {
  const pageWidth = doc.internal.pageSize.getWidth();
  const pageHeight = doc.internal.pageSize.getHeight();
  const left = 20;
  const contentWidth = pageWidth - left * 2;
  const bottomLimit = pageHeight - 20;

  doc.addPage('a4', 'landscape');
  drawContentPageBackground(doc, pageWidth, pageHeight);

  const subtitle = courseName
    ? `${courseName} · ${moduleName}`
    : moduleName;
  let y = drawContentHeader(
    doc,
    pageWidth,
    'Conteúdo programático do módulo',
    subtitle,
  );

  if (workloadHours) {
    doc.setFont('helvetica', 'bold');
    doc.setFontSize(10);
    doc.setTextColor(...RUST_ORANGE);
    doc.text(
      `Carga horária estimada: ${formatWorkload(workloadHours)}`,
      left,
      y + 1,
    );
    y += 8;
  }

  drawSyllabus(doc, {
    syllabus,
    lab,
    left,
    contentWidth,
    bottomLimit,
    startY: y,
    startPage: () => {
      doc.addPage('a4', 'landscape');
      drawContentPageBackground(doc, pageWidth, pageHeight);
      return (
        drawContentHeader(
          doc,
          pageWidth,
          'Conteúdo programático do módulo',
          subtitle,
        ) + 2
      );
    },
  });
}

function drawInfoPage(doc, {
  courseName,
  moduleName,
  workloadHours,
}) {
  const pageWidth = doc.internal.pageSize.getWidth();
  const pageHeight = doc.internal.pageSize.getHeight();
  const left = 20;
  const contentWidth = pageWidth - left * 2;
  const bottomLimit = pageHeight - 20;
  const totalHours = workloadHours ?? 0;
  const isModule = Boolean(moduleName);
  const subtitle = courseName && isModule ? `${courseName} · ${moduleName}` : courseName;
  const courseFreeText = isModule
    ? `O ${moduleName}${courseName ? ` faz parte do ${courseName}` : ''}, um curso livre de formação inicial e continuada em programação.`
    : `O ${courseName} é um curso livre de formação inicial e continuada em programação.`;
  const workloadText = isModule
    ? `A carga horária estimada de ${formatWorkload(totalHours)} considera a leitura das aulas, os exemplos, os exercícios e o laboratório do módulo. É uma estimativa de dedicação, não uma carga horária regulada.`
    : `A carga horária estimada de ${formatWorkload(totalHours)} soma as horas indicadas em cada módulo e considera a leitura das aulas, os exemplos, os exercícios e os laboratórios. É uma estimativa de dedicação, não uma carga horária regulada.`;

  doc.addPage('a4', 'landscape');
  drawContentPageBackground(doc, pageWidth, pageHeight);
  let y = drawContentHeader(
    doc,
    pageWidth,
    'Sobre este certificado',
    subtitle,
  );

  const blocks = [
    {
      title: 'Curso livre',
      text: `${courseFreeText} Não corresponde a curso técnico, de graduação ou de pós-graduação e não é reconhecido pelo Ministério da Educação (MEC).`,
    },
    {
      title: 'Carga horária',
      text: workloadText,
    },
    {
      title: 'Emissão',
      text: "Este documento foi gerado pelo próprio estudante no site do Let's Rust, a partir do progresso registrado no navegador. O Let's Rust não mantém registro central dos certificados emitidos. O aproveitamento para horas complementares, progressão funcional, processos seletivos ou outros fins depende da instituição ou do órgão destinatário.",
    },
    {
      title: 'Privacidade',
      text: 'O nome informado e o progresso ficam salvos apenas no navegador do estudante. O Let\'s Rust não recebe nem armazena esses dados em servidor.',
    },
    {
      title: 'Contato',
      text: "Responsável: Daniel Dias, Let's Rust. Site: daniel-dos.github.io/rust. Informações sobre os certificados e sobre a carga horária: daniel-dos.github.io/rust/certificados.",
    },
  ];

  for (const block of blocks) {
    doc.setFont('helvetica', 'bold');
    doc.setFontSize(11.5);
    doc.setTextColor(...RUST_ORANGE);
    doc.text(block.title, left, y);

    doc.setFont('helvetica', 'normal');
    doc.setFontSize(10);
    doc.setTextColor(...RUST_DARK);
    const lines = doc.splitTextToSize(block.text, contentWidth);
    const textHeight = lines.length * 5.2;

    if (y + 6 + textHeight > bottomLimit) {
      doc.addPage('a4', 'landscape');
      drawContentPageBackground(doc, pageWidth, pageHeight);
      y = drawContentHeader(
        doc,
        pageWidth,
        'Sobre este certificado',
        subtitle,
      );
      doc.setFont('helvetica', 'bold');
      doc.setFontSize(11.5);
      doc.setTextColor(...RUST_ORANGE);
      doc.text(block.title, left, y);
      doc.setFont('helvetica', 'normal');
      doc.setFontSize(10);
      doc.setTextColor(...RUST_DARK);
    }

    doc.text(lines, left, y + 6);
    y += 6 + textHeight + 4.5;
  }
}

export async function generateCertificatePdf({
  studentName,
  moduleName,
  completionDate,
  courseName,
  workloadHours,
  syllabus,
  lab,
  generatedAt = new Date(),
}) {
  const [{jsPDF}, backgroundDataUrl, ferrisDataUrl, rubricDataUrl] =
    await loadPdfAssets();

  const doc = new jsPDF({
    orientation: 'landscape',
    unit: 'mm',
    format: 'a4',
  });

  drawCoverPage(doc, {
    backgroundDataUrl,
    ferrisDataUrl,
    rubricDataUrl,
    studentName,
    completionDate,
    intro: courseName
      ? `concluiu o módulo do ${courseName}`
      : 'concluiu o módulo',
    highlight: moduleName,
    workloadHours,
    generatedAt,
  });

  if ((syllabus ?? []).length > 0 || lab) {
    drawModuleContentPage(doc, {
      moduleName,
      courseName,
      syllabus,
      lab,
      workloadHours,
    });
  }

  drawInfoPage(doc, {
    courseName,
    moduleName,
    workloadHours,
  });

  const pageWidth = doc.internal.pageSize.getWidth();
  const pageHeight = doc.internal.pageSize.getHeight();
  drawPageFooters(doc, pageWidth, pageHeight);

  return doc;
}

export async function generateCourseCertificatePdf({
  studentName,
  courseName,
  completionDate,
  modules,
  workloadHours,
  generatedAt = new Date(),
}) {
  const [{jsPDF}, backgroundDataUrl, ferrisDataUrl, rubricDataUrl] =
    await loadPdfAssets();

  const doc = new jsPDF({
    orientation: 'landscape',
    unit: 'mm',
    format: 'a4',
  });

  drawCoverPage(doc, {
    backgroundDataUrl,
    ferrisDataUrl,
    rubricDataUrl,
    studentName,
    completionDate,
    intro: 'concluiu o curso livre',
    highlight: courseName,
    workloadHours,
    generatedAt,
  });

  const pageWidth = doc.internal.pageSize.getWidth();
  const pageHeight = doc.internal.pageSize.getHeight();
  const left = 20;
  const contentWidth = pageWidth - left * 2;
  const bottomLimit = pageHeight - 20;
  let y = 40;

  const startContentPage = () => {
    doc.addPage('a4', 'landscape');
    drawContentPageBackground(doc, pageWidth, pageHeight);
    y = drawContentHeader(
      doc,
      pageWidth,
      'Conteúdo programático',
      `${courseName} · ${formatWorkload(workloadHours)}`,
    );
  };

  startContentPage();

  for (const module of modules) {
    doc.setFont('helvetica', 'bold');
    doc.setFontSize(13);
    const titleLines = doc.splitTextToSize(
      stripMarkdown(module.name),
      contentWidth - 18,
    );
    const titleHeight = titleLines.length * 6.2;

    doc.setFont('helvetica', 'normal');
    doc.setFontSize(10);
    const syllabusBlocks = (module.syllabus ?? []).map((topic) => {
      const lines = doc.splitTextToSize(
        `• ${stripMarkdown(topic)}`,
        contentWidth - 4,
      );
      return {lines, height: lines.length * 5.2};
    });

    let labBlock = null;
    if (module.lab) {
      doc.setFont('courier', 'italic');
      doc.setFontSize(9);
      const lines = doc.splitTextToSize(
        `Laboratório: ${stripMarkdown(module.lab)}`,
        contentWidth - 4,
      );
      labBlock = {lines, height: lines.length * 4.8};
    }

    const moduleHeight =
      titleHeight +
      3 +
      syllabusBlocks.reduce((total, block) => total + block.height, 0) +
      (labBlock?.height ?? 0) +
      5;

    // Evita começar um módulo no pé da página quando ele cabe inteiro na
    // página seguinte.
    if (
      y + moduleHeight > bottomLimit &&
      moduleHeight <= bottomLimit - 40
    ) {
      startContentPage();
    }

    if (y + titleHeight + 8 > bottomLimit) {
      startContentPage();
    }

    doc.setFont('helvetica', 'bold');
    doc.setFontSize(13);
    doc.setTextColor(...RUST_ORANGE);
    doc.text(titleLines, left, y);

    if (module.workloadHours) {
      doc.setFont('helvetica', 'bold');
      doc.setFontSize(9);
      doc.setTextColor(...RUST_MUTED);
      doc.text(`${module.workloadHours} h`, pageWidth - 20, y, {
        align: 'right',
      });
    }

    y += titleHeight + 3;

    y = drawSyllabus(doc, {
      syllabus: module.syllabus,
      lab: module.lab,
      left,
      contentWidth,
      bottomLimit,
      startY: y,
      startPage: () => {
        startContentPage();
        doc.setFont('helvetica', 'normal');
        doc.setFontSize(10);
        doc.setTextColor(...RUST_DARK);
        return y;
      },
    });

    y += 5;
  }

  drawInfoPage(doc, {courseName, workloadHours});
  drawPageFooters(doc, pageWidth, pageHeight);

  return doc;
}
