// Writes the files agents read: a Markdown twin of every page at its address plus .md,
// llms.txt (guides, Answers and sources, and the command list), llms-full.txt (the full text of every guide page) and
// llms-reference.txt (the full text of the generated reference and source pages). The guides alone
// fit an agent's context; the reference is several times their size.
import fs from 'node:fs';
import path from 'node:path';
import product from '../product.config.mjs';
import site from '../src/data/site.json' with { type: 'json' };
import redirects from '../src/data/redirects.json' with { type: 'json' };
import YAML from 'yaml';
import { inIndex, pages, bodyMarkdown } from './pages.mjs';
import { markdownRoute } from '../src/lib/markdown-route.mjs';

const dist = path.resolve('dist');
const all = pages();
const abs = (p) => new URL(p, product.site).href;

for (const p of all) {
  // goal, reader and verified are notes for whoever writes the page.
  const { goal, reader, verified, ...shown } = YAML.parse(p.frontmatter);
  const md = `---\n${YAML.stringify(shown).trim()}\n---\n\n# ${p.data.title}\n\n${bodyMarkdown(p.body)}\n`;
  const out = path.join(dist, p.twin);
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, md);
}

// Each redirected old page address also served a Markdown twin (/a/b/ -> /a/b.md). Where the
// build has no twin at that address, write one that names the new address and holds its page.
let moved = 0;
for (const [from, to] of Object.entries(redirects)) {
  if (!from.endsWith('/')) continue;
  const twin = markdownRoute(from);
  const out = path.join(dist, twin);
  if (fs.existsSync(out)) continue;
  const target = all.find((p) => p.route === to.split('#')[0]);
  if (!target) continue; // scripts/check.mjs reports a redirect to a missing page
  const md = `---\nmoved_to: ${abs(target.twin)}\n---\n\nThis address moved. The page is now at ${abs(target.route)} and its Markdown at ${abs(target.twin)}.\n\n# ${target.data.title}\n\n${bodyMarkdown(target.body)}\n`;
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, md);
  moved++;
}

const bySlug = new Map(all.map((p) => [p.slug, p]));
const line = (p) => `- [${p.data.title}](${abs(p.twin)}): ${p.data.description}`;
const spine = product.spine.map((s) => bySlug.get(s)).filter(Boolean);
const sections = new Map();
for (const p of all) {
  if (spine.includes(p)) continue;
  const top = p.slug.split('/')[0] || 'home';
  const name = product.sectionNames?.[top] ?? 'Guides';
  if (!sections.has(name)) sections.set(name, []);
  sections.get(name).push(p);
}
let llms = `# ${product.name}\n\n> ${product.llmsIntro}\n\nVersion ${site.version}. Every page below is Markdown. The full text of the guides is in ${abs('/llms-full.txt')}, and of the command and source reference in ${abs('/llms-reference.txt')}.\n\n## Start here, in order\n\n${spine.map(line).join('\n')}\n`;
for (const [name, all] of sections) {
  const ps = all.filter(inIndex);
  if (ps.length) llms += `\n## ${name}\n\n${ps.map(line).join('\n')}\n`;
}
fs.writeFileSync(path.join(dist, 'llms.txt'), llms);

const ordered = [...spine, ...[...sections.values()].flat()];
// Generated pages: the command and setting reference, and the source pages.
const isReference = (p) => ['reference', 'sources'].includes(p.slug.split('/')[0]);
const full = (title, ps) => `# ${product.name} ${site.version}: ${title}\n\n` +
  ps.map((p) => `<page url="${abs(p.route)}">\n\n# ${p.data.title}\n\n${bodyMarkdown(p.body)}\n\n</page>`).join('\n\n') + '\n';
fs.writeFileSync(path.join(dist, 'llms-full.txt'), full(`full guides; the reference is in ${abs('/llms-reference.txt')}`, ordered.filter((p) => !isReference(p))));
fs.writeFileSync(path.join(dist, 'llms-reference.txt'), full('command and source reference', ordered.filter(isReference)));
console.log(`agent files: ${all.length} Markdown twins, ${moved} moved-page twins, llms.txt, llms-full.txt, llms-reference.txt`);

// Static hosts serve /404.html for a missing address.
if (fs.existsSync(path.join(dist, '404/index.html'))) fs.copyFileSync(path.join(dist, '404/index.html'), path.join(dist, '404.html'));
