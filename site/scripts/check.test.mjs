// Run from site/ after the build. Break a private copy so concurrent runs stay independent.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { pages } from './pages.mjs';
import { serverRedirects } from './redirects.mjs';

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

test('the built site reports lost addresses, chains, bad metadata, big pages and changed files together', (t) => {
  const cwd = fs.mkdtempSync(path.join(os.tmpdir(), 'site checks '));
  t.after(() => fs.rmSync(cwd, { recursive: true, force: true }));
  for (const dir of ['src', 'questions', 'examples']) fs.symlinkSync(path.resolve(dir), path.join(cwd, dir), 'dir');
  const dist = path.join(cwd, 'dist');
  fs.cpSync('dist', dist, { recursive: true });
  const [lost, a, b, c, many, heavy, linked, noted] = pages().filter((p) => p.route !== '/');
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
    'duplicate title', 'duplicate description', 'missing title', 'missing description',
  ]) assert.ok(result.stderr.includes(message), `missing diagnostic: ${message}`);
  // Each limit on its own: one page has too many elements in few bytes, the other the reverse.
  for (const { route } of [many, heavy]) {
    assert.match(result.stderr, new RegExp(`^${route}: \\d+ KB, \\d+ elements; the limit is 400 KB and 8000 elements`, 'm'));
  }
});
