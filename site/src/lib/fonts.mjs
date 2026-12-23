// The site serves fonts cut down by scripts/cut_fonts.py, which records what each cut left out.
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { decodeHTML } from 'entities';
import cuts from '../data/fonts.json' with { type: 'json' };

const LOGO = 'Fraunces-Bold';
const root = new URL('../../', import.meta.url);
const sha = (file) => createHash('sha256').update(fs.readFileSync(file)).digest('hex');
const REDO = 'run: uv run scripts/cut_fonts.py';

// The parts of a page set in the logo font: the name in the header and the homepage's heading.
const logoText = (html) =>
  [...html.matchAll(/<a\b[^>]*class="[^"]*\bsite-title\b[^>]*>([\s\S]*?)<\/a>/g), ...(/<html\b[^>]*data-has-hero/.test(html) ? html.matchAll(/<h1\b[^>]*>([\s\S]*?)<\/h1>/g) : [])]
    .map(([, inner]) => inner.replace(/<[^>]*>/g, '').trim()).join('');

// Characters on the page that a full font draws and its served cut does not.
export function missingCharacters(html) {
  const all = new Set(decodeHTML(html));
  const logo = new Set(decodeHTML(logoText(html)));
  return Object.entries(cuts).flatMap(([name, { leftOut }]) =>
    [...(name === LOGO ? logo : all)]
      .filter((c) => leftOut.some(([low, high]) => c.codePointAt(0) >= Math.max(low, 0x20) && c.codePointAt(0) <= high))
      .map((c) => ({ name, character: c })));
}

export function checkFonts(dist) {
  const errors = [];
  for (const [name, { source, sourceSha256, file }] of Object.entries(cuts)) {
    if (sha(new URL(`fonts/${source}`, root)) !== sourceSha256) errors.push(`fonts/${source} changed since it was cut; ${REDO}`);
    const served = path.join(dist, 'fonts', file);
    if (!fs.existsSync(served)) errors.push(`dist/fonts/${file} missing; ${REDO}`);
    else if (!file.startsWith(`${name}.${sha(served).slice(0, 10)}.`)) errors.push(`dist/fonts/${file}: its address does not match its contents; ${REDO}`);
  }
  const known = new Set(Object.values(cuts).map((c) => c.file));
  for (const f of fs.readdirSync(path.join(dist, 'fonts'))) if (!f.endsWith('-OFL.txt') && !known.has(f)) errors.push(`dist/fonts/${f} is served but src/data/fonts.json does not name it; ${REDO}`);
  const styles = path.join(dist, '_astro');
  for (const f of fs.readdirSync(styles).filter((f) => f.endsWith('.css')))
    for (const [, used] of fs.readFileSync(path.join(styles, f), 'utf8').matchAll(/\/fonts\/([^"')]+)/g)) if (!known.has(used)) errors.push(`dist/_astro/${f} asks for /fonts/${used}, which is not served; ${REDO}`);
  const pagesWith = new Map();
  // Every built page, so the 404 page is checked too.
  for (const file of fs.readdirSync(dist, { recursive: true }).filter((f) => f.endsWith('.html')).sort()) {
    const route = `/${file.split(path.sep).join('/').replace(/(^|\/)index\.html$/, '$1')}`;
    for (const { name, character } of missingCharacters(fs.readFileSync(path.join(dist, file), 'utf8'))) {
      const key = `${name}|${character}`;
      pagesWith.set(key, [...(pagesWith.get(key) ?? []), route]);
    }
  }
  for (const [key, on] of pagesWith) {
    const [name, character] = [key.slice(0, key.indexOf('|')), key.slice(key.indexOf('|') + 1)];
    const code = character.codePointAt(0).toString(16).toUpperCase().padStart(4, '0');
    errors.push(`${on[0]}${on.length > 1 ? ` and ${on.length - 1} more` : ''}: uses ${character} (U+${code}), which the served ${name} lacks and the full font has; add it to scripts/cut_fonts.py and ${REDO}`);
  }
  return errors;
}
