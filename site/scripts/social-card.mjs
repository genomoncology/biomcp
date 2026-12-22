// Draws themes/NAME/social-card.png for every theme (src/lib/social-card.mjs).
// It needs Playwright with Chromium, which the site build does not: run it after changing a theme, a mark
// or the card's words, and commit the pictures.
//   NODE_PATH=$(npm root -g) npm run social-card
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { cardHtml, stamp } from '../src/lib/social-card.mjs';
import { readTheme, themeFile, themeNames } from '../src/lib/theme.mjs';

// Playwright from the site's packages, or from NODE_PATH (a global install).
const { chromium } = await import('playwright').catch(() => createRequire(path.join(process.env.NODE_PATH ?? '', 'x'))('playwright'));
// Smooth letters in shades of their own color, so no edge has a stray tint.
const browser = await chromium.launch({ args: ['--disable-lcd-text'] });
for (const name of themeNames()) {
  const theme = readTheme(name);
  const tab = await browser.newPage({ viewport: { width: 1200, height: 630 } });
  // The theme asks for its fonts at /fonts/, where the site serves them.
  await tab.route('https://card.invalid/**', (route) => {
    const { pathname } = new URL(route.request().url());
    return pathname === '/' ? route.fulfill({ contentType: 'text/html', body: cardHtml(theme) }) : route.fulfill({ path: path.resolve('public', pathname.slice(1)) });
  });
  await tab.goto('https://card.invalid/', { waitUntil: 'networkidle' });
  await tab.evaluate(() => document.fonts.ready);
  fs.writeFileSync(themeFile('social-card.png', name), await stamp(await tab.screenshot(), theme));
  await tab.close();
  console.log(`wrote themes/${name}/social-card.png`);
}
await browser.close();
