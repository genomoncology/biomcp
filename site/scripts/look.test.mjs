import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { checkLook } from '../src/lib/look.mjs';
import { TOKENS, brandFont, checkTheme, contrast, readTheme, servedTheme, themeNames } from '../src/lib/theme.mjs';

// One small site holding the text on its third line.
function look(file, text, allowed = {}) {
  const site = fs.mkdtempSync(path.join(os.tmpdir(), 'biomcp-site-look-'));
  for (const dir of ['src', 'public', 'scripts']) fs.mkdirSync(path.join(site, dir));
  fs.mkdirSync(path.dirname(path.join(site, file)), { recursive: true });
  fs.writeFileSync(path.join(site, file), text);
  try { return checkLook(site, allowed); } finally { fs.rmSync(site, { recursive: true }); }
}

test('each way to write a look outside a theme fails, with its file and line', () => {
  for (const [file, line, kind = 'color'] of [
    ['src/styles/a.css', '.a { color: #5B21B6; }'],
    ['src/styles/a.css', '.a { border: 1px solid #fff8; }'],
    ['src/styles/a.css', '.a { color: rgb(91 33 182); }'],
    ['src/styles/a.css', '.a { background: rgba(91, 33, 182, 0.5); }'],
    ['src/styles/a.css', '.a { color: hsl(263 70% 42%); }'],
    ['src/styles/a.css', '.a { color: oklch(0.43 0.21 293); }'],
    ['src/styles/a.css', '.a { background: linear-gradient(var(--bg), rebeccapurple); }'],
    ['src/styles/a.css', '.a { color: var(--accent, #5B21B6); }'],
    ['src/styles/a.css', ':root { --mine: Purple }'],
    ['src/styles/a.css', '.a { -webkit-tap-highlight-color: red; }'],
    ['src/styles/a.css', '.a { color: light-dark(black, white); }'],
    ['src/styles/a.css', `.a { background: url("data:image/svg+xml,%3Csvg fill='%235B21B6'/%3E"); }`],
    ['src/styles/a.css', '.a { font-family: Georgia, serif; }', 'font family'],
    ['src/styles/a.css', '.a { font: 1rem/1.5 Arial; }', 'font family'],
    ['src/styles/a.css', '@media print { .a { border-top-left-radius: 4px; } }', 'corner size'],
    ['src/styles/a.css', '.a { border-radius: var(--radius) 3px; }', 'corner size'],
    ['src/styles/a.css', '.a { border-radius: var(--mine); }', 'corner size'],
    ['src/styles/a.css', '.a { box-shadow: 0 1px 2px var(--line); }', 'shadow'],
    ['src/styles/a.css', '.a { filter: drop-shadow(0 1px 2px var(--line)); }', 'shadow'],
    ['src/components/A.astro', '<style>.a { color: tomato; }</style>'],
    ['src/components/A.astro', '<p style="color: red">'],
    ['src/components/A.astro', "<p style={{ backgroundColor: 'red' }}>"],
    ['src/components/A.astro', '<p style={{ borderRadius: "4px" }}>', 'corner size'],
    ['src/components/A.astro', '<path fill="purple" />'],
    ['src/components/A.astro', '<meta name="theme-color" content="#5B21B6">'],
    ['src/components/A.astro', "<script>box.style.color = 'red';</script>"],
    ['src/components/A.astro', "<path fill={on ? 'red' : 'green'} />"],
    ['src/components/A.astro', "<script>const COLORS = ['red', 'green'];</script>"],
    ['src/components/A.astro', "<script>box.style.cssText = 'color: red';</script>"],
    ['src/components/A.astro', "<script>box.setAttribute('style', 'color: red');</script>"],
    ['src/content/docs/a.mdx', '<span style="font-family: Georgia">', 'font family'],
    ['src/content/docs/a.mdx', '<style>{`.a { color: red; }`}</style>'],
    ['public/a.webmanifest', '{ "theme_color": "#5B21B6" }'],
    ['public/a.svg', '<svg><path stroke="#5B21B6"/></svg>'],
    ['public/a.svg', '<svg><path fill="rgb(91,33,182)"/></svg>'],
    ['scripts/a.mjs', "const TILE = '#5B21B6';"],
    ['scripts/a.mjs', 'const svg = `<rect fill="purple"/>`;'],
    ['product.config.mjs', "export default { card: { background: 'oklch(0.43 0.21 293)' } };"],
    ['src/data/a.yaml', 'tint: "#5B21B6"'],
  ]) assert.deepEqual(look(file, `\n\n${line}\n`), [`${file}:3: ${kind} written outside a theme; use a token from themes/`], line);
});

