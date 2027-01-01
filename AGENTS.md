# Let's Rust: Instruções do Projeto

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
├── rust-basic/          # trilha básica (Módulos 01 a 10 completos)
├── rust-middle/         # trilha intermediária
├── rust-advanced/       # trilha avançada
└── rust-extra/          # módulos extras (IA em Rust com Rig, em construção)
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

- A página de conclusão do módulo renderiza `<ModuleCertificate ... />` com `moduleId` e `moduleName`, e **não** recebe `<LessonComplete>` nem entra em `lessons`.
- Use links relativos entre aulas (`./5-variaveis-tipos.md`).
- Todo bloco de código em MDX deve abrir com `showLineNumbers`, como nos Módulos 01 e 02: `rust showLineNumbers`, `bash showLineNumbers`, `toml showLineNumbers`. As únicas exceções são saídas de programa em `text`, que não recebem numeração, e diagramas em blocos `mermaid`.
- Exemplos completos, compiláveis e comentados quando necessário.
- Referência de Rust do curso: **Rust 1.100** e **edition 2024**. Antes de afirmar APIs, comportamento, mensagens de erro ou saídas, consulte as fontes oficiais na versão de referência:
  - [Rust Book](https://doc.rust-lang.org/book/): linguagem, capítulos conceituais e exemplos;
  - [Rust Edition Guide](https://doc.rust-lang.org/stable/edition-guide/): o que muda em cada edition, incluindo a edition 2024 (migração, palavras-chave e mudanças de semântica);
  - documentação de `std`, `cargo` e `rustc`.

  Não confie apenas na memória.
- Registre no parecer ou na resposta quais trechos do Book, do Edition Guide ou da documentação foram consultados para validar o conteúdo.
- Não duplique tópicos entre módulos. A ementa em `docs/rust-basic/conteudo.md` deve refletir o que está realmente nas aulas.
- Sinalize conteúdo avançado com `:::info[...]` quando for apenas uma amostra visual.
- Exercícios devem ter objetivo, tarefas, critérios de aceite, dicas e solução.
- O laboratório é **opcional** e não bloqueia o certificado. Cadastre-o em `src/lib/modules.js` com `optional: true`; as aulas regulares continuam obrigatórias.
- Acessibilidade: `alt` em imagens, contraste adequado, alternativa textual para conteúdo interativo e linguagem inclusiva.

## Público e tom

O curso é para quem **já programa** (Java, Go, TypeScript, Python, C# e afins), não para quem está aprendendo a programar.

- Presuma familiaridade com variáveis, funções, laços, coleções, classes/structs e controle de fluxo. Faça recapitulações curtas apenas quando o comportamento do Rust divergir.
- Priorize o que é específico de Rust: ownership, borrowing, pattern matching, enums com dados, tratamento de erros, traits, generics e concorrência. Não gaste uma seção explicando o que é um `for`.
- Use comparações com Java/Go para ancorar o aprendizado (por exemplo, "em Java, ...; em Rust, ..."), sem transformar a aula em um comparativo.
- Tom direto, exemplos mínimos e prática imediata. Evite repetição, parágrafos longos e exemplos que só existem para preencher espaço.
- Cada aula deve ter um conceito principal, um exemplo compilável e um erro comum. Se um trecho puder ser cortado sem perda de compreensão, corte.
- Mantenha profundidade suficiente para o leitor entender o modelo de Rust, não para ensinar a programar.

## Módulo extra de IA em Rust com Rig

O módulo extra fica em `docs/rust-extra/ia/` e tem sua própria página em
`/extras`. A skill específica é `rust-course-ai`. Regras:

- **Rig apenas**, na versão atual **0.48.0**, fixada no `Cargo.toml` das aulas
  (`rig = "=0.48.0"`). Não criar trilha paralela com `async-openai` ou
  `reqwest` na mão. O Rig é pré-1.0: antes de afirmar API, consulte o README do
  repositório, `docs.rs/rig/<versão>` e as crates companion (`rig-sqlite`,
  `rig-postgres`, `rig-fastembed`, `rig-rmcp`, `rig-memory`, `rig-cassette`).
- **Rust:** no módulo de IA, use a versão estável mais recente do Rust, com
  edition 2024, e não crie `rust-toolchain.toml` nem fixe toolchain. Fixe
  apenas as crates no `Cargo.toml`.
- **Testes:** toda aula de código de IA inclui teste que roda sem Ollama e sem
  chave. Use `rig::test_utils` (feature `test-utils`) para clientes HTTP falsos,
  respostas roteirizadas, embeddings e ferramentas de teste, e `rig-cassette`
  para gravar e reproduzir trocas HTTP com o provedor na integração e na CI.
- **Provedor padrão:** Ollama local com `gemma4:e2b`. DeepSeek e outros
  provedores do Rig são opcionais, com chave do aluno em variável de ambiente.
  Nenhuma chave no repositório. A CI usa `rig-cassette` para testar sem rede e
  sem chave.
- **Projeto condutor:** `estante`, CLI local para perguntar aos próprios
  arquivos Markdown e PDF com fonte citada. Evolução incremental e simples, sem
  servidor, autenticação ou banco externo; vector store local com `rig-sqlite`.
- **Comparações:** o aluno já programa em Java e Go. Compare com Spring AI e
  LangChain4j, no lado Java, e com LangChainGo, Genkit Go e Eino, no lado Go,
  em seção curta, sem virar tutorial dessas linguagens. "IA sem Python" é
  argumento secundário, nunca título.
- **Livros de referência:** leia os capítulos relevantes de
  `/media/daniel/DanielDias-jogos/backup/Book/IA/AI Engineering.pdf`
  (Chip Huyen, 2025), que é a base conceitual principal, e de
  `/media/daniel/DanielDias-jogos/backup/Book/IA/Inteligência Artificial (Peter Norvig, Stuart Russell).pdf`
  (3ª edição, 2013), usado apenas para o vocabulário clássico de agente,
  ambiente, racionalidade e PEAS (capítulos 1 e 2). Escreva com palavras
  próprias, sem copiar trechos, e cite capítulo e seção em "Para se aprofundar".
  Registre no parecer os capítulos consultados.
- **Snippets de IA:** o Playground não tem Rig, crates externas, rede nem
  chave. Código de IA no MDX fica estático (`allowExecute={false}`) e precisa
  compilar em projeto Cargo à parte; a saída esperada pode ir em `text`.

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
- Exemplos que dependem de crates externas, rede ou chave, como Rig e Ollama, não rodam no Playground: use snippet estático (`allowExecute={false}`) e valide o código em projeto Cargo separado.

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

- As versões usadas pelo site ficam em `static/img/ferris/web/` (`.webp`); os PNGs são mantidos como fonte. As imagens do módulo de IA ficam em `static/img/ia/web/` (`.webp`); os JPGs originais ficam em `static/img/ia/`.
- `alt` é obrigatório e deve descrever a imagem e o conceito, não apenas “Ferris”.
- `name` aceita: `axum`, `seguranca`, `rapido`, `corrida`, `owner`, `quadro-negro`, `lifetimes`, `match`, `erros`, `cargo`, `lab`, `ia`, `estante`, `rag`, `mcp` e `embarcado`.
- `size` aceita `full`, `medium` (padrão) e `small`.
- `align` aceita `center` (padrão), `right` e `left`; use `right` para colocar a imagem ao lado do texto.
- A imagem é carregada com `loading="lazy"` e `decoding="async"`.
- Use imagens quando elas realmente ajudarem a explicar o conceito; não sobrecarregue a aula.

## Como adicionar um módulo

Antes de escrever qualquer aula, consulte o [Rust Book](https://doc.rust-lang.org/book/), o [Rust Edition Guide](https://doc.rust-lang.org/stable/edition-guide/) e a documentação oficial na versão de referência (Rust 1.100, edition 2024):

- levante os capítulos e seções que cobrem o tema e confirme APIs, comportamento e mensagens;
- verifique no Edition Guide se o comportamento depende da edition. Mudanças de palavra-chave, captura de variáveis em closures, escopo de temporários em `if let` e recursos parecidos precisam ser explicados no contexto da edition 2024;
- compare o escopo com a ementa de `docs/rust-basic/conteudo.md` e com a entrada em `src/lib/modules.js`. O módulo deve entregar o conteúdo proposto ou uma melhoria justificada;
- se o escopo mudar durante a produção, atualize ementa, `modules.js` e README no mesmo trabalho;
- registre no parecer quais capítulos ou trechos oficiais foram usados.

1. Crie `docs/rust-basic/rust-module-N/_category_.json`.
2. Crie `index.md` com objetivos, conteúdo e laboratório.
3. Crie as aulas numeradas.
4. Adicione `<LessonComplete>` em cada aula de conteúdo e no laboratório.
5. Crie a página de conclusão com `<ModuleCertificate>` (sem `<LessonComplete>`: a conclusão não é uma aula do progresso).
6. Cadastre o módulo em `src/lib/modules.js`. Liste em `lessons` **apenas as aulas de conteúdo e o laboratório**, nunca a página de conclusão: `total`, `completedCount` e `isComplete` são calculados a partir dessa lista. Marque o laboratório com `optional: true` e preencha `published`, `syllabus` e `lab`; o certificado do curso usa esses dados.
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

O `especialista-cursos-rust` cuida da qualidade didática e editorial e carrega a skill `rust-course-ai` em tarefas do módulo extra de IA; mudanças de componente, build ou infraestrutura devem passar pelo engenheiro responsável.

## Definition of Done

- [ ] `npm run typecheck` passa.
- [ ] `npm run build` passa.
- [ ] Nenhum link quebrado.
- [ ] Conteúdo consistente com a ementa e o módulo anterior/próximo.
- [ ] Exemplos de código compilam.
- [ ] Todo bloco de código em MDX usa `showLineNumbers`, exceto saídas em `text` e diagramas `mermaid`.
- [ ] APIs, comportamento e mensagens conferidos no Rust Book, no Edition Guide e na documentação oficial.
- [ ] Em aula de IA: versão do Rig fixada, provedor padrão Ollama local (`gemma4:e2b`), nenhuma chave real, livros citados por capítulo e seção e snippet estático quando depender de Rig ou rede.
- [ ] Módulo aderente à ementa (`conteudo.md`) e à entrada de `modules.js`.
- [ ] Texto adequado a quem já programa, sem tutorial de conceitos universais.
- [ ] Acessibilidade básica verificada.
- [ ] Nenhum commit ou push sem consentimento do usuário.
