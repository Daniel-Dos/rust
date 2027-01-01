import {themes as prismThemes} from 'prism-react-renderer';
import type {Config} from '@docusaurus/types';
import type * as Preset from '@docusaurus/preset-classic';

const config: Config = {
  title: "Let's Rust",
  tagline: 'Curso gratuito de Rust em português, do básico ao avançado',
  favicon: 'img/ferris.svg',

  future: {
    v4: true,
  },

  markdown: {
    mermaid: true,
  },

  themes: ['@docusaurus/theme-mermaid'],

  url: 'https://daniel-dos.github.io',
  baseUrl: '/rust/',

  organizationName: 'daniel-dos',
  projectName: 'rust',

  onBrokenLinks: 'throw',

  i18n: {
    defaultLocale: 'pt',
    locales: ['pt'],
    localeConfigs: {
      pt: {
        label: 'Português (Brasil)',
        direction: 'ltr',
        htmlLang: 'pt-BR',
        calendar: 'gregory',
      },
    },
  },

  plugins: [
    [
      require.resolve('@easyops-cn/docusaurus-search-local'),
      {
        hashed: true,
        language: ['pt'],
        indexDocs: true,
        indexPages: true,
        indexBlog: false,
        docsRouteBasePath: '/docs',
        highlightSearchTermsOnTargetPage: true,
        searchResultLimits: 10,
        searchResultContextMaxLength: 60,
        searchBarPosition: 'right',
        searchBarShortcutKeymap: 'mod+k',
        explicitSearchResultPath: true,
      },
    ],
  ],

  presets: [
    [
      'classic',
      {
        docs: {
          sidebarPath: './sidebars.ts',
        },
        blog: false,
        theme: {
          customCss: './src/css/custom.css',
        },
      } satisfies Preset.Options,
    ],
  ],

  themeConfig: {
    // Card social handmade (Ferris quadro-negro).
    image: 'img/ferris-social-card.png',
    colorMode: {
      defaultMode: 'light',
      respectPrefersColorScheme: true,
    },
    navbar: {
      title: "Let's Rust",
      logo: {
        alt: 'Ferris, o mascote do Rust',
        src: 'img/ferris.svg',
      },
      items: [
        {
          type: 'docSidebar',
          sidebarId: 'basicSidebar',
          position: 'left',
          label: 'Básico',
        },
        {
          type: 'docSidebar',
          sidebarId: 'middleSidebar',
          position: 'left',
          label: 'Intermediário',
        },
        {
          type: 'docSidebar',
          sidebarId: 'advancedSidebar',
          position: 'left',
          label: 'Avançado',
        },
        {
          to: '/extras',
          label: 'Extras',
          position: 'left',
        },
        {
          to: '/sobre',
          label: 'Sobre',
          position: 'right',
        },
        {
          href: 'https://github.com/daniel-dos/rust',
          label: 'GitHub',
          position: 'right',
        },
      ],
    },
    footer: {
      style: 'dark',
      links: [
        {
          title: 'Aprenda uma linguagem',
          items: [
            {
              label: 'Rust',
              to: '/docs/rust-basic/conteudo',
            },
            {
              label: 'Módulos extras',
              to: '/extras',
            },
          ],
        },
        {
          title: 'Ecossistema Rust',
          items: [
            {
              label: 'Site oficial',
              href: 'https://www.rust-lang.org/',
            },
            {
              label: 'The Rust Book',
              href: 'https://doc.rust-lang.org/book/',
            },
            {
              label: 'crates.io',
              href: 'https://crates.io/',
            },
          ],
        },
        {
          title: 'Mais',
          items: [
            {
              label: 'Sobre o curso e o autor',
              to: '/sobre',
            },
            {
              label: 'Como este curso foi feito',
              to: '/transparencia',
            },
            {
              label: 'Certificados',
              to: '/certificados',
            },
            {
              label: 'Instagram @letsrust.br',
              href: 'https://www.instagram.com/letsrust.br/',
              className: 'footer-icon-instagram',
            },
            {
              label: 'Blog',
              href: 'https://daniel-dos.github.io/danieldias/',
              className: 'footer-icon-blog',
            },
            {
              label: 'LinkedIn',
              href: 'https://www.linkedin.com/in/danieldiasds/',
              className: 'footer-icon-linkedin',
            },
            {
              label: 'GitHub',
              href: 'https://github.com/daniel-dos',
              className: 'footer-icon-github',
            },
            {
              label: 'Licença',
              to: '/licenca',
            },
            {
              label: 'Reportar erro',
              href: 'https://github.com/Daniel-Dos/rust/issues/new?template=errata.yml',
            },
          ],
        },
      ],
      copyright: `Copyright © ${new Date().getFullYear()} Daniel dos Santos. Built with Docusaurus.`,
    },
    prism: {
      theme: prismThemes.github,
      darkTheme: prismThemes.dracula,
      additionalLanguages: ['rust', 'bash', 'toml'],
    },
  } satisfies Preset.ThemeConfig,
};

export default config;
