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

export function formatCertificateDate(isoDate) {
  return new Date(isoDate).toLocaleDateString('pt-BR', {
    day: '2-digit',
    month: 'long',
    year: 'numeric',
  });
}

export function buildCertificateFileName(studentName, moduleId) {
  const slug = studentName
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
  return `certificado-${moduleId}${slug ? `-${slug}` : ''}.pdf`;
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

export async function generateCertificatePdf({
  studentName,
  moduleName,
  completionDate,
}) {
  // Importado sob demanda: o jsPDF só é baixado quando o aluno gera o PDF.
  const [{jsPDF}, backgroundDataUrl, ferrisDataUrl] = await Promise.all([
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

  const doc = new jsPDF({
    orientation: 'landscape',
    unit: 'mm',
    format: 'a4',
  });

  const pageWidth = doc.internal.pageSize.getWidth();
  const pageHeight = doc.internal.pageSize.getHeight();
  const centerX = pageWidth / 2;
  const vivid = Boolean(backgroundDataUrl);

  if (vivid) {
    // Arte ilustrada em página inteira (já inclui moldura, engrenagens e Ferris).
    doc.addImage(backgroundDataUrl, 'JPEG', 0, 0, pageWidth, pageHeight);
  } else {
    drawClassicBackground(doc, pageWidth, pageHeight, centerX);
    if (ferrisDataUrl) {
      doc.addImage(ferrisDataUrl, 'PNG', 19, 17, 32, 21.4);
    }
  }

  // Identidade do curso no canto superior direito.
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

  // Faixa central com o título.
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

  // Corpo do certificado.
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
  doc.text('concluiu com êxito o módulo', centerX, y, {align: 'center'});

  y += 13;
  doc.setFont('helvetica', 'bold');
  doc.setFontSize(17);
  doc.setTextColor(...RUST_ORANGE);
  const moduleLines = doc.splitTextToSize(moduleName, 210);
  doc.text(moduleLines, centerX, y, {align: 'center'});
  y += (moduleLines.length - 1) * 8.5 + 13;

  doc.setFont('courier', 'normal');
  doc.setFontSize(11);
  doc.setTextColor(...RUST_MUTED);
  doc.text(
    `Concluído em ${formatCertificateDate(completionDate)}`,
    centerX,
    y,
    {align: 'center'},
  );

  // Assinatura.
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

  // Rodapé estilo terminal.
  const footerY = vivid ? 189 : 195;
  const footerLeft = vivid ? 42 : 20;
  const footerRight = vivid ? pageWidth - 45 : pageWidth - 20;

  doc.setFont('courier', 'normal');
  doc.setFontSize(7.5);
  doc.setTextColor(...RUST_MUTED);
  doc.text(`emitido em ${new Date().toLocaleString('pt-BR')}`, footerLeft, footerY);
  doc.setTextColor(...RUST_ORANGE);
  doc.text('$ cargo run --release', footerRight, footerY, {align: 'right'});

  return doc;
}
