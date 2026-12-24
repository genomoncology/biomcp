// Writes the files hosts and crawlers read at fixed addresses:
//   robots.txt     allows every crawler and names the sitemap
//   sitemap.xml    the same sitemap index as Astro's sitemap-index.xml, at the classic address
//   schemas/       the JSON Schema of every reply format, as checked in with the program
//   favicon.svg, favicon.ico, apple-touch-icon.png and social-card.png, in the theme's colors
//   theme/         the theme in use, for pages served beside the documentation: theme.css and the two marks
//   redirects.json direct 301s for pages and their Markdown twins
//   version.json   the version, the commit of this site's source, the program's build commit
//                  when it reports one, and the build time
//   stars.json     the saved star count, for a site served without the server that keeps a newer one
// install.sh is copied byte for byte from the release installer.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { serverRedirects } from './redirects.mjs';
import product from '../product.config.mjs';
import site from '../src/data/site.json' with { type: 'json' };
import { SCHEMAS, schemaFiles } from '../src/lib/schemas.mjs';
import { copyInstaller } from '../src/lib/installer.mjs';
import { binaryInfo } from '../src/lib/binary.mjs';
import { writeIcons } from '../src/lib/icons.mjs';
import { servedTheme, themeFile } from '../src/lib/theme.mjs';

const dist = path.resolve('dist');
copyInstaller(dist);
fs.mkdirSync(path.join(dist, 'schemas'), { recursive: true });
for (const f of schemaFiles()) fs.copyFileSync(path.join(SCHEMAS, f), path.join(dist, 'schemas', f));
await writeIcons(dist);
fs.copyFileSync(themeFile('social-card.png'), path.join(dist, 'social-card.png'));
fs.mkdirSync(path.join(dist, 'theme'), { recursive: true });
fs.writeFileSync(path.join(dist, 'theme/theme.css'), servedTheme());
for (const mark of ['mark-light.svg', 'mark-dark.svg']) fs.copyFileSync(themeFile(mark), path.join(dist, 'theme', mark));
fs.writeFileSync(path.join(dist, 'redirects.json'), JSON.stringify(serverRedirects(), null, 2) + '\n');
const abs = (p) => new URL(p, product.site).href;

fs.writeFileSync(path.join(dist, 'robots.txt'), `User-agent: *\nAllow: /\n\nSitemap: ${abs('/sitemap.xml')}\n`);
fs.copyFileSync(path.join(dist, 'sitemap-index.xml'), path.join(dist, 'sitemap.xml'));

const git = (...a) => {
  const r = spawnSync('git', a, { encoding: 'utf8' });
  return r.status === 0 ? r.stdout.trim() : null;
};
const info = binaryInfo();
const commit = git('rev-parse', 'HEAD');
const version = {
  version: site.version,
  commit,
  short: commit ? commit.slice(0, 7) : null,
  branch: git('rev-parse', '--abbrev-ref', 'HEAD'),
  built: new Date().toISOString(),
  program: { version: info.version, commit: info.commit },
};
fs.writeFileSync(path.join(dist, 'version.json'), JSON.stringify(version, null, 2) + '\n');
fs.writeFileSync(path.join(dist, 'stars.json'), JSON.stringify({ stars: site.githubStars }));
console.log(`host files: schemas/, redirects.json, robots.txt, sitemap.xml, stars.json, version.json (${site.version}${info.commit ? `, program commit ${info.commit.slice(0, 7)}` : ''})`);
