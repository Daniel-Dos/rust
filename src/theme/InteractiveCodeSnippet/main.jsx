import React, {useState, useLayoutEffect, useRef, useId} from 'react';
import styles from './styles.module.css';

import Editor from 'react-simple-code-editor';
import Prism from 'prismjs';

import 'prismjs/components/prism-rust';
import {usePrismTheme} from '@docusaurus/theme-common';

// API oficial do Rust Playground. Executa apenas a biblioteca padrão e um
// conjunto de crates populares — suficiente para os exemplos do curso.
const PLAYGROUND_URL = 'https://play.rust-lang.org/execute';
const REQUEST_TIMEOUT_MS = 20000;

function getInitialCode(initialCode, src) {
  if (src) {
    try {
      return require(`!raw-loader!@site/static/${src}`).default;
    } catch (e) {
      console.error(`Falha ao carregar o arquivo durante o build: ${src}`, e);
      return `// Erro ao carregar ${src}.`;
    }
  }
  return initialCode || '';
}

export default function InteractiveCodeSnippet({
  initialCode,
  src,
  fileName = 'main.rs',
  allowExecute = true,
  allowEdit = true,
}) {
  const [code, setCode] = useState(() => getInitialCode(initialCode, src));
  const prismTheme = usePrismTheme();
  const textareaRef = useRef(null);
  const editorId = useId();

  const [output, setOutput] = useState('');
  const [error, setError] = useState('');
  const [isLoading, setIsLoading] = useState(false);
  const [isEditable, setIsEditable] = useState(false);
  const [copyText, setCopyText] = useState('⎘ Copiar');

  useLayoutEffect(() => {
    const textarea = textareaRef.current;
    if (!textarea) {
      return;
    }

    const resize = () => {
      requestAnimationFrame(() => {
        if (textarea.offsetHeight > 0) {
          textarea.style.height = 'auto';
          textarea.style.height = `${textarea.scrollHeight}px`;
        }
      });
    };

    resize();
    const observer = new ResizeObserver(resize);
    observer.observe(textarea);

    return () => {
      observer.disconnect();
    };
  }, [code]);

  const handleRun = async () => {
    setIsLoading(true);
    setOutput('');
    setError('');

    const controller = new AbortController();
    const timeout = setTimeout(() => controller.abort(), REQUEST_TIMEOUT_MS);

    try {
      const response = await fetch(PLAYGROUND_URL, {
        method: 'POST',
        headers: {'Content-Type': 'application/json'},
        signal: controller.signal,
        body: JSON.stringify({
          channel: 'stable',
          mode: 'debug',
          edition: '2021',
          crateType: 'bin',
          tests: false,
          backtrace: false,
          code: code,
        }),
      });

      if (!response.ok) {
        const errorText = await response.text();
        throw new Error(`API do Playground (${response.status}): ${errorText}`);
      }

      const result = await response.json();

      if (result.success) {
        setOutput(result.stdout || '(o programa não produziu saída)');
      } else {
        setError(result.stderr || 'Falha ao compilar ou executar o código.');
      }
    } catch (err) {
      if (err.name === 'AbortError') {
        setError('Tempo esgotado ao falar com o Rust Playground. Tente novamente.');
      } else {
        setError(
          `Falha na comunicação com o ambiente de execução: ${err.message}\n\n` +
            'Você ainda pode copiar ou baixar o código e executá-lo localmente.',
        );
      }
    } finally {
      clearTimeout(timeout);
      setIsLoading(false);
    }
  };

  const handleCopy = () => {
    navigator.clipboard
      .writeText(code)
      .then(() => {
        setCopyText('✓ Copiado!');
        setTimeout(() => setCopyText('⎘ Copiar'), 2000);
      })
      .catch((err) => {
        console.error('Falha ao copiar código: ', err);
      });
  };

  const handleDownload = () => {
    const blob = new Blob([code], {type: 'text/plain;charset=utf-8'});
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = fileName;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
  };

  return (
    <div className={styles.snippetContainer}>
      <div className={styles.codeWrapper}>
        <div className={styles.codeHeader}>Código Fonte (Rust)</div>
        <Editor
          value={code}
          onValueChange={(newCode) => setCode(newCode)}
          highlight={(source) => Prism.highlight(source, Prism.languages.rust, 'rust')}
          padding={16}
          textareaId={editorId}
          style={prismTheme}
          className={styles.codeEditor}
          readOnly={!allowEdit || !isEditable}
        />
      </div>

      <div className={styles.commandsWrapper}>
        {allowExecute && (
          <button
            type="button"
            onClick={handleRun}
            disabled={isLoading}
            className={styles.commandButton}>
            ▶ {isLoading ? 'Executando...' : 'Run'}
          </button>
        )}
        {allowEdit && (
          <button
            type="button"
            onClick={() => setIsEditable(!isEditable)}
            className={styles.commandButton}>
            {isEditable ? '✓ Pronto' : '✎ Editar'}
          </button>
        )}
        <button type="button" onClick={handleCopy} className={styles.commandButton}>
          {copyText}
        </button>
        <button type="button" onClick={handleDownload} className={styles.commandButton}>
          ⤓ Download
        </button>
      </div>

      {(isLoading || output || error) && (
        <div className={styles.previewWrapper}>
          <div className={styles.previewHeader}>Resultado</div>
          {isLoading && <div className={styles.loading}>Aguardando...</div>}
          {output && <pre className={styles.output}>{output}</pre>}
          {error && <pre className={styles.error}>{error}</pre>}
        </div>
      )}
    </div>
  );
}
