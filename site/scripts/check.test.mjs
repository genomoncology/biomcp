// Run from site/ after the build. Break a private copy so concurrent runs stay independent.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { bodyMarkdown, pages, withoutOutput } from './pages.mjs';
import { serverRedirects } from './redirects.mjs';
import { readTheme } from '../src/lib/theme.mjs';
import { namedVersionIn, versionIn } from '../src/lib/version-text.mjs';

test('code prints in its day colors: each piece carries the night color first and the day color second', () => {
  const html = fs.readFileSync('dist/how-to/find-articles/index.html', 'utf8');
  const pieces = new Set([...html.matchAll(/<span style="--0:(#\w+);--1:(#\w+)/g)].map((m) => `${m[1]} ${m[2]}`.toUpperCase()));
  const theme = readTheme();
  assert.ok(pieces.has(['dark', 'light'].map((scheme) => theme.value('--code-name', scheme)).join(' ').toUpperCase()), [...pieces].join(', '));
  const css = fs.readdirSync('dist/_astro').filter((f) => f.endsWith('.css')).map((f) => fs.readFileSync(path.join('dist/_astro', f), 'utf8')).join('');
  assert.match(css, /@media print\s*\{[^@]*\.ec-line[^{]*\{\s*color:\s*var\(--1/);
});

test('Markdown redirects go to the new twin or the hosted page', () => {
  const map = serverRedirects({ '/old/': '/', '/policy/': '/privacy' });
  assert.deepEqual(map['/old.md'], { status: 301, target: '/index.md' });
  assert.deepEqual(map['/policy.md'], { status: 301, target: '/privacy' });
});

test('directory targets require their final slash, direct files do not', () => {
  assert.throws(() => serverRedirects({ '/INTEGRATION_TESTING/': '/reference' }), /use \/reference\//);
  const map = serverRedirects({ '/INTEGRATION_TESTING/': '/reference/', '/old/': '/install.sh' });
  assert.equal(map['/INTEGRATION_TESTING/'].target, '/reference/');
  assert.equal(map['/INTEGRATION_TESTING.md'].target, '/reference.md');
  assert.equal(map['/old/'].target, '/install.sh');
  assert.equal(map['/old.md'].target, '/install.sh');
});

test('the server map requires plain local paths on both sides', () => {
  for (const path of ['//other', 'other', '/a#part', '/a?q', '/%20', '/a\\b', '/a/./b', '/../a', '/a\nb']) {
    assert.throws(() => serverRedirects({ [path]: '/' }), /invalid redirect path/);
    assert.throws(() => serverRedirects({ '/old/': path }), /invalid redirect path/);
  }
});

test('recorded output may name a version, and the text around it may not', () => {
  const find = (body) => namedVersionIn(bodyMarkdown(withoutOutput(body)));
  assert.equal(find('Before.\n\n<Example id="ts-retired" />\n\nAfter.'), undefined);
  assert.equal(find('<Example id="ts-retired" />\n\nBioMCP 1.0 removed it.'), 'BioMCP 1.0');
});

test('a version is found in any text, and a note about a newer version passes', () => {
  for (const text of ['BioMCP 1.0 reads', 'with BioMCP 1.2.0.', '# BioMCP v1.2', "BioMCP's version 1.2 skill"]) assert.ok(namedVersionIn(text), text);
  for (const text of ['install.sh | bash -s -- --version 1.2.0', 'Version 1.2.0.']) assert.ok(versionIn(text, '1.2.0'), text);
  for (const text of ['needs BioMCP 1.2 or later', 'needs BioMCP 1.2.0 or later', 'needs version 1.2.0 or newer', 'release 1.2.0.1', 'BioMCP 12 tools']) assert.equal(versionIn(text, '1.2.0'), undefined, text);
});

test('the built site reports lost addresses, chains, bad metadata, big pages and changed files together', (t) => {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), 'site checks '));
  t.after(() => fs.rmSync(cwd, { recursive: true, force: true }));
  for (const dir of ['src', 'questions', 'examples', 'public', 'scripts', 'themes']) fs.symlinkSync(path.resolve(dir), path.join(cwd, dir), 'dir');
  const dist = path.join(cwd, 'dist');
  fs.cpSync('dist', dist, { recursive: true });
  const [lost, a, b, c, many, heavy, linked, noted, long] = pages().filter((p) => p.route !== '/');
  fs.unlinkSync(path.join(dist, lost.route, 'index.html'));
  fs.unlinkSync(path.join(dist, lost.twin));
  const mapFile = path.join(dist, 'redirects.json');
  const map = JSON.parse(fs.readFileSync(mapFile, 'utf8'));
  map['/chain/'] = { status: 301, target: '/step/' };
  map['/step/'] = { status: 301, target: '/' };
  map['/chain-alias/'] = { status: 301, target: '/step' };
  map['/step.md'] = { status: 301, target: '/index.md' };
  map['/chain-file/'] = { status: 301, target: '/step.md/' };
  fs.writeFileSync(mapFile, JSON.stringify(map));
  for (const page of [a, b, c]) {
    const file = path.join(dist, page.route, 'index.html');
    const html = fs.readFileSync(file, 'utf8')
      .replace(/<title>.*?<\/title>/, page === c ? '' : '<title>Test fixture</title>')
      .replace(/<meta name="description" content="[^"]*"/, page === c ? '<meta name="other"' : '<meta name="description" content="Test fixture"');
    fs.writeFileSync(file, html);
  }
  const sized = (n) => 'x'.repeat(n);
  const retitle = (page, title, description) => {
    const file = path.join(dist, page.route, 'index.html');
    fs.writeFileSync(file, fs.readFileSync(file, 'utf8')
      .replace(/<title>.*?<\/title>/, `<title>${title}</title>`)
      .replace(/<meta name="description" content="[^"]*"/, `<meta name="description" content="${description}"`));
  };
  retitle(long, sized(61), sized(156));
  retitle(noted, sized(60), sized(155));
  const change = (file, edit) => fs.writeFileSync(path.join(dist, file), edit(fs.readFileSync(path.join(dist, file), 'utf8')));
  const add = (text) => (html) => html.replace('</main>', `${text}</main>`);
  change(`${many.route}index.html`, add('<b>x</b>'.repeat(8_000)));
  change(`${heavy.route}index.html`, add('x'.repeat(400_000)));
  change(`${linked.route}index.html`, add('<a href="/user-guide/gene/">x</a><a href="/results">x</a><a href="https://biomcp.org/chain/">x</a>'));
  change(`${linked.route}index.html`, (html) => html.replace('</header>', '<a href="/how-to/guide-workflows/">x</a></header>'));
  change(noted.twin, (md) => md.replace('---\n', '---\ngoal: x\n'));
  change('schemas/gene-cards.json', () => '{}');
  fs.unlinkSync(path.join(dist, 'schemas/error.json'));
  change('llms.txt', (text) => text.replace('/results.md', '/reference/settings.md').replace('> BioMCP is', '> It is'));
  fs.unlinkSync(path.join(dist, 'install.sh'));
  change('stars.json', () => '{"stars":-1}');
  change('theme/theme.css', (css) => css.replace('--bg:', '--was-bg:'));
  change('llms-full.txt', (text) => text.replace('# BioMCP:', '# BioMCP 1.0:'));
  change(`${linked.route}index.html`, (html) => html.replace('"@type":"SoftwareApplication",', '"@type":"SoftwareApplication","softwareVersion":"1.0",'));
  const result = spawnSync(process.execPath, [path.resolve('scripts/check.mjs')], { cwd, encoding: 'utf8' });
  assert.equal(result.status, 1);
  for (const message of [
    `${lost.route}: old address no longer resolves`, `${lost.twin}: the Markdown twin`,
    'redirect /chain/ -> /step/: the target is itself a redirect',
    'redirect /chain-alias/ -> /step: the target is itself a redirect',
    'redirect /chain-file/ -> /step.md/: the target is itself a redirect',
    `${linked.route}: link /user-guide/gene/ needs a redirect; link to /genes-and-proteins/`,
    `${linked.route}: link /results needs a redirect; link to /results/`,
    `${linked.route}: link https://biomcp.org/chain/ needs a redirect`,
    `${linked.route}: link /how-to/guide-workflows/ needs a redirect; link to /reference/use-cases/`,
    `${noted.twin}: shows goal, reader or verified`,
    '/schemas/gene-cards.json: missing, or differs from the checked-in schema',
    '/schemas/error.json: missing, or differs from the checked-in schema',
    'llms.txt: does not open with product.llmsIntro',
    'llms.txt: does not list /results.md', 'llms.txt: lists /reference/settings.md',
    'dist: install.sh missing', 'dist/stars.json: not the star count in site.json', '/theme/theme.css: missing, or not the theme in use', 'llms-full.txt: says "BioMCP 1.0"', `${linked.route}: structured data names a version`,
    'duplicate title', 'duplicate description', 'missing title', 'missing description',
  ]) assert.ok(result.stderr.includes(message), `missing diagnostic: ${message}`);
  // Listed among the failures: a warning printed before them would not stop the build.
  const failures = result.stderr.split('check failure(s):\n')[1];
  for (const message of ['long title (61/60)', 'long description (156/155)']) assert.ok(failures.includes(`${long.route}: ${message}`), `not a failure: ${message}`);
  assert.ok(!result.stderr.includes(`${noted.route}: long`), 'a title of 60 and a description of 155 characters fit');
  assert.ok(result.stderr.includes(`${a.route}: the page shows the title "Test fixture", not its own`));
  // Each limit on its own: one page has too many elements in few bytes, the other the reverse.
  for (const { route } of [many, heavy]) {
    assert.match(result.stderr, new RegExp(`^${route}: \\d+ KB, \\d+ elements; the limit is 400 KB and 8000 elements`, 'm'));
  }
});
