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
  doc.setFontSize(18);
  doc.setTextColor(255, 255, 255);
  doc.text('CERTIFICADO DE CONCLUSÃO', centerX, ribbonY + 10.6, {
    align: 'center',
  });
}

function drawCertificateBody(doc, {
  studentName,
  completionDate,
  intro,
  highlight,
  vivid,
  centerX,
}) {
  let y = vivid ? 78 : 79;

  doc.setFont('helvetica', 'normal');
  doc.setFontSize(14);
  doc.setTextColor(...RUST_MUTED);
  doc.text('Certificamos que', centerX, y, {align: 'center'});

  y += 15;
  doc.setFont('helvetica', 'bold');
  doc.setFontSize(29);
  doc.setTextColor(...RUST_DARK);
  const nameLines = doc.splitTextToSize(studentName, 210);
  doc.text(nameLines, centerX, y, {align: 'center'});
  y += (nameLines.length - 1) * 12 + 15;

  doc.setFont('helvetica', 'normal');
  doc.setFontSize(14);
  doc.setTextColor(...RUST_MUTED);
  doc.text(intro, centerX, y, {align: 'center'});

  y += 13;
  doc.setFont('helvetica', 'bold');
  doc.setFontSize(17);
  doc.setTextColor(...RUST_ORANGE);
  const highlightLines = doc.splitTextToSize(highlight, 210);
  doc.text(highlightLines, centerX, y, {align: 'center'});
  y += (highlightLines.length - 1) * 8.5 + 13;

  doc.setFont('courier', 'normal');
  doc.setFontSize(11);
  doc.setTextColor(...RUST_MUTED);
  doc.text(
    `Concluído em ${formatCertificateDate(completionDate)}`,
    centerX,
    y,
    {align: 'center'},
  );
}

function drawSignature(doc, centerX, vivid) {
  const signatureY = vivid ? 157 : 159;
  doc.setDrawColor(...RUST_ORANGE);
  doc.setLineWidth(0.5);
  doc.line(centerX - 27, signatureY, centerX + 27, signatureY);

  doc.setFont('helvetica', 'bold');
  doc.setFontSize(11);
  doc.setTextColor(...RUST_DARK);
  doc.text('Daniel dos Santos', centerX, signatureY + 6, {align: 'center'});

  doc.setFont('helvetica', 'normal');
  doc.setFontSize(9);
  doc.setTextColor(...RUST_MUTED);
  doc.text("Instrutor — Let's Rust", centerX, signatureY + 12, {
    align: 'center',
  });
}

function drawFooter(doc, pageWidth, vivid) {
  const footerY = vivid ? 189 : 195;
  const footerLeft = vivid ? 42 : 20;
  const footerRight = vivid ? pageWidth - 45 : pageWidth - 20;

  doc.setFont('courier', 'normal');
  doc.setFontSize(7.5);
  doc.setTextColor(...RUST_MUTED);
  doc.text(`emitido em ${new Date().toLocaleString('pt-BR')}`, footerLeft, footerY);
  doc.setTextColor(...RUST_ORANGE);
  doc.text('$ cargo run --release', footerRight, footerY, {align: 'right'});
}

function drawCoverPage(doc, {
  backgroundDataUrl,
  ferrisDataUrl,
  studentName,
  completionDate,
  intro,
  highlight,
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
    vivid,
    centerX,
  });
  drawSignature(doc, centerX, vivid);
  drawFooter(doc, pageWidth, vivid);
}

export async function generateCertificatePdf({
  studentName,
  moduleName,
  completionDate,
}) {
  const [{jsPDF}, backgroundDataUrl, ferrisDataUrl] = await loadPdfAssets();

  const doc = new jsPDF({
    orientation: 'landscape',
    unit: 'mm',
    format: 'a4',
  });

  drawCoverPage(doc, {
    backgroundDataUrl,
    ferrisDataUrl,
    studentName,
    completionDate,
    intro: 'concluiu com êxito o módulo',
    highlight: moduleName,
  });

  return doc;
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

function drawContentHeader(doc, pageWidth, courseName) {
  doc.setFont('helvetica', 'bold');
  doc.setFontSize(16);
  doc.setTextColor(...RUST_ORANGE);
  doc.text('Conteúdo programático', 20, 24);

  doc.setFont('helvetica', 'normal');
  doc.setFontSize(10);
  doc.setTextColor(...RUST_MUTED);
  doc.text(courseName, 20, 31);

  doc.setDrawColor(...RUST_SOFT);
  doc.setLineWidth(0.5);
  doc.line(20, 34, pageWidth - 20, 34);
}

export async function generateCourseCertificatePdf({
  studentName,
  courseName,
  completionDate,
  modules,
}) {
  const [{jsPDF}, backgroundDataUrl, ferrisDataUrl] = await loadPdfAssets();

  const doc = new jsPDF({
    orientation: 'landscape',
    unit: 'mm',
    format: 'a4',
  });

  drawCoverPage(doc, {
    backgroundDataUrl,
    ferrisDataUrl,
    studentName,
    completionDate,
    intro: 'concluiu com êxito o curso',
    highlight: courseName,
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
    drawContentHeader(doc, pageWidth, courseName);
    y = 40;
  };

  startContentPage();

  for (const module of modules) {
    doc.setFont('helvetica', 'bold');
    doc.setFontSize(13);
    const titleLines = doc.splitTextToSize(
      stripMarkdown(module.name),
      contentWidth,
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
    y += titleHeight + 3;

    doc.setFont('helvetica', 'normal');
    doc.setFontSize(10);
    doc.setTextColor(...RUST_DARK);

    for (const block of syllabusBlocks) {
      if (y + block.height > bottomLimit) {
        startContentPage();
        doc.setFont('helvetica', 'normal');
        doc.setFontSize(10);
        doc.setTextColor(...RUST_DARK);
      }

      doc.text(block.lines, left + 2, y);
      y += block.height;
    }

    if (labBlock) {
      if (y + labBlock.height > bottomLimit) {
        startContentPage();
      }

      doc.setFont('courier', 'italic');
      doc.setFontSize(9);
      doc.setTextColor(...RUST_MUTED);
      doc.text(labBlock.lines, left + 2, y);
      y += labBlock.height;
    }

    y += 5;
  }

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

  return doc;
}
