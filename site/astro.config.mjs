// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import product from './product.config.mjs';
import redirects from './src/data/redirects.json' with { type: 'json' };

export default defineConfig({
  site: product.site,
  trailingSlash: 'always',
  // Keep -- and quotes as typed: option names such as --check must never become dashes.
  markdown: { smartypants: false },
  // Old addresses that have no page of their own now. src/data/old-addresses.txt lists every old address; scripts/check.mjs fails if one no longer resolves.
  redirects: Object.fromEntries(Object.entries(redirects).map(([from, to]) => [from.replace(/\/$/, ''), to])),
  integrations: [
    starlight({
      title: product.name,
      description: product.description,
      logo: { light: `./themes/${product.theme}/mark-light.svg`, dark: `./themes/${product.theme}/mark-dark.svg`, alt: product.logoAlt },
      favicon: product.favicon,
      social: product.social,
      customCss: ['./src/styles/scheme.css', `./themes/${product.theme}/theme.css`, './src/styles/brand.css'],
      pagination: false,
      disable404Route: true,
      lastUpdated: false,
      sidebar: product.sidebar,
      components: {
        Head: './src/components/Head.astro',
        Header: './src/components/Header.astro',
        SocialIcons: './src/components/Repository.astro',
        Footer: './src/components/Footer.astro',
        MarkdownContent: './src/components/MarkdownContent.astro',
      },
      head: product.head ?? [],
    }),
  ],
});
