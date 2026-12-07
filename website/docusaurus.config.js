// @ts-check
// The FiveRS documentation site. The pages are the Markdown files of ../docs,
// which GitHub also shows as they are; the release notes are in releases/.

import {themes as prismThemes} from 'prism-react-renderer';

const repo = 'https://github.com/Cs1pippo06/FiveRS';

/** @type {import('@docusaurus/types').Config} */
const config = {
  title: 'FiveRS',
  tagline: 'Rust scripts for FiveM servers',
  favicon: 'img/logo.svg',

  url: 'https://cs1pippo06.github.io',
  baseUrl: '/FiveRS/',
  organizationName: 'Cs1pippo06',
  projectName: 'FiveRS',
  trailingSlash: false,

  onBrokenLinks: 'throw',
  onBrokenAnchors: 'throw',

  // English first; other languages are added here with their translations.
  i18n: {
    defaultLocale: 'en',
    locales: ['en'],
  },

  markdown: {
    // .md files are plain Markdown, as GitHub reads them; only .mdx is MDX.
    format: 'detect',
    hooks: {
      onBrokenMarkdownLinks: 'throw',
    },
  },

  presets: [
    [
      'classic',
      /** @type {import('@docusaurus/preset-classic').Options} */
      ({
        docs: {
          path: '../docs',
          routeBasePath: 'docs',
          sidebarPath: './sidebars.js',
          editUrl: `${repo}/edit/main/`,
          showLastUpdateTime: false,
          // `next` is the documentation of the work not released yet.
          lastVersion: 'current',
          versions: {
            current: {label: '0.11', badge: false},
          },
        },
        blog: {
          path: 'releases',
          routeBasePath: 'releases',
          blogTitle: 'Releases',
          blogDescription: 'What changes in each FiveRS release',
          blogSidebarTitle: 'Releases',
          blogSidebarCount: 'ALL',
          showReadingTime: false,
          onInlineAuthors: 'ignore',
          onUntruncatedBlogPosts: 'ignore',
        },
        theme: {
          customCss: './src/css/custom.css',
        },
      }),
    ],
  ],

  themes: [
    [
      '@easyops-cn/docusaurus-search-local',
      /** @type {import('@easyops-cn/docusaurus-search-local').PluginOptions} */
      ({
        hashed: true,
        indexBlog: true,
        docsRouteBasePath: 'docs',
        docsDir: '../docs',
        blogRouteBasePath: 'releases',
        blogDir: 'releases',
        highlightSearchTermsOnTargetPage: true,
      }),
    ],
  ],

  themeConfig:
    /** @type {import('@docusaurus/preset-classic').ThemeConfig} */
    ({
      colorMode: {
        defaultMode: 'dark',
        respectPrefersColorScheme: true,
      },
      navbar: {
        title: 'FiveRS',
        logo: {
          alt: 'FiveRS',
          src: 'img/logo.svg',
        },
        items: [
          {type: 'docSidebar', sidebarId: 'docs', position: 'left', label: 'Docs'},
          {to: '/docs/natives', position: 'left', label: 'Natives'},
          {to: '/docs/from-lua', position: 'left', label: 'From Lua'},
          {to: '/releases', position: 'left', label: 'Releases'},
          {type: 'docsVersionDropdown', position: 'right'},
          {type: 'search', position: 'right'},
          {href: 'https://discord.gg/nQubfkTcus', label: 'Discord', position: 'right'},
          {href: repo, label: 'GitHub', position: 'right'},
        ],
      },
      footer: {
        style: 'dark',
        links: [
          {
            title: 'Run FiveRS',
            items: [
              {label: 'Installation', to: '/docs/server/installation'},
              {label: 'Configuration', to: '/docs/server/configuration'},
              {label: 'Compatibility', to: '/docs/reference/compatibility'},
            ],
          },
          {
            title: 'Write scripts',
            items: [
              {label: 'Your first script', to: '/docs/scripting/getting-started'},
              {label: 'From Lua to Rust', to: '/docs/from-lua'},
              {label: 'Natives', to: '/docs/natives'},
            ],
          },
          {
            title: 'Project',
            items: [
              {label: 'GitHub', href: repo},
              {label: 'Discord', href: 'https://discord.gg/nQubfkTcus'},
              {label: 'Releases', to: '/releases'},
              {label: 'Security', to: '/docs/server/security'},
            ],
          },
        ],
        copyright:
          'FiveRS is an independent project, not affiliated with or endorsed by Cfx.re or Rockstar Games. ' +
          'The SDK is licensed under MIT or Apache 2.0.',
      },
      prism: {
        theme: prismThemes.github,
        darkTheme: prismThemes.dracula,
        additionalLanguages: ['rust', 'toml', 'lua', 'powershell', 'bash'],
      },
    }),
};

export default config;