test('tokens, comments, links, prose and code samples pass', () => {
  for (const [file, text] of [
    ['src/styles/a.css', '/* #5B21B6 */ .a:hover { color: var(--ink); border: 0; border-radius: var(--radius) 0; box-shadow: none; font: 1rem/1.5 var(--mono); }'],
    ['src/styles/a.css', '#fade { background: color-mix(in srgb, currentColor 12%, transparent); white-space: nowrap; }'],
    ['src/components/A.astro', '<a href="#add" style="padding: 0"><path fill="none" stroke="currentColor"/></a>'],
    ['src/content/docs/a.mdx', 'Issue #1653 is red.\n\n```css\na { color: red; }\n```\n'],
    ['scripts/a.mjs', '// was #5B21B6\nconst url = "https://example.org/#abc";\nconst color = theme.value("--accent", "light");'],
    ['scripts/a.test.mjs', "const planted = '#5B21B6';"],
  ]) assert.deepEqual(look(file, text), [], text);
});

test('an allowed file passes, and an entry that allows nothing fails', () => {
  assert.deepEqual(look('public/a.svg', '<svg fill="red"/>', { 'public/a.svg': 'why' }), []);
  assert.match(look('public/a.svg', '<svg/>', { 'public/a.svg': 'why' }).join(), /remove the entry/);
});

test('every theme sets every token and can be read in light and dark', () => {
  for (const name of themeNames()) assert.deepEqual(checkTheme(name), []);
  assert.equal(Math.round(contrast('#000000', '#FFFFFF')), 21);
});

test('a theme fails when error or success words are hard to read on the page, the top bar or a tint', (t) => {
  const home = process.cwd();
  const site = fs.mkdtempSync(path.join(os.tmpdir(), 'biomcp-site-themes-'));
  t.after(() => { process.chdir(home); fs.rmSync(site, { recursive: true }); });
  fs.mkdirSync(path.join(site, 'themes/mine'), { recursive: true });
  const css = readTheme('purple').css;
  process.chdir(site);
  for (const token of ['--bad-ink', '--ok-ink']) {
    fs.writeFileSync(path.join(site, 'themes/mine/theme.css'), css.replace(new RegExp(`${token}:[^;]*`), `${token}: #888888`));
    assert.deepEqual(checkTheme('mine').map((e) => e.match(/(--\S+) on (--\S+) .* (light|dark);/).slice(1).join(' ')),
      ['--bg', '--card', '--surface'].map((back) => `${token} ${back} light`));
  }
});

test('a token holds one value for light and one for dark', () => {
  const theme = readTheme('purple');
  assert.deepEqual([...theme.tokens.keys()].sort(), Object.keys(TOKENS).sort());
  assert.notEqual(theme.value('--bg', 'light'), theme.value('--bg', 'dark'));
  assert.match(theme.value('--shadow', 'dark'), /^0 8px 4px rgb\(0 0 0 \/ 0\.08\), 0 5px/);
  assert.match(brandFont(theme), /^\/fonts\/Fraunces/);
  assert.equal(brandFont(readTheme('blue')), undefined);
});

test('a theme may be written in any CSS layout, and a color that cannot be measured is named', (t) => {
  const home = process.cwd();
  const site = fs.mkdtempSync(path.join(os.tmpdir(), 'biomcp-site-themes-'));
  t.after(() => { process.chdir(home); fs.rmSync(site, { recursive: true }); });
  fs.mkdirSync(path.join(site, 'themes/mine'), { recursive: true });
  fs.writeFileSync(path.join(site, 'themes/.DS_Store'), '');
  const css = readTheme('purple').css;
  const write = (text) => fs.writeFileSync(path.join(site, 'themes/mine/theme.css'), text);
  process.chdir(site);
  assert.deepEqual(themeNames(), ['mine']);
  write(css.replace(/\n\s*/g, ' ').replace(/;\s*\}\s*$/, '}'));
  assert.deepEqual(checkTheme('mine'), []);
  write(css.replace(/--code-key:[^;]*/, '--code-key: #FFF'));
  assert.deepEqual(checkTheme('mine'), ['light', 'dark'].map((s) => `themes/mine/theme.css: --code-key on --card in ${s}: write #FFF as #RRGGBB, so its contrast can be measured`));
});

test('the theme served to other pages holds each of the three schemes, and prints in light', () => {
  assert.match(servedTheme('purple'), /:root \{ color-scheme: light dark; \}\n:root\[data-theme='light'\] \{ color-scheme: light; \}\n:root\[data-theme='dark'\] \{ color-scheme: dark; \}\n@media print \{ :root, :root\[data-theme\] \{ color-scheme: light; \} \}/);
});
