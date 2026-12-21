// Run before deploy, separately from the offline site build.
import { readFile, writeFile } from 'node:fs/promises';

const file = new URL('../src/data/site.json', import.meta.url);
const site = JSON.parse(await readFile(file, 'utf8'));
const response = await fetch(`https://api.github.com/repos${new URL(site.repo).pathname}`, {
  signal: AbortSignal.timeout(10000),
});
if (!response.ok) throw new Error(`GitHub returned HTTP ${response.status}`);
const { stargazers_count: stars } = await response.json();
if (!Number.isSafeInteger(stars) || stars < 0) throw new Error('Missing or invalid GitHub star count');
site.githubStars = stars;
await writeFile(file, JSON.stringify(site, null, 2) + '\n');
console.log(`GitHub stars: ${stars}`);
