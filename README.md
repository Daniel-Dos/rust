# Let's Rust

Curso intensivo de **Rust** para desenvolvedores, construído com
[Docusaurus](https://docusaurus.io/).

Site publicado em: <https://daniel-dos.github.io/rust/>

## Estrutura

```
docs/
├── rust-basic/      # trilha básica (10 módulos)
├── rust-middle/     # trilha intermediária (em construção)
└── rust-advanced/   # trilha avançada (em construção)
src/
├── components/      # componentes da homepage
├── css/custom.css   # identidade visual (paleta Rust)
└── pages/           # homepage
static/img/          # Ferris e demais imagens
```

## Desenvolvimento local

```bash
npm install
npm start
```

O servidor de desenvolvimento abre em <http://localhost:3000/rust/>.

## Build

```bash
npm run build
```

O conteúdo estático é gerado em `build/`.

## Deploy

O deploy no GitHub Pages é automático via GitHub Actions a cada push na branch
`main` (veja `.github/workflows/deploy.yml`).

## Créditos

- Mascote [Ferris](https://rustacean.net/), criado por Karen Rustad Tölva e
  disponibilizado sob CC0.
- Estrutura inspirada no curso [Let's Go](https://github.com/raywall/go).
