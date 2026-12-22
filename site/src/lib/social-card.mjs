// The 1200x630 card that link previews show for every page, drawn in the theme's night colors.
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';
import product from '../../product.config.mjs';
import { readTheme, themeFile, themeNames } from './theme.mjs';

export function cardHtml(theme) {
  const { tagline, command } = product.socialCard;
  const mark = fs.readFileSync(themeFile('mark-dark.svg', theme.name)).toString('base64');
  return `<!doctype html><html data-theme="dark"><head><meta charset="utf-8"><style>
${theme.css}
:root { color-scheme: dark; }
* { margin: 0; box-sizing: border-box; }
body { width: 1200px; height: 630px; background: var(--bg); color: var(--ink-strong); font-family: var(--font);
  display: flex; flex-direction: column; justify-content: space-between; padding: 72px 88px; }
.top { display: flex; align-items: center; gap: 36px; }
.top img { height: 150px; }
.name { font-family: var(--font-brand); font-weight: 700; font-size: 112px; line-height: 1; letter-spacing: -1px; }
.tag { margin-top: 28px; font-size: 46px; line-height: 1.25; max-width: 1000px; font-weight: 400; }
.foot { display: flex; justify-content: space-between; align-items: center; font-family: var(--mono); font-size: 32px; color: var(--muted); }
.foot b { color: var(--accent); font-weight: inherit; }
.rule { height: 8px; width: 160px; background: var(--accent); border-radius: var(--radius); }
</style></head><body>
<div class="top"><img src="data:image/svg+xml;base64,${mark}" alt=""><span class="name">${product.name}</span></div>
<div><div class="rule"></div><p class="tag">${tagline}</p></div>
<div class="foot"><span><b>$</b> ${command}</span><span>${new URL(product.site).host}</span></div>
</body></html>`;
}

// The picture carries a digest of the page it was drawn from, so a card that no longer fits its theme is caught.
const digest = (theme) => createHash('sha256').update(cardHtml(theme)).digest('hex');
export const stamp = (png, theme) => sharp(png).withExif({ IFD0: { ImageDescription: digest(theme) } }).png({ compressionLevel: 9 }).toBuffer();

export async function checkCards() {
  const errors = [];
  for (const name of themeNames()) {
    const file = themeFile('social-card.png', name);
    const made = fs.existsSync(file) && (await sharp(fs.readFileSync(file)).metadata()).exif?.includes(digest(readTheme(name)));
    if (!made) errors.push(`${path.relative('.', file)}: missing, or drawn before its theme, mark or words changed; run: npm run social-card`);
  }
  return errors;
}
