# Let's Rust

Curso intensivo de **Rust** em português, construído com
[Docusaurus](https://docusaurus.io/) e publicado no GitHub Pages.

🔗 **Site:** <https://daniel-dos.github.io/rust/>

## Sobre

O Let's Rust nasceu para ser um material direto ao ponto: teoria curta, exemplos
comentados e prática desde a primeira aula. O objetivo é levar o desenvolvedor
dos fundamentos da linguagem até a construção de serviços reais com Rust.

## Recursos

- **Trilhas** básica, intermediária e avançada no mesmo site.
- **Editor interativo** com destaque de sintaxe, numeração de linhas e execução
  de código via [Rust Playground](https://play.rust-lang.org/).
- **Laboratórios** organizados em abas, com arquivos `.rs` carregados
  diretamente de `static/code/`.
- **Certificado de conclusão em PDF** gerado no navegador, com nome do aluno,
  módulo e data de conclusão.
- **Progresso das aulas** salvo localmente, liberando o certificado apenas
  quando todas as aulas do módulo forem concluídas.
- Tema claro/escuro, layout responsivo e navegação por sidebar.
- 100% estático: sem login, sem banco de dados e sem backend.

## Status do conteúdo

| Trilha | Status |
| --- | --- |
| Básico | Módulo 01 completo; módulos 02–10 em produção |
| Intermediário | Em construção |
| Avançado | Em construção |

## Estrutura do projeto

```text
.
├── docs/
│   ├── rust-basic/          # trilha básica (10 módulos planejados)
│   ├── rust-middle/         # trilha intermediária (em construção)
│   └── rust-advanced/       # trilha avançada (em construção)
├── src/
│   ├── components/
│   │   ├── HomepageFeatures/    # seção de destaque da home
│   │   ├── LessonComplete/      # botão e barra de progresso das aulas
│   │   └── ModuleCertificate/   # formulário e geração do PDF
│   ├── lib/
│   │   ├── modules.js           # aulas exigidas por módulo
│   │   └── progress.js          # persistência do progresso no localStorage
│   ├── theme/
│   │   └── InteractiveCodeSnippet/  # editor de código com Prism
│   ├── css/custom.css           # identidade visual (paleta Rust)
│   └── pages/                   # homepage
├── static/
│   ├── code/                # exemplos .rs usados pelos laboratórios
│   └── img/                 # Ferris, arte do certificado e imagens do site
├── docusaurus.config.ts
├── sidebars.ts
└── package.json
```

## Requisitos

- [Node.js](https://nodejs.org/) 20 ou superior
- npm

## Desenvolvimento local

```bash
git clone https://github.com/Daniel-Dos/rust.git
cd rust
npm install
npm start
```

O site fica disponível em <http://localhost:3000/rust/>.

Se o Docusaurus reclamar de cache ou de módulos que acabaram de ser criados:

```bash
npm run clear
npm start
```

## Scripts

| Comando | Descrição |
| --- | --- |
| `npm start` | Inicia o servidor de desenvolvimento |
| `npm run build` | Gera o site estático em `build/` |
| `npm run serve` | Serve localmente o conteúdo de `build/` |
| `npm run clear` | Limpa caches e artefatos gerados |
| `npm run typecheck` | Verifica os tipos TypeScript |
| `npm run deploy` | Faz o deploy via script do Docusaurus |

## Certificado de conclusão

O certificado é gerado inteiramente no navegador, sem enviar dados para
servidores:

1. Em cada aula, o aluno usa o botão **“Marcar aula como concluída”**.
2. O progresso é salvo em `localStorage` na chave
   `lets-rust:progress:v1`.
3. Na página de conclusão, o componente `ModuleCertificate` verifica se todas
   as aulas do módulo foram marcadas.
4. Se estiver tudo concluído, o aluno informa o nome e baixa um **PDF A4
   paisagem** gerado com [jsPDF](https://github.com/parallax/jsPDF).
5. O certificado emitido fica salvo em `lets-rust:certificates:v1`, permitindo
   baixar novamente com a data original preservada.

O nome do aluno é guardado em `lets-rust:student-name`.

> Como não há backend, o progresso e o certificado ficam restritos àquele
> navegador. O certificado é uma declaração de conclusão do próprio aluno, sem
> validação externa.

### Adicionar o certificado a um novo módulo

1. Cadastre as aulas do módulo em `src/lib/modules.js`:

   ```js
   'rust-basic-module-2': {
     name: 'Módulo 02 — Controle de fluxo e coleções básicas',
     path: 'rust-basic/rust-module-2',
     lessons: [
       {id: '1-if-else', slug: 'if-else', title: 'if/else e match'},
       // ...
     ],
   },
   ```

2. Em cada aula, importe e renderize o `LessonComplete`:

   ```mdx
   import LessonComplete from '@site/src/components/LessonComplete';

   <LessonComplete
       moduleId="rust-basic-module-2"
       lessonId="1-if-else"
   />
   ```

3. Na página de conclusão, renderize o `ModuleCertificate`:

   ```mdx
   import ModuleCertificate from '@site/src/components/ModuleCertificate';

   <ModuleCertificate
       moduleId="rust-basic-module-2"
       moduleName="Módulo 02 — Controle de fluxo e coleções básicas"
   />
   ```

## Deploy

O deploy no GitHub Pages é automático via GitHub Actions a cada push na branch
`main` (veja `.github/workflows/deploy.yml`).

Para validar o build localmente antes:

```bash
npm run build
npm run serve
```

## Créditos

- Mascote [Ferris](https://rustacean.net/), criado por Karen Rustad Tölva e
  disponibilizado sob CC0.
- Estrutura inspirada no curso [Let's Go](https://github.com/raywall/go).
- Execução de código nos exemplos via
  [Rust Playground](https://play.rust-lang.org/).
