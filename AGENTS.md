# Let's Rust — Instruções do Projeto

Curso intensivo de Rust em português do Brasil, construído com **Docusaurus 3.10.2**, **React 19** e **TypeScript**. O site é estático e publicado no GitHub Pages em `/rust/`.

## Comandos

| Comando | Uso |
| --- | --- |
| `npm ci` | Instala dependências de forma reproduzível |
| `npm start` | Servidor de desenvolvimento com hot reload |
| `npm run build` | Gera o site estático em `build/` |
| `npm run serve` | Serve o build localmente |
| `npm run typecheck` | Executa o TypeScript (`tsc`) |
| `npm run clear` | Limpa cache do Docusaurus |

Requisitos: **Node.js 20+**.

Sempre valide mudanças com:

```bash
npm run typecheck
npm run build
```

O `docusaurus.config.ts` usa `onBrokenLinks: 'throw'`; links quebrados derrubam o build.

## Estrutura

```text
docs/
├── rust-basic/          # trilha básica (Módulo 01 completo; 02–10 em construção)
├── rust-middle/         # trilha intermediária
└── rust-advanced/       # trilha avançada
src/
├── components/
│   ├── LessonComplete/  # botão “Marcar aula como concluída”
│   └── ModuleCertificate/ # certificado PDF do módulo
├── lib/
│   ├── modules.js       # aulas de cada módulo (progresso/certificado)
│   └── progress.js      # persistência em localStorage
└── theme/
    └── InteractiveCodeSnippet/ # editor interativo + fallback + tema Chaos
static/
└── code/                # arquivos .rs usados pelos snippets
```

`build/` e `.docusaurus/` são gerados. **Não edite esses diretórios.**

## Convenções de conteúdo

- Idioma: **pt-BR**, tom direto, didático e sem jargão desnecessário.
- Frontmatter das aulas: `sidebar_position` e `sidebar_label`.
- Cada aula termina com:

  ```mdx
  <LessonComplete
      moduleId="rust-basic-module-1"
      lessonId="5-variaveis-tipos"
  />
  ```

- A página de conclusão do módulo renderiza `<ModuleCertificate ... />` com `moduleId` e `moduleName`.
- Use links relativos entre aulas (`./5-variaveis-tipos.md`).
- Blocos de código com `showLineNumbers`; exemplos completos, compiláveis e comentados quando necessário.
- Referência de Rust do curso: **Rust 1.100** e **edition 2024**. Confirme APIs e comportamento antes de afirmar.
- Não duplique tópicos entre módulos. A ementa em `docs/rust-basic/conteudo.md` deve refletir o que está realmente nas aulas.
- Sinalize conteúdo avançado com `:::info[...]` quando for apenas uma amostra visual.
- Exercícios devem ter objetivo, tarefas, critérios de aceite, dicas e solução.
- Acessibilidade: `alt` em imagens, contraste adequado, alternativa textual para conteúdo interativo e linguagem inclusiva.

## Snippets interativos

Use o componente `InteractiveCodeSnippet`:

```mdx
<InteractiveCodeSnippet
    src="code/mod1/hello-world.rs"
    allowExecute={true}
    allowEdit={true} />
```

Regras:

- O arquivo `.rs` fica em `static/code/...`.
- O `src` é relativo a `static/` e é carregado em build via `raw-loader`.
- A execução usa a API do Rust Playground.
- O componente tem fallback estático (código visível sem JavaScript) e tema **Chaos** no modo escuro. Preserve o tema claro.
- Código novo de exemplo deve ser pequeno, compilável e focado no conceito da aula.

## Imagens didáticas

Use o componente `LessonFigure` em páginas MDX:

```mdx
import LessonFigure from '@site/src/components/LessonFigure';

<LessonFigure
    name="seguranca"
    alt="Descrição objetiva da cena e do conceito."
    caption="Legenda curta que conecta a imagem ao aprendizado."
/>
```

Regras:

- As versões usadas pelo site ficam em `static/img/ferris/web/` (`.webp`); os PNGs são mantidos como fonte.
- `alt` é obrigatório e deve descrever a imagem e o conceito, não apenas “Ferris”.
- `name` aceita: `seguranca`, `rapido`, `corrida`, `owner`, `quadro-negro`, `lifetimes`, `match`, `erros`, `cargo` e `lab`.
- `size` aceita `full`, `medium` (padrão) e `small`.
- `align` aceita `center` (padrão), `right` e `left`; use `right` para colocar a imagem ao lado do texto.
- A imagem é carregada com `loading="lazy"` e `decoding="async"`.
- Use imagens quando elas realmente ajudarem a explicar o conceito; não sobrecarregue a aula.

## Como adicionar um módulo

1. Crie `docs/rust-basic/rust-module-N/_category_.json`.
2. Crie `index.md` com objetivos, conteúdo e laboratório.
3. Crie as aulas numeradas.
4. Adicione `<LessonComplete>` em cada aula.
5. Crie a página de conclusão com `<ModuleCertificate>`.
6. Cadastre o módulo e as aulas em `src/lib/modules.js` (necessário para progresso e certificado). Preencha também `published`, `syllabus` e `lab`; o certificado do curso usa esses dados.
7. Adicione os arquivos `.rs` em `static/code/modN/`.
8. Atualize `docs/rust-basic/conteudo.md`.
9. Rode `npm run typecheck` e `npm run build`.

## Git

- **Nunca** execute `git commit`, `git push` ou `git tag` sem autorização explícita do usuário.
- Prefira deixar as alterações no working tree e pedir revisão antes de publicar.
- Não commite segredos, tokens ou credenciais.
- Não altere `build/` nem `.docusaurus/`.

## Subagentes recomendados

- **Conteúdo, didática e revisão de aulas** → `especialista-cursos-rust` (global).
- **Implementação de código/componentes** → `engenheiro-software`.
- **Revisão independente pós-implementação** → `revisor-codigo`.
- **Documentação e arquivamento OpenSpec** → `escritor-documentacao`.

O `especialista-cursos-rust` cuida da qualidade didática e editorial; mudanças de componente, build ou infraestrutura devem passar pelo engenheiro responsável.

## Definition of Done

- [ ] `npm run typecheck` passa.
- [ ] `npm run build` passa.
- [ ] Nenhum link quebrado.
- [ ] Conteúdo consistente com a ementa e o módulo anterior/próximo.
- [ ] Exemplos de código compilam.
- [ ] Acessibilidade básica verificada.
- [ ] Nenhum commit ou push sem consentimento do usuário.
