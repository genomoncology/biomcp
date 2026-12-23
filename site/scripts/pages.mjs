// The docs pages, their routes and front matter, read from src/content/docs.
import fs from 'node:fs';
import path from 'node:path';
import YAML from 'yaml';
import product from '../product.config.mjs';
import { exampleMarkdown, fileMarkdown } from '../src/lib/examples.mjs';
import productComponents from '../src/lib/markdown-components.mjs';
import { fact } from '../src/lib/facts.mjs';
import { markdownRoute } from '../src/lib/markdown-route.mjs';

export const DOCS = path.resolve('src/content/docs');

export function pages() {
  const out = [];
  const walk = (dir) => {
    for (const f of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, f.name);
      if (f.isDirectory()) walk(p);
      else if (/\.mdx?$/.test(f.name) && f.name !== '404.mdx') out.push(page(p));
    }
  };
  walk(DOCS);
  return out.sort((a, b) => a.route.localeCompare(b.route));
}

// The pages llms.txt lists: guides, Answers and sources, and the spine, whose last entry is the command list.
export const inIndex = (p) => product.spine.includes(p.slug) || !product.notIndexed.includes(p.slug.split('/')[0]);

function page(file) {
  const raw = fs.readFileSync(file, 'utf8');
  const m = raw.match(/^---\n([\s\S]*?)\n---\n?/);
  const data = m ? YAML.parse(m[1]) : {};
  const body = m ? raw.slice(m[0].length) : raw;
  let slug = path.relative(DOCS, file).replace(/\.mdx?$/, '').toLowerCase();
  slug = slug === 'index' ? '' : slug.replace(/\/index$/, '');
  const route = slug ? `/${slug}/` : '/';
  return { file, slug, route, twin: markdownRoute(route), data, body, frontmatter: m ? m[1] : '' };
}

// The page body as plain Markdown: each component becomes its text. Code blocks and inline code
// pass through unchanged. A component with no handler fails, so the Markdown twins and
// llms-full.txt never carry a raw tag; give a new component a handler in
// src/lib/markdown-components.mjs (product components) or here (shared components).
const wrapper = (title) => (a) => (a[title] ? `**${a[title]}**\n\n` : '');
const SHARED = {
  Example: (a) => exampleMarkdown(a.id, a.lines ? Number(a.lines) : undefined),
  ExampleFile: (a) => fileMarkdown(a.id, a.file, a.lang),
  Fact: (a) => fact(a.k),
  // Starlight's layout components keep their titles and drop their frames.
  Aside: wrapper('title'), Tabs: wrapper(), TabItem: wrapper('label'), Steps: wrapper(), CardGrid: wrapper(), Card: wrapper('title'), Hero: wrapper('title'),
  LinkCard: (a) => `[${a.title}](${a.href})${a.description ? `: ${a.description}` : ''}\n\n`,
  Badge: (a) => a.text ?? '',
};
const HANDLERS = { ...SHARED, ...productComponents };

// The attributes of one tag: name="text", name='text', name={expression} or a bare name.
function attributes(text) {
  const out = {};
  for (const m of text.matchAll(/([A-Za-z_][\w-]*)(?:=(?:"([^"]*)"|'([^']*)'|\{([^}]*)\}))?/g)) {
    let v = m[2] ?? m[3] ?? m[4] ?? true;
    if (m[4] !== undefined) v = v.trim().replace(/^(['"`])([\s\S]*)\1$/, '$2');
    out[m[1]] = v;
  }
  return out;
}

const TAG = /<(\/?)([A-Z][A-Za-z0-9]*)((?:\s+[A-Za-z_][\w-]*(?:=(?:"[^"]*"|'[^']*'|\{[^}]*\}))?)*)\s*(\/?)>/g;

function renderComponents(text) {
  return text.replace(TAG, (tag, close, name, attrs, _selfClose, offset) => {
    const h = HANDLERS[name];
    if (!h) throw new Error(`no Markdown form for <${name}>: add a handler in src/lib/markdown-components.mjs`);
    if (close) return '';
    // A tag indented inside a list item keeps its rendered lines inside that item.
    const indent = text.slice(text.lastIndexOf('\n', offset - 1) + 1, offset);
    const out = h(attributes(attrs));
    return /^[ \t]+$/.test(indent) ? out.replace(/\n(?=.)/g, `\n${indent}`) : out;
  });
}

// Splits Markdown into code (fenced blocks and inline code) and the rest.
export function splitCode(text) {
  return text.split(/(^[ \t]*(?:```|~~~)[^\n]*\n[\s\S]*?^[ \t]*(?:```|~~~)[ \t]*$|`[^`\n]+`)/m);
}

// The body without its recorded examples: what the program printed is its own text, not the site's.
export const withoutOutput = (body) => body.replace(/<Example\s[^>]*\/>/g, '');

export function bodyMarkdown(body) {
  const parts = splitCode(body.replace(/^import .*$\n?/gm, ''));
  return parts
    .map((part, i) => (i % 2 ? part : renderComponents(part)))
    .join('')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
}
