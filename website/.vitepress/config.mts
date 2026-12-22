import { defineConfig } from 'vitepress'

export default defineConfig({
  title: 'Vienna',
  description:
    'Your life. Your data. Your AI. — an open-source, local-first personal AI agent for your terminal.',
  base: '/vienna/',
  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: '/vienna/logo.svg' }],
  ],
  themeConfig: {
    logo: { src: '/logo.svg', width: 28, height: 28 },
    siteTitle: 'Vienna',
    nav: [
      { text: 'Features', link: '/features' },
      { text: 'Installation', link: '/installation' },
      { text: 'Getting Started', link: '/getting-started' },
      { text: 'Docs', link: '/docs/' },
      { text: 'CLI Reference', link: '/cli' },
      { text: 'Architecture', link: '/architecture' },
      { text: 'Privacy', link: '/privacy' },
      { text: 'Contributing', link: '/contributing' },
      { text: 'Changelog', link: '/changelog' },
    ],
    sidebar: {
      '/docs/': [
        {
          text: 'Guide',
          items: [
            { text: 'Introduction', link: '/docs/' },
            { text: 'Installation', link: '/docs/installation' },
            { text: 'Configuration', link: '/docs/configuration' },
            { text: 'Commands', link: '/docs/commands' },
            { text: 'Chat & the Agent', link: '/docs/chat' },
            { text: 'Email', link: '/docs/email' },
            { text: 'Calendar', link: '/docs/calendar' },
            { text: 'Web Research', link: '/docs/web-research' },
            { text: 'Profile', link: '/docs/profile' },
          ],
        },
        {
          text: 'Reference',
          items: [
            { text: 'Architecture', link: '/docs/architecture' },
            { text: 'Privacy', link: '/docs/privacy' },
            { text: 'Security', link: '/docs/security' },
            { text: 'Development', link: '/docs/development' },
            { text: 'Troubleshooting', link: '/docs/troubleshooting' },
            { text: 'FAQ', link: '/docs/faq' },
            { text: 'Contributing', link: '/docs/contributing' },
          ],
        },
      ],
    },
    socialLinks: [
      { icon: 'github', link: 'https://github.com/live-by-unix/vienna' },
    ],
    footer: {
      message: 'BSD-3-Clause · No telemetry · Local-first',
      copyright: 'Copyright © live-by-unix',
    },
  },
})
