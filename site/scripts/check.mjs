import { checkFonts } from '../src/lib/fonts.mjs';
import { checkLook } from '../src/lib/look.mjs';
import { checkCards } from '../src/lib/social-card.mjs';
import { checkTheme, servedTheme, themeNames } from '../src/lib/theme.mjs';
import { checkInstaller } from '../src/lib/installer.mjs';
import { markdownRoute } from '../src/lib/markdown-route.mjs';
// The site checks that run on the built site:
//   front matter is complete, no two files make one page, the word list holds, no page names the
//   version unless a reader needs it, each page has its own browser title and description within
//   the length search results show, the README's install lines match, no broken internal link or anchor, no
//   internal link that needs a redirect, every page has an incoming link, no page is too big for a
//   phone, the agent and host files exist (with no raw component tag in a Markdown twin or the llms
//   files, and llms-full.txt within its size), each reply schema file equals the checked-in one,
//   every old address (and its Markdown twin) still resolves, each redirect lands on a built page,
//   the cut fonts hold every character the pages use that the full fonts have, no file outside themes/
//   writes a color, font, corner size or shadow, and every theme is complete and easy to read.
// The other checks run earlier in npm run build: examples, generated reference, astro warnings.
//   node scripts/check.mjs             the build check
//   node scripts/check.mjs --publish   also fail on addresses the publishing step must serve
//                                      (product.hostFiles), once they are placed in dist/
import { isDeepStrictEqual } from 'node:util';
import { decodeHTML } from 'entities';
import { hosted, serverRedirects } from './redirects.mjs';
import fs from 'node:fs';
import path from 'node:path';
import product from '../product.config.mjs';
import site from '../src/data/site.json' with { type: 'json' };
import words from '../src/data/words.json' with { type: 'json' };
import redirects from '../src/data/redirects.json' with { type: 'json' };
import { bodyMarkdown, inIndex, pages, splitCode, withoutOutput } from './pages.mjs';
import { DESCRIPTION_MAX, TITLE_MAX, browserTitleOf } from '../src/lib/browser-title.mjs';
import { namedVersionIn, versionIn } from '../src/lib/version-text.mjs';
import { SCHEMAS, schemaFiles } from '../src/lib/schemas.mjs';
import { replyStatuses } from '../src/lib/json-values.mjs';
import { EXAMPLES, inputFiles, readExample } from '../src/lib/examples.mjs';
// About 250,000 tokens of English: the most an agent with a large context can load whole.
const LLMS_FULL_MAX_BYTES = 1_000_000;
// Safari on a phone kept crashing on a 1.5 MB page with 28,600 elements; size is the likely cause.
// A page over either limit fails.
const PAGE_MAX_BYTES = 400_000;
const PAGE_MAX_ELEMENTS = 8_000;

const publish = process.argv.includes('--publish');
const dist = path.resolve('dist');
const all = pages();
const errors = [];
const notices = [];

// Front matter.
const FIELDS = ['title', 'description', 'goal', 'reader', 'kind', 'verified'];
for (const p of all) for (const f of FIELDS) if (!p.data[f]) errors.push(`${p.file}: front matter lacks ${f}`);

// Two source files that make the same page: Astro keeps one and drops the other quietly.
const byRoute = new Map();
for (const p of all) byRoute.set(p.route, [...(byRoute.get(p.route) ?? []), p.file]);
for (const [route, files] of byRoute) if (files.length > 1) errors.push(`${route}: made by ${files.length} files; keep one: ${files.map((f) => path.relative('.', f)).join(', ')}`);

