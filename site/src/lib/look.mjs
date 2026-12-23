// Finds a look written outside a theme: a color, font family, corner size or shadow in the site's own files.
// Test files are left out, because a test never reaches the site.
import fs from 'node:fs';
import path from 'node:path';
import { TOKENS } from './theme.mjs';

// Files that may write their own look, each with its reason.
export const ALLOWED = {
  'src/assets/go-mark-2026.svg': "GenomOncology's logo is another brand's and keeps its own colors",
};

const NAMES = `aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet brown burlywood
cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod darkgray darkgreen
darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen darkslateblue darkslategray
darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia
gainsboro ghostwhite gold goldenrod gray green greenyellow grey honeydew hotpink indianred indigo ivory khaki lavender
lavenderblush lawngreen lemonchiffon lightblue lightcoral lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey lightpink
lightsalmon lightseagreen lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen magenta
maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue mediumspringgreen mediumturquoise
mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite navy oldlace olive olivedrab orange orangered orchid
palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru pink plum powderblue purple rebeccapurple red
rosybrown royalblue saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue slateblue slategray slategrey snow
springgreen steelblue tan teal thistle tomato turquoise violet wheat white whitesmoke yellow yellowgreen`.split(/\s+/);
const NAMED = new RegExp(`(?<![\\w-])(?:${NAMES.join('|')})(?![\\w-])`, 'i');
// A link to a place on the page, such as href="#add", is not a color.
const HEX = /(?<!href=["'{`]*|url\(["']?|[\w&/-])(?:#|%23)(?:[\da-f]{8}|[\da-f]{6}|[\da-f]{3,4})(?![\w-])/i;
const FUNCTION = /(?<![\w-])(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(\s*(?:[\d.+-]|from\b|none\b|var\(|\$\{|(?:srgb|display-p3|rec2020|a98-rgb|prophoto-rgb|xyz)\b)/i;
const literal = (text) => HEX.test(text) || FUNCTION.test(text);

const PAINTS = /color|background|^border|outline|fill|stroke|shadow|decoration|^filter$|^mask|column-rule|^--/;
const KEYWORD = /^(?:none|inherit|initial|unset|revert|revert-layer|0)?$/;
const FRAMEWORK = /^--(?:sl|__sl|pagefind-ui)-/;
// The value without the theme's tokens: what is left was written by hand.
const byHand = (value, kind) =>
  value.replace(/var\(\s*(--[\w-]+)\s*\)/g, (whole, name) => (FRAMEWORK.test(name) || (Object.hasOwn(TOKENS, name) && kind.test(name)) ? ' ' : whole))
    .replace(/["'`,/]|!important/g, ' ').trim();

// What is wrong with one CSS declaration, if anything.
function wrongWith(name, value) {
  const property = name.startsWith('--') ? name : name.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`).toLowerCase();
  const words = value.replace(/url\([^)]*\)/g, ' ').replace(/--[\w-]+/g, ' ');
  if (literal(value) || (PAINTS.test(property) && NAMED.test(words))) return 'color';
  if (/radius$/.test(property) && !byHand(value, /^--radius/).split(/\s+/).every((v) => KEYWORD.test(v))) return 'corner size';
  if (/shadow$/.test(property) && !KEYWORD.test(byHand(value, /^--shadow/))) return 'shadow';
  if (/drop-shadow\(/.test(value)) return 'shadow';
  const font = byHand(value, /^--(?:font|mono)/);
  if (/font-family$|^--(?:[\w-]*-)?font$/.test(property) && !KEYWORD.test(font)) return 'font family';
  if (property === 'font' && font.split(/\s+/).length > 1 && /(?:^|\s)[a-z][\w-]*$|\)$/i.test(font)) return 'font family';
}

const blank = (text) => text.replace(/[^\n]/g, ' ');
const withoutComments = (text, file) => {
  let clean = text.replace(/\/\*[\s\S]*?\*\/|<!--[\s\S]*?-->/g, blank);
  if (!/\.(css|svg|html|mdx?)$/.test(file)) clean = clean.replace(/(^|[\s;,(){}])\/\/[^\n]*/g, (m, before) => before + blank(m.slice(before.length)));
  // Code samples in a page's text are words, not a look. {`...`} is a style or a value, not a sample.
  if (/\.mdx?$/.test(file)) clean = clean.replace(/^( *)```[\s\S]*?^\1```/gm, blank).replace(/\{`[^`]*`\}|`[^`\n]*`/g, (s) => (s[0] === '{' ? s : blank(s)));
  return clean;
};

// Every [kind, place in the text] in one file.
function* finds(text, file) {
  const page = /\.mdx?$/.test(file);
  const declarations = function* (css, at) {
    // A quoted value, such as a drawing in url("..."), may hold the signs that end a declaration.
    const flat = css.replace(/"[^"\n]*"|'[^'\n]*'/g, (s) => s.replace(/[;{}]/g, ' '));
    for (const m of flat.matchAll(/(?<=^|[;{}\s"'`,])(--[\w-]+|-?[a-zA-Z][\w-]*)["']?\s*:\s*([^;{}]*(?:\$\{[^}]*\}[^;{}]*)*)(?=[;}]|$)/g)) {
      const kind = wrongWith(m[1], css.slice(m.index + m[0].length - m[2].length, m.index + m[0].length));
      if (kind) yield [kind, at + m.index];
    }
  };
  if (file.endsWith('.css')) yield* declarations(text, 0);
  for (const m of text.matchAll(/<style\b[^>]*>([\s\S]*?)<\/style>/g)) if (!file.endsWith('.css')) yield* declarations(m[1], m.index + m[0].indexOf('>') + 1);
  for (const m of text.matchAll(/\b(?:style["']?\s*[=,]|cssText\s*=)\s*(?:\{\{([\s\S]*?)\}\}|\{?\\?(["'`])([\s\S]*?)\\?\2)/g)) {
    const css = m[1] === undefined ? m[3] : m[1].replace(/,(?=\s*["']?[\w-]+["']?\s*:|\s*$)/g, ';');
    yield* declarations(css, m.index + m[0].indexOf(m[1] ?? m[3]));
  }
  // Colors and fonts in the attributes of a drawing, and the theme-color tag.
  for (const m of text.matchAll(/(?<![\w-])(fill|stroke|stop-color|flood-color|lighting-color|bgcolor|color|content|font-family|font)\s*=\s*\{?\\?(["'`])(.*?)\\?\2/gi)) {
    const [, name, , value] = m;
    if (literal(value) || (name !== 'content' && NAMED.test(value))) yield ['color', m.index];
    else if (/^font/i.test(name) && !KEYWORD.test(byHand(value, /^--(?:font|mono)/))) yield ['font family', m.index];
  }
  if (page || file.endsWith('.css')) return;
  // Scripts, settings and the script part of a component: any color, and each quoted style.
  text = text.replace(/<style\b[^>]*>[\s\S]*?<\/style>/g, blank);
  for (const m of text.matchAll(new RegExp(`${HEX.source}|${FUNCTION.source}`, 'gi'))) yield ['color', m.index];
  // A color's name alone in quotes, in a choice or a list: fill={on ? 'red' : 'green'}.
  for (const m of text.matchAll(/(?:color|palette|fill|stroke|background|border)[\w-]*["']?\s*[:=][^\n;]*?(["'`])([a-z]+)\1/gi)) {
    const end = text.indexOf('\n', m.index);
    if ([...text.slice(m.index, end < 0 ? undefined : end).split(';')[0].matchAll(/(["'`])([a-z]+)\1/gi)].some((w) => NAMES.includes(w[2].toLowerCase()))) yield ['color', m.index];
  }
  for (const m of text.matchAll(/["']?([\w-]+)["']?\]?\s*(?::|=|,)\s*(["'`])((?:(?!\2)[^\n])*)\2/g)) {
    if (!/^--|color$|^(?:background|border|outline|fill|stroke)|shadow$|radius$|^font(?:-?family)?$/i.test(m[1])) continue;
    const kind = wrongWith(m[1], m[3]);
    // Words about a token, as in src/lib/theme.mjs, are not its value.
    if (kind && !(m[1].startsWith('--') && kind !== 'color' && !/\d|serif|mono/.test(m[3]))) yield [kind, m.index];
  }
}

const SCANNED = /(?<!\.test)\.(?:css|astro|[cm]?[jt]s|[jt]sx|mdx?|html|svg|ya?ml|json|webmanifest)$/;

export function checkLook(site, allowed = ALLOWED) {
  const files = [
    ...['src', 'public', 'scripts'].flatMap((dir) => fs.readdirSync(path.join(site, dir), { recursive: true }).map((f) => path.join(dir, f))),
    ...fs.readdirSync(site),
  ].filter((f) => SCANNED.test(f) && !f.startsWith('package') && fs.statSync(path.join(site, f)).isFile()).sort();
  const errors = [];
  const used = new Set();
  for (const file of files) {
    const text = withoutComments(fs.readFileSync(path.join(site, file), 'utf8'), file);
    const seen = new Set();
    for (const [kind, at] of finds(text, file)) seen.add(`${text.slice(0, at).split('\n').length}: ${kind}`);
    if (!seen.size) continue;
    if (Object.hasOwn(allowed, file)) { used.add(file); continue; }
    errors.push(...[...seen].sort((a, b) => Number.parseInt(a, 10) - Number.parseInt(b, 10)).map((s) => `${file}:${s} written outside a theme; use a token from themes/`));
  }
  for (const file of Object.keys(allowed)) if (!used.has(file)) errors.push(`${file}: allowed in src/lib/look.mjs, but it writes no look; remove the entry`);
  return errors;
}
