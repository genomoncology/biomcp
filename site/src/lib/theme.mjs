// Reads a theme: themes/NAME/theme.css, the only place that writes a color, font, corner or shadow.
// Run from site/, as every script here is; the build bundles this file, so its own address says nothing.
import fs from 'node:fs';
import path from 'node:path';
import product from '../../product.config.mjs';

export const SCHEMES = ['light', 'dark'];

// Every token, and what it paints. Pages served beside the documentation load the theme too, and may pair a
// new page with a theme file from before a deploy, so a name here is never removed or given another meaning.
export const TOKENS = {
  '--font': 'text',
  '--font-head': 'headings',
  '--font-brand': "the product's name",
  '--mono': 'code',
  '--radius': 'corners of small controls: copy buttons, fields, menu links',
  '--radius-l': 'corners of the search box and panels',
  '--radius-button': 'corners of the main buttons',
  '--radius-code': 'corners of code blocks and the address box',
  '--shadow': 'the shadow under a small panel, such as the phone contents list',
  '--shadow-pop': 'the shadow under a dialog, such as search',
  '--scrim': 'the cover over the page behind a dialog',
  '--bg': 'the page',
  '--card': 'the top bar and code blocks',
  '--surface': 'a tint on the page: inline code by day, the search panel, menu hover',
  '--line': 'thin rules and table lines, and inline code by night',
  '--line-strong': 'the border of a control',
  '--ink': 'text',
  '--ink-strong': 'headings, menu names and bold text',
  '--muted': 'captions, comments in code and other quiet text',
  '--accent': 'the main button, the focus ring and the icon tile by day',
  '--accent-ink': 'text on the accent',
  '--accent-soft': 'a tint of the accent, behind text',
  '--link': 'links, and the current page in the menu',
  '--ok-ink': 'words that say something worked; the "Copied!" note, with --bg for its text',
  '--bad-ink': 'words that say something failed; a button that deletes, with --bg for its text',
  '--code-ink': 'plain code and punctuation',
  '--code-string': 'quoted text in code',
  '--code-word': 'words typed after a command',
  '--code-name': 'commands, options and variables in code',
  '--code-number': 'numbers and escapes in code',
  '--code-key': 'JSON names, pipes and keywords in code',
};

// The pairs a reader sees: [front, backs, least contrast].
const PAIRS = [
  ...['--ink', '--ink-strong', '--muted', '--link'].map((front) => [front, ['--bg', '--card', '--surface', '--line', '--accent-soft'], 4.5]),
  ...Object.keys(TOKENS).filter((t) => t.startsWith('--code-')).map((front) => [front, ['--card'], 4.5]),
  ['--accent-ink', ['--accent'], 4.5],
  ['--accent-soft', ['--link'], 4.5], // the current page in the menu, by night
  ['--bg', ['--link'], 4.5], // and by day
  ['--ok-ink', ['--bg', '--card', '--surface'], 4.5], // contrast is the same both ways, so --bg reads on them too
  ['--bad-ink', ['--bg', '--card', '--surface'], 4.5],
  ['--accent', ['--card'], 4.5], // the repository link in the top bar
  ['--line-strong', ['--bg', '--card', '--surface'], 3],
  ['--accent', ['--bg', '--card', '--surface', '--accent-soft'], 3], // the focus ring and the main button
];

export const themeNames = () => fs.readdirSync('themes', { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name).sort();
export const themeFile = (file, name = product.theme) => path.resolve('themes', name, file);

// The text between the bracket at `at` and its partner.
function inside(text, at) {
  let depth = 0;
  for (let i = at; i < text.length; i++) {
    if (text[i] === '(') depth++;
    if (text[i] === ')' && --depth === 0) return text.slice(at + 1, i);
  }
  throw new Error(`no closing bracket: ${text}`);
}

const withoutComments = (file) => fs.readFileSync(file, 'utf8').replace(/\/\*[\s\S]*?\*\//g, '').replace(/\n{2,}/g, '\n').trimStart();

export function readTheme(name = product.theme) {
  const css = withoutComments(themeFile('theme.css', name));
  const tokens = new Map([...css.matchAll(/(?<=^|[;{\s])(--[\w-]+)\s*:\s*([^;}]+)/g)].map(([, token, value]) => [token, value.replace(/\s+/g, ' ').trim()]));
  // A token's value in one scheme, with every var() and light-dark() worked out.
  const value = (token, scheme) => {
    if (!tokens.has(token)) throw new Error(`themes/${name}/theme.css has no ${token}`);
    let text = tokens.get(token);
    for (let at; (at = text.search(/\b(var|light-dark)\(/)) >= 0; ) {
      const open = text.indexOf('(', at);
      const body = inside(text, open);
      const comma = body.search(/,(?![^(]*\))/);
      const chosen = text.startsWith('var', at) ? value(body.trim(), scheme) : (scheme === 'light' ? body.slice(0, comma) : body.slice(comma + 1)).trim();
      text = text.slice(0, at) + chosen + text.slice(open + body.length + 2);
    }
    return text;
  };
  return { name, css, tokens, value };
}

// What /theme/theme.css holds: the theme, and the rules that choose its light or dark side.
export const servedTheme = (name) => withoutComments('src/styles/scheme.css') + readTheme(name).css;

export const channels = (hex) => {
  const [, r, g, b] = /^#(..)(..)(..)$/.exec(hex) ?? [];
  if (!r) throw new Error(`write ${hex} as #RRGGBB, so its contrast can be measured`);
  return [r, g, b].map((c) => Number.parseInt(c, 16));
};
const luminance = (hex) => {
  const [r, g, b] = channels(hex).map((c) => c / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
export function contrast(a, b) {
  const [dark, light] = [luminance(a), luminance(b)].sort((x, y) => x - y);
  return (light + 0.05) / (dark + 0.05);
}

// Every theme sets every token and nothing else, and its colors can be read, in light and dark.
export function checkTheme(name) {
  const theme = readTheme(name);
  const file = `themes/${name}/theme.css`;
  const errors = [
    ...Object.keys(TOKENS).filter((t) => !theme.tokens.has(t)).map((t) => `${file}: lacks ${t} (${TOKENS[t]})`),
    ...[...theme.tokens.keys()].filter((t) => !Object.hasOwn(TOKENS, t)).map((t) => `${file}: sets ${t}, which TOKENS in src/lib/theme.mjs does not describe`),
  ];
  if (errors.length) return errors;
  for (const scheme of SCHEMES) for (const [front, backs, least] of PAIRS) for (const back of backs) {
    let ratio;
    try { ratio = contrast(theme.value(front, scheme), theme.value(back, scheme)); } catch (e) { errors.push(`${file}: ${front} on ${back} in ${scheme}: ${e.message}`); continue; }
    if (ratio < least) errors.push(`${file}: ${front} on ${back} is ${ratio.toFixed(2)} to 1 in ${scheme}; it needs ${least}`);
  }
  return errors;
}

// The file in public/fonts/ that draws the product's name, if the theme brings one.
export function brandFont({ css, value } = readTheme()) {
  const family = value('--font-brand', 'light').split(',')[0].replace(/['"]/g, '').trim();
  const face = [...css.matchAll(/@font-face\s*\{([^}]*)\}/g)].map((m) => m[1]).find((f) => f.includes(`'${family}'`));
  return face?.match(/url\('([^']+)'\)/)?.[1];
}