// Prose only, so code, output, link targets, quoted words and blockquotes pass.
const prose = (body) =>
  body
    .replace(/```[\s\S]*?```/g, '')
    .replace(/`[^`]*`/g, '')
    .replace(/\]\([^)]*\)/g, ']')
    .replace(/^import .*$/gm, '')
    .replace(/^\s*>.*$/gm, '')
    .replace(/<[^>]+>/g, '')
    .replace(/"[^"\n]*"/g, '')
    .replace(/“[^”\n]*”/g, '');
// Pages a generator writes from the program or the question list (product.generatedPages, a pattern
// on the path under src/content/docs) are checked at their source.
const generatedRe = new RegExp(product.generatedPages ?? '^(reference|answers)(/|$)');
const generated = (p) => generatedRe.test(path.relative(path.resolve('src/content/docs'), p.file));

// Word list.
for (const p of all) {
  const text = prose(`${p.data.title}\n${p.data.description}\n${p.body}`);
  for (const w of words.banned) {
    // A word marked generated may appear in generated pages, which quote the program's own help and schemas.
    if (w.generated && generated(p)) continue;
    const re = new RegExp(`\\b${w.word}\\b`, 'i');
    if (re.test(text)) errors.push(`${p.file}: "${w.word}" is not used on this site. ${w.use}`);
  }
}

// Text calls the product by its name alone, in code samples too. A version stays only on the pages about
// upgrading and changes (product.versionPages), in recorded output, and in a note such as "needs BioMCP
// 1.2 or later". Those pages' search titles and descriptions name none either. The bare number counts only
// on hand-written pages, outside recorded output: a generated page may show a source's own 1.0.0.
const versionPage = (p) => product.versionPages.includes(p.route);
for (const p of all) {
  const find = generated(p) ? namedVersionIn : versionIn;
  const text = versionPage(p) ? '' : bodyMarkdown(withoutOutput(p.body));
  for (const [where, found] of [
    ['title', versionPage(p) ? undefined : find(p.data.title)],
    ['browser title', find(browserTitleOf(p.data))],
    ['description', find(p.data.description)],
    ['text', namedVersionIn(text) ?? find(prose(text)) ?? (versionPage(p) ? undefined : find(p.body))],
  ]) if (found) errors.push(`${p.file}: ${where} says "${found}"; call the product ${product.name}, with no version`);
}

// With product.readmeInstallLines, the repository README repeats every install line of site.json
// exactly. (A README rendered from site.json by scripts/readme.mjs is checked there instead.)
const readme = path.resolve('../README.md');
if (product.readmeInstallLines && fs.existsSync(readme)) {
  const text = fs.readFileSync(readme, 'utf8');
  for (const [k, line] of Object.entries(site.install ?? {})) if (typeof line === 'string' && !text.includes(line)) errors.push(`README.md: install line install.${k} differs from src/data/site.json`);
}

// Example inputs: every file an example reads from its own folder shows on each page that runs
// the example, through <ExampleFile>, a shown script or output that holds it, or a link to a
// page that shows it. A reader who lands on one page can then rerun what the page shows.
const content = (id, f) => {
  const b = fs.readFileSync(path.join(EXAMPLES, id, f));
  return /\.xlsx$/i.test(f) ? `xlsx:${b.toString('base64')}` : b.toString('utf8').trimEnd();
};
const attr = (tag, name) => tag.match(new RegExp(`\\b${name}="([^"]+)"`))?.[1];
const shows = new Map();
const runsOn = new Map();
for (const p of all) {
  const files = new Set([...p.body.matchAll(/<ExampleFile\b[^>]*>/g)].map((m) => content(attr(m[0], 'id'), attr(m[0], 'file'))));
  const tags = [...p.body.matchAll(/<Example\b[^>]*>/g)];
  const ids = [...new Set(tags.map(([tag]) => attr(tag, 'id')))];
  for (const match of tags) {
    const [tag] = match;
    const before = p.body.slice(0, match.index).trimEnd().split(/\n\s*\n/).at(-1);
    const after = p.body.slice(match.index + tag.length).trimStart().split(/\n\s*\n/)[0];
    // Check explicit claims in prose introducing or interpreting this example.
    const adjacent = [before?.endsWith(':') ? before : '', after.endsWith(':') ? '' : after].join('\n');
    const claims = adjacent.matchAll(/`(complete|partial|absent|failed|usage|expired|local)`/g);
    const stated = new Set([...(attr(tag, 'status') ?? '').split(/\s+/).filter(Boolean), ...Array.from(claims, ([, status]) => status)]);
    if (!stated.size) continue;
    const id = attr(tag, 'id');
    const statuses = replyStatuses(readExample(id).output);
    for (const status of stated) {
      if (!statuses.has(status)) errors.push(`${p.route}: example ${id} states status "${status}"; saved output shows ${[...statuses].join(', ') || 'no reply status'}`);
    }
  }
  const texts = ids.map((id) => { const ex = readExample(id); return `${ex.show}\n${ex.output ?? ''}`; });
  shows.set(p.route, (c) => files.has(c) || (!c.startsWith('xlsx:') && texts.some((t) => t.includes(c))));
  runsOn.set(p, ids);
}
for (const [p, ids] of runsOn) {
  const links = new Set([...p.body.matchAll(/\]\((\/[^)#\s]*)/g)].map((m) => (m[1].endsWith('/') ? m[1] : `${m[1]}/`)));
  for (const id of ids) {
    for (const f of inputFiles(id)) {
      const c = content(id, f);
      if (shows.get(p.route)(c) || [...links].some((r) => shows.get(r)?.(c))) continue;
      errors.push(`${path.relative('.', p.file)}: example ${id} reads ${f}, which the page neither shows nor links to a page that shows; add <ExampleFile id="${id}" file="${f}" />`);
    }
  }
}

// Links and anchors, read from each page's main content in the built site.
const fileFor = (target) => {
  const clean = decodeURIComponent(target.split('#')[0].split('?')[0]) || '/';
  const p = path.join(dist, clean);
  if (fs.existsSync(p) && fs.statSync(p).isFile()) return p;
  if (fs.existsSync(path.join(p, 'index.html'))) return path.join(p, 'index.html');
  return null;
};
const exists = (target) => fileFor(target) !== null;
// The redirects the server answers, with every Markdown twin.
const map = JSON.parse(fs.readFileSync(path.join(dist, 'redirects.json'), 'utf8'));
// The address to link to instead, when a reader who follows a link to this path would be redirected.
const directAddress = (target) => {
  const other = target.endsWith('/') ? target.slice(0, -1) : `${target}/`;
  const moved = map[target]?.target ?? map[other]?.target;
  if (moved) return moved;
  return !target.endsWith('/') && fs.existsSync(path.join(dist, target, 'index.html')) ? other : null;
};
const isRedirect = (file) => /<meta http-equiv="refresh"/i.test(fs.readFileSync(file, 'utf8').slice(0, 2000));
const idCache = new Map();
const ids = (file) => {
  if (!idCache.has(file)) idCache.set(file, new Set([...fs.readFileSync(file, 'utf8').matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])));
  return idCache.get(file);
};
const anchorOk = (file, hash) => !hash || ids(file).has(decodeURIComponent(hash));
const incoming = new Map(all.map((p) => [p.route, 0]));
let anchors = 0;
for (const p of all) {
  const file = path.join(dist, p.route, 'index.html');
  if (!fs.existsSync(file)) { errors.push(`${p.route}: not built`); continue; }
  const html = fs.readFileSync(file, 'utf8');
  const main = html.slice(html.indexOf('<main'), html.lastIndexOf('</main>'));
  const header = html.match(/<header\b[^>]*>([\s\S]*?)<\/header>/)?.[1] ?? '';
  const stars = site.githubStars;
  const repository = Number.isSafeInteger(stars) && stars >= 0 ? `GitHub ★ <span class="stars">${stars}</span>` : 'GitHub';
  if (!header.includes(`href="${site.repo}">${repository}</a>`)) errors.push(`${p.route}: missing repository link or wrong star count`);
  const connector = ['/', '/getting-started/use-the-mcp/', '/getting-started/mcp-clients/claude-desktop/'].includes(p.route);
  if (connector && (!main.includes('https://biomcp.org/mcp') || !main.includes('aria-label="Copy address"'))) errors.push(`${p.route}: missing copyable connector address`);
  if ((connector || ['/getting-started/first-query/', '/getting-started/mcp-clients/', '/reference/mcp-server/'].includes(p.route)) &&
      !main.includes('Never include patient names')) errors.push(`${p.route}: missing patient warning`);
  if (p.route === '/') {
    if (/\.tar\.gz|\.zip|\.whl|\.mcpb|darwin|x86_64|aarch64/i.test(html)) errors.push('/: release file on homepage');
    if (versionIn(html)) errors.push('/: version on homepage');
    if (!header.includes('id="starlight__sidebar"') || !header.includes('>Docs</a>')) errors.push('/: missing docs navigation');
    const head = html.slice(0, html.indexOf('</head>'));
    if ((head.match(/<title\b/g) ?? []).length !== 1) errors.push('/: expected one title');
    const actions = p.data.hero?.actions ?? [];
    if (actions.length !== 2 || actions[0].text !== 'Connect your AI app' || actions[1].text !== 'Use the command line') errors.push('/: expected two homepage actions');
    if ((main.match(/<details class="bm-question"/g) ?? []).length !== 6 || !main.includes('Never include patient names')) errors.push('/: expected six questions and patient warning');
  }
  if (!html.includes(`<link rel="alternate" type="text/markdown" href="${p.twin}"`)) errors.push(`${p.route}: Markdown alternate link missing`);
  if (!main.includes(`href="${p.twin}"`) || !main.includes('data-copy-markdown')) errors.push(`${p.route}: Markdown controls missing`);
  // Every link on the page, with the menu, header and footer.
  for (const href of new Set([...html.matchAll(/<a\b[^>]*?\shref="([^"]+)"/g)].map((m) => m[1].replaceAll('&amp;', '&')))) {
    const url = new URL(href, new URL(p.route, product.site));
    if (url.origin !== new URL(product.site).origin) continue;
    const direct = directAddress(url.pathname);
    if (direct) errors.push(`${p.route}: link ${href} needs a redirect; link to ${direct}`);
  }
  for (const [, raw] of main.matchAll(/href="([^"]+)"/g)) {
    const href = raw.replaceAll('&amp;', '&');
    if (/^(https?:|mailto:)/.test(href)) continue;
    const url = new URL(href, `https://x${p.route}`);
    const target = url.pathname;
    const hash = url.hash.slice(1);
    const tfile = href.startsWith('#') ? file : fileFor(target);
    if (!tfile) { errors.push(`${p.route}: broken link ${href}`); continue; }
    if (hash && tfile.endsWith('.html')) {
      anchors++;
      if (!anchorOk(tfile, hash)) errors.push(`${p.route}: link ${href} names an anchor its page lacks`);
    }
    const r = target.endsWith('/') ? target : `${target}/`;
    if (!href.startsWith('#') && incoming.has(r) && r !== p.route) incoming.set(r, incoming.get(r) + 1);
  }
}
for (const [route, n] of incoming) if (n === 0 && route !== '/') errors.push(`${route}: no page links here`);

// Page size: the bytes and elements a browser loads for one page, over every HTML file in the build.
const sizes = [];
for (const name of fs.readdirSync(dist, { recursive: true }).filter((f) => f.endsWith('.html'))) {
  const html = fs.readFileSync(path.join(dist, name), 'utf8');
  const elements = (html.replace(/<!--[\s\S]*?-->|(?<=<(script|style)\b[^>]*>)[\s\S]*?(?=<\/\1>)/g, '').match(/<[a-z]/gi) ?? []).length;
  sizes.push({ page: `/${name.replace(/(^|\/)index\.html$/, '$1')}`, bytes: Buffer.byteLength(html), elements });
}
const size = (s) => `${s.page}: ${Math.ceil(s.bytes / 1000)} KB, ${s.elements} elements`;
sizes.sort((a, b) => b.bytes - a.bytes);
console.log(`largest pages:\n${sizes.slice(0, 10).map(size).join('\n')}`);
for (const s of sizes) if (s.bytes > PAGE_MAX_BYTES || s.elements > PAGE_MAX_ELEMENTS) errors.push(`${size(s)}; the limit is ${PAGE_MAX_BYTES / 1000} KB and ${PAGE_MAX_ELEMENTS} elements, so a phone can open it`);

// Agent files.
const llms = path.join(dist, 'llms.txt');
if (!fs.existsSync(llms) || !['llms-full.txt', 'llms-reference.txt'].every((f) => fs.existsSync(path.join(dist, f)))) errors.push('dist: llms.txt, llms-full.txt or llms-reference.txt missing');
else {
  const text = fs.readFileSync(llms, 'utf8');
  for (const p of all) {
    const twin = path.join(dist, p.twin);
    if (!fs.existsSync(twin)) errors.push(`${p.twin}: Markdown twin missing`);
    else if (/^---\n(?:(?!---\n).*\n)*?(goal|reader|verified):/.test(fs.readFileSync(twin, 'utf8'))) errors.push(`${p.twin}: shows goal, reader or verified, notes for whoever writes the page`);
    if (inIndex(p) !== text.includes(`(${new URL(p.twin, product.site).href})`)) errors.push(`llms.txt: ${inIndex(p) ? 'does not list' : 'lists'} ${p.twin}`);
  }
  // The page text inside <page> blocks is checked above; this is what the llms files add around it.
  const versionTwins = all.filter(versionPage).map((p) => new URL(p.twin, product.site).href);
  for (const f of ['llms.txt', 'llms-full.txt', 'llms-reference.txt']) {
    const added = fs.readFileSync(path.join(dist, f), 'utf8').replace(/<page url=[\s\S]*?\n<\/page>/g, '')
      .split('\n').filter((line) => !versionTwins.some((href) => line.includes(`(${href})`))).join('\n');
    const found = versionIn(added);
    if (found) errors.push(`${f}: says "${found}"; call the product ${product.name}, with no version`);
  }
  if (!text.startsWith(`# ${product.name}\n\n> ${product.llmsIntro}\n`)) errors.push('llms.txt: does not open with product.llmsIntro');
  // The guides' full text must fit an agent's context; the generated reference has its own file.
  const fullBytes = fs.statSync(path.join(dist, 'llms-full.txt')).size;
  if (fullBytes > LLMS_FULL_MAX_BYTES) errors.push(`llms-full.txt: ${fullBytes} bytes, over ${LLMS_FULL_MAX_BYTES}; move generated pages to llms-reference.txt`);
  // A raw component tag outside code means an agent reads a tag where the HTML page shows content.
  const mdFiles = [];
  const walk = (d) => { for (const f of fs.readdirSync(d, { withFileTypes: true })) { const p = path.join(d, f.name); if (f.isDirectory()) walk(p); else if (f.name.endsWith('.md')) mdFiles.push(p); } };
  walk(dist);
  for (const f of [...mdFiles, path.join(dist, 'llms-full.txt'), path.join(dist, 'llms-reference.txt')]) {
    const prose = splitCode(fs.readFileSync(f, 'utf8')).filter((_, i) => i % 2 === 0).join('');
    const tag = prose.match(/<[A-Z][A-Za-z]+[ />]/);
    if (tag) errors.push(`${path.relative(dist, f)}: holds the raw component tag ${tag[0].trim()}; give it a Markdown form in scripts/pages.mjs`);
  }
}

// Check the actual file consumed by the server, including every Markdown twin.
if (!isDeepStrictEqual(map, serverRedirects())) errors.push('dist/redirects.json differs from the source redirects');

// Redirects: each lands on a built page, not on another redirect or a missing address.
for (const [from, { target: to }] of Object.entries(map)) {
  if (byRoute.has(from)) errors.push(`${from}: both a page and a redirect`);
  const [toPath, hash] = to.split('#');
  const alias = toPath.endsWith('/') ? toPath.slice(0, -1) : `${toPath}/`;
  if (Object.hasOwn(map, toPath) || (alias !== from && Object.hasOwn(map, alias))) {
    errors.push(`redirect ${from} -> ${to}: the target is itself a redirect; point at the page`);
    continue;
  }
  if (hosted.has(to)) continue;
  const file = fileFor(toPath);
  if (!file) errors.push(`redirect ${from} -> ${to}: the target is not a built page`);
  else if (file.endsWith('.html') && isRedirect(file)) errors.push(`redirect ${from} -> ${to}: the target is itself a redirect; point at the page`);
  else if (hash && !anchorOk(file, hash)) errors.push(`redirect ${from} -> ${to}: the target page has no anchor #${hash}`);
}

// Old addresses: each still serves a page, a redirect or a file. A page's Markdown twin
// (/a/b/ -> /a/b.md) was served too, so each twin must still resolve.
// Addresses in product.hostFiles are files the publishing step places; see site/README.md.
const hostFiles = product.hostFiles ?? {};
const old = fs.readFileSync(path.resolve('src/data/old-addresses.txt'), 'utf8').split('\n').map((l) => l.trim()).filter((l) => l && !l.startsWith('#'));
const resolves = (address) => {
  if (Object.hasOwn(map, address)) return true;
  const file = fileFor(address);
  return file && !(file.endsWith('.html') && isRedirect(file));
};
for (const a of old) {
  if (hostFiles[a] !== undefined) {
    if (!exists(a)) (publish ? errors : notices).push(`${a}: the build does not make this old address. ${hostFiles[a]}`);
    continue;
  }
  if (!resolves(a)) errors.push(`${a}: old address no longer resolves; add it to src/data/redirects.json`);
  if (a.endsWith('/') && !resolves(markdownRoute(a))) errors.push(`${markdownRoute(a)}: the Markdown twin of old address ${a} no longer resolves`);
}

errors.push(...checkInstaller(dist));
errors.push(...checkFonts(dist));
errors.push(...checkLook('.'), ...themeNames().flatMap(checkTheme), ...(await checkCards()));
// Pages served beside the documentation load the theme from this address.
const theme = path.join(dist, 'theme/theme.css');
if (!fs.existsSync(theme) || fs.readFileSync(theme, 'utf8') !== servedTheme()) errors.push('/theme/theme.css: missing, or not the theme in use');

// Reply schemas: each file opens at /schemas/NAME.json and equals the checked-in one.
const formats = schemaFiles();
if (!formats.length) errors.push(`${SCHEMAS}: no schema files`);
for (const f of formats) {
  const built = path.join(dist, 'schemas', f);
  if (!fs.existsSync(built) || !fs.readFileSync(built).equals(fs.readFileSync(path.join(SCHEMAS, f)))) errors.push(`/schemas/${f}: missing, or differs from the checked-in schema`);
}

// Host files: sitemaps, robots.txt, stars.json, version.json and the social card.
for (const f of ['sitemap-index.xml', 'sitemap.xml', 'robots.txt', 'stars.json', 'version.json', 'social-card.png']) if (!fs.existsSync(path.join(dist, f))) errors.push(`dist: ${f} missing`);
if (fs.existsSync(path.join(dist, 'robots.txt')) && !fs.readFileSync(path.join(dist, 'robots.txt'), 'utf8').includes(`Sitemap: ${new URL('/sitemap.xml', product.site).href}`)) errors.push('dist/robots.txt: does not name the sitemap');
if (fs.existsSync(path.join(dist, 'version.json'))) {
  const v = JSON.parse(fs.readFileSync(path.join(dist, 'version.json'), 'utf8'));
  if (v.version !== site.version) errors.push(`dist/version.json: version ${v.version}, site.json ${site.version}`);
}
const starsFile = path.join(dist, 'stars.json');
if (fs.existsSync(starsFile) && fs.readFileSync(starsFile, 'utf8') !== JSON.stringify({ stars: site.githubStars })) errors.push('dist/stars.json: not the star count in site.json');
const card = path.join(dist, 'social-card.png');
if (fs.existsSync(card)) {
  const b = fs.readFileSync(card);
  if (b.readUInt32BE(16) !== 1200 || b.readUInt32BE(20) !== 630) errors.push(`social-card.png: ${b.readUInt32BE(16)}x${b.readUInt32BE(20)}, not 1200x630`);
}
// Icons: every page, the 404 page too, links all three, and the build holds each.
const icons = ['/favicon.svg', '/favicon.ico', '/apple-touch-icon.png'];
for (const icon of icons) if (!exists(icon)) errors.push(`dist: ${icon.slice(1)} missing`);
for (const f of [...all.map((p) => `${p.route}index.html`), '/404.html']) {
  const file = path.join(dist, f);
  if (!fs.existsSync(file)) continue;
  const linked = [...fs.readFileSync(file, 'utf8').split('</head>')[0].matchAll(/<link\b[^>]*\brel="[^"]*icon"[^>]*>/g)].map(([tag]) => attr(tag, 'href'));
  for (const icon of icons) if (!linked.includes(icon)) errors.push(`${f}: no icon link to ${icon}`);
}
// Measure the rendered text, with HTML entities decoded. Longer text is cut in search results.
const metadata = [
  { name: 'title', limit: TITLE_MAX, own: browserTitleOf, pattern: /<title>([^<]*)<\/title>/i },
  { name: 'description', limit: DESCRIPTION_MAX, own: (data) => data.description, pattern: /<meta name="description" content="([^"]*)"/i },
].map((field) => ({ ...field, seen: new Map() }));
for (const p of all) {
  const file = path.join(dist, p.route, 'index.html');
  if (!fs.existsSync(file)) continue;
  const head = fs.readFileSync(file, 'utf8').split('</head>')[0];
  for (const field of metadata) {
    const value = decodeHTML(head.match(field.pattern)?.[1] ?? '').trim();
    if (!value) {
      errors.push(`${p.route}: missing ${field.name}`);
      continue;
    }
    if (field.seen.has(value)) errors.push(`${p.route}: duplicate ${field.name} with ${field.seen.get(value)}: ${value}`);
    else field.seen.set(value, p.route);
    if (value !== field.own(p.data)) errors.push(`${p.route}: the page shows the ${field.name} "${value}", not its own; set ${field.name === 'title' ? 'head, tag title,' : field.name} in its front matter or its generator's data`);
    const length = [...value].length;
    if (length > field.limit) errors.push(`${p.route}: long ${field.name} (${length}/${field.limit}): ${value}`);
  }
  try {
    const data = JSON.parse(head.match(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/)[1]);
    if ([data].flat().some((x) => ['QAPage', 'FAQPage'].includes(x['@type']))) errors.push(`${p.route}: question markup is for pages where users can submit answers`);
    const stated = JSON.stringify(data);
    if (stated.includes('"softwareVersion"') || (!versionPage(p) && namedVersionIn(stated))) errors.push(`${p.route}: structured data names a version`);
  } catch (e) { errors.push(`${p.route}: structured data missing or unreadable: ${e.message}`); }
  if (!/property="og:image"/.test(head) || !/name="twitter:image"/.test(head)) errors.push(`${p.route}: lacks og:image or twitter:image`);
}

if (notices.length) console.log(`publishing must serve:\n${notices.join('\n')}`);
if (errors.length) {
  console.error(`${errors.length} check failure(s):\n` + errors.join('\n'));
  process.exit(1);
}
console.log(`checks passed: ${all.length} pages, ${anchors} anchors, ${Object.keys(redirects).length} redirects, ${old.length} old addresses, ${formats.length} schema files`);
