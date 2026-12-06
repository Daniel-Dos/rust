import React from 'react';
import BrowserOnly from '@docusaurus/BrowserOnly';
import CodeBlock from '@theme/CodeBlock';
import useBaseUrl from '@docusaurus/useBaseUrl';

import MainInteractiveCodeSnippet, {getInitialCode} from './main';
import styles from './styles.module.css';

// Renderizado no HTML estático (antes do editor hidratar). Garante que o código
// dos laboratórios esteja legível mesmo sem JavaScript, com um aviso curto e um
// link para baixar o arquivo `.rs` original.
function StaticFallback({initialCode, src}) {
  const code = getInitialCode(initialCode, src);
  const fileUrl = useBaseUrl(src ? `/${src}` : '/');
  const fileName = src ? src.split('/').pop() : '';

  return (
    <div className={styles.staticFallback}>
      <p className={styles.staticNotice}>
        Carregando o editor interativo... Se ele não aparecer, use o código
        abaixo no seu projeto local com <code>cargo run</code>.
      </p>
      <CodeBlock language="rust" title="Código Fonte (Rust)">
        {code}
      </CodeBlock>
      {src && (
        <p className={styles.staticDownload}>
          <a href={fileUrl} download={fileName}>
            ⤓ Baixar {fileName}
          </a>
        </p>
      )}
    </div>
  );
}

export default function InteractiveCodeSnippetWrapper(props) {
  return (
    <BrowserOnly
      fallback={
        <StaticFallback initialCode={props.initialCode} src={props.src} />
      }>
      {() => <MainInteractiveCodeSnippet {...props} />}
    </BrowserOnly>
  );
}
