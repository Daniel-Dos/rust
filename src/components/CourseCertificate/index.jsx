import React from 'react';
import BrowserOnly from '@docusaurus/BrowserOnly';

import CourseCertificate from './main';

export default function CourseCertificateWrapper(props) {
  return (
    <BrowserOnly fallback={<div>Carregando certificado do curso...</div>}>
      {() => <CourseCertificate {...props} />}
    </BrowserOnly>
  );
}
