import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { checkFonts, missingCharacters } from '../src/lib/fonts.mjs';

const site = new URL('../', import.meta.url).pathname;
const page = (body, attributes = '') => `<html ${attributes}><body>${body}</body></html>`;

function built(body) {
  const dist = fs.mkdtempSync(path.join(os.tmpdir(), 'biomcp-site-fonts-'));
  fs.cpSync(path.join(site, 'public/fonts'), path.join(dist, 'fonts'), { recursive: true });
  fs.mkdirSync(path.join(dist, '_astro'));
  fs.copyFileSync(path.join(site, 'src/styles/components.css'), path.join(dist, '_astro/site.css'));
  fs.writeFileSync(path.join(dist, 'index.html'), page(body));
  return dist;
}

test('text the served fonts draw passes, with Latin, Greek and scientific signs', () => {
  assert.deepEqual(checkFonts(built('<p>Señor TNF-α, IFN-γ, 5 µM ≥ 10⁻³ → p.V600E “quoted” – β₂ ™</p>')), []);
});

test('a character only the full font has fails, in code or as an entity', () => {
  for (const text of ['<code>└─ tree</code>', '<code>&#x2514;─ tree</code>']) {
    const errors = checkFonts(built(text));
    assert.match(errors.join('\n'), /^\/: uses └ \(U\+2514\), which the served IoskeleyMono-Regular lacks and the full font has/m);
  }
});

test('the 404 page is checked too', () => {
  const dist = built('');
  fs.writeFileSync(path.join(dist, '404.html'), page('<code>└─ tree</code>'));
  assert.match(checkFonts(dist).join('\n'), /^\/404\.html: uses └/m);
});

test('a character no font has is left to the reader\'s own fonts', () => {
  assert.deepEqual(missingCharacters(page('<p>漢</p>')), []);
});

test('the logo font must hold the name, and other text may use any letter', () => {
  const header = (name) => `<a href="/" class="site-title sl-flex"><img alt="Mark"><span>${name}</span></a>`;
  assert.deepEqual(missingCharacters(page(`${header('BioMCP')}<h1>Zebra</h1>`)), []);
  assert.deepEqual(missingCharacters(page(header('BioMCP 2'))).map((m) => m.character).sort(), [' ', '2']);
  assert.deepEqual(missingCharacters(page('<h1>Zed</h1>', 'data-has-hero')).map((m) => m.character).sort(), ['Z', 'd', 'e']);
});

test('a changed, missing or uncut font file fails', () => {
  const dist = built('');
  const [first, second] = fs.readdirSync(path.join(dist, 'fonts')).filter((f) => f.endsWith('.woff2'));
  fs.appendFileSync(path.join(dist, 'fonts', first), 'x');
  fs.unlinkSync(path.join(dist, 'fonts', second));
  fs.copyFileSync(path.join(site, 'fonts/Outfit-Bold.ttf'), path.join(dist, 'fonts/Outfit-Bold.ttf'));
  const errors = checkFonts(dist).join('\n');
  assert.match(errors, new RegExp(`${first}: its address does not match its contents`));
  assert.match(errors, new RegExp(`${second} missing`));
  assert.match(errors, /Outfit-Bold\.ttf is served but/);
});
