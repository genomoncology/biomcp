// The built site in a real browser, for the *.test.mjs files that need one.
import fs from 'node:fs';
import http from 'node:http';
import { createRequire } from 'node:module';
import path from 'node:path';

const load = createRequire(path.join(process.env.NODE_PATH ?? 'node_modules', 'x'));
const { chromium } = load('playwright');
const axe = load('axe-core');
export const pictures = process.env.PICTURES;
if (pictures) fs.mkdirSync(pictures, { recursive: true });

const types = { '.html': 'text/html; charset=utf-8', '.css': 'text/css', '.js': 'text/javascript', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.ttf': 'font/ttf' };
// `stars` answers /stars.json in place of the build's file, as the published site's server does.
async function serve(t, stars) {
  const server = http.createServer((req, res) => {
    const { pathname } = new URL(req.url, 'http://x');
    if (stars && pathname === '/stars.json') return stars(res);
    let file = path.join('dist', pathname);
    if (file.endsWith('/')) file += 'index.html';
    if (!fs.existsSync(file)) return res.writeHead(404).end();
    res.writeHead(200, { 'content-type': types[path.extname(file)] ?? 'application/octet-stream' });
    fs.createReadStream(file).pipe(res);
  });
  await new Promise((done) => server.listen(0, '127.0.0.1', done));
  t.after(() => { server.close(); server.closeAllConnections(); });
  return `http://127.0.0.1:${server.address().port}`;
}

// Each test has its own server and browser, so tests that run together share no reply or clipboard.
// `logged` and `requests` fill with what the page writes to the console and asks for.
export async function openPage(t, route, { width = 390, height = 900, colorScheme = 'light', permissions = [], javaScriptEnabled = true, stars } = {}) {
  const base = await serve(t, stars);
  const touch = width < 1000;
  const browser = await chromium.launch();
  t.after(() => browser.close());
  const context = await browser.newContext({ viewport: { width, height }, colorScheme, hasTouch: touch, isMobile: touch, permissions, javaScriptEnabled });
  const page = await context.newPage();
  const logged = [];
  const requests = [];
  page.on('console', (message) => logged.push(message.text()));
  page.on('pageerror', (error) => logged.push(String(error)));
  context.on('request', (request) => requests.push(request.url()));
  await page.goto(base + route);
  await page.evaluate(() => document.fonts.ready);
  return { page, touch, base, logged, requests };
}

export async function violations(page) {
  await page.evaluate(axe.source);
  return page.evaluate(async () => (await axe.run()).violations.map((v) => [v.id, v.nodes[0].target]));
}
