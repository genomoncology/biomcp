// The built site in a real browser, for the *.test.mjs files that need one.
import fs from 'node:fs';
import http from 'node:http';
import { createRequire } from 'node:module';
import path from 'node:path';
import { after, before } from 'node:test';

const load = createRequire(path.join(process.env.NODE_PATH ?? 'node_modules', 'x'));
const { chromium } = load('playwright');
const axe = load('axe-core');
export const pictures = process.env.PICTURES;

const types = { '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.ttf': 'font/ttf' };
const server = http.createServer((req, res) => {
  let file = path.join('dist', new URL(req.url, 'http://x').pathname);
  if (file.endsWith('/')) file += 'index.html';
  if (!fs.existsSync(file)) { res.writeHead(404).end(); return; }
  res.writeHead(200, { 'content-type': types[path.extname(file)] ?? 'application/octet-stream' });
  fs.createReadStream(file).pipe(res);
});
let base;
before(async () => {
  await new Promise((done) => server.listen(0, '127.0.0.1', done));
  base = `http://127.0.0.1:${server.address().port}`;
  if (pictures) fs.mkdirSync(pictures, { recursive: true });
});
after(() => server.close());

// Each test has its own browser, so tests that run together don't share a clipboard.
export async function openPage(t, route, { width = 390, height = 900, colorScheme = 'light', permissions = [] } = {}) {
  const touch = width < 1000;
  const browser = await chromium.launch();
  t.after(() => browser.close());
  const context = await browser.newContext({ viewport: { width, height }, colorScheme, hasTouch: touch, isMobile: touch, permissions });
  const page = await context.newPage();
  await page.goto(base + route);
  await page.evaluate(() => document.fonts.ready);
  return { page, touch };
}

export async function violations(page) {
  await page.evaluate(axe.source);
  return page.evaluate(async () => (await axe.run()).violations.map((v) => [v.id, v.nodes[0].target]));
}
