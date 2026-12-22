// Fails on a color, font family, corner size or shadow written outside a theme, and on a theme that lacks a
// token or whose colors are hard to read. It needs no build:
//   node scripts/check-look.mjs [SITE_FOLDER]
import { checkLook } from '../src/lib/look.mjs';
import { checkCards } from '../src/lib/social-card.mjs';
import { checkTheme, themeNames } from '../src/lib/theme.mjs';

const site = process.argv[2];
const errors = [...checkLook(site ?? '.'), ...(site ? [] : [...themeNames().flatMap(checkTheme), ...(await checkCards())])];
if (errors.length) {
  console.error(`${errors.length} look failure(s):\n${errors.join('\n')}`);
  process.exit(1);
}
console.log(`look checked: ${themeNames().join(' and ')}`);
