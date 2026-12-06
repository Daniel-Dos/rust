import React from 'react';
import BrowserOnly from '@docusaurus/BrowserOnly';

import ModuleCertificate from './main';

export default function ModuleCertificateWrapper(props) {
  return (
    <BrowserOnly fallback={<div>Carregando certificado...</div>}>
      {() => <ModuleCertificate {...props} />}
    </BrowserOnly>
  );
}
