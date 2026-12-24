// The header's star count in a real browser. Run from site/ after the build, with playwright and
// axe-core on NODE_PATH: node --test scripts/stars.test.mjs
// PICTURES=folder also saves the header before and after the count changes.
import assert from 'node:assert/strict';
import path from 'node:path';
import { describe, test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import site from '../src/data/site.json' with { type: 'json' };
import { openPage, pictures, violations } from './browser.mjs';

const saved = String(site.githubStars);
const routes = { home: '/', docs: '/getting-started/first-query/' };
const count = (page) => page.locator('header .right-group .stars');
const shown = (page) => count(page).innerText({ timeout: 3000 });
const json = (res, body) => res.writeHead(200, { 'content-type': 'application/json' }).end(body);

// Opens a page and holds its request for the count until the test answers it.
async function open(t, route, options) {
  let arrived;
  const asked = new Promise((done) => { arrived = done; });
  const opened = await openPage(t, route, { stars: arrived, ...options });
  const reply = await Promise.race([asked, sleep(3000)]);
  assert.ok(reply, 'the page never asked for /stars.json');
  return { ...opened, reply };
}

// Where every visible part of the header is, with the words before the count.
const places = (page) => page.evaluate(() => {
  const words = document.createRange();
  words.selectNodeContents(document.querySelector('header .right-group .repository').firstChild);
  return [words, ...document.querySelectorAll('header, header *')].map((part) => part.getBoundingClientRect())
    .filter((box) => box.width).map((box) => [box.x, box.y, box.width, box.height].join(' '));
});

describe('the star count', { concurrency: 4 }, () => {
  for (const [name, route] of Object.entries(routes)) {
    for (const width of [320, 390, 820, 1440]) {
      for (const colorScheme of ['light', 'dark']) {
        for (const [from, to] of [['701', '705'], ['999', '1000']]) {
          test(`${name} at ${width} px, ${colorScheme}: ${from} becomes ${to} and nothing moves`, async (t) => {
            const { page, base, logged, requests, reply } = await open(t, route, { width, colorScheme });
            const picture = (stars) => pictures && page.screenshot({ path: path.join(pictures, `${name}-${width}-${colorScheme}-${stars}.png`), clip: { x: 0, y: 0, width, height: 120 } });
            assert.equal(await shown(page), saved);
            await count(page).evaluate((span, text) => { span.textContent = text; }, from);
            const before = await places(page);
            await picture(from);
            json(reply, `{"stars":${to}}`);
            await count(page).filter({ hasText: to }).waitFor({ timeout: 3000 });
            assert.deepEqual(await places(page), before);
            await picture(to);
            assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'the page scrolls sideways');
            assert.deepEqual(await violations(page), []);
            assert.deepEqual(logged, []);
            assert.deepEqual(requests.filter((url) => url.endsWith('.json')), [`${base}/stars.json`]);
            assert.deepEqual(requests.filter((url) => !url.startsWith(`${base}/`) && !url.startsWith('data:')), []);
          });
        }
      }
    }
  }

  test("the build's own file gives the saved count and an empty console", async (t) => {
    const { page, base, logged, requests } = await openPage(t, routes.docs);
    assert.deepEqual(await (await fetch(`${base}/stars.json`)).json(), { stars: site.githubStars });
    await page.waitForLoadState('networkidle');
    assert.ok(requests.includes(`${base}/stars.json`), 'the page never asked for /stars.json');
    assert.equal(await shown(page), saved);
    assert.deepEqual(logged, []);
  });

  // The browser writes its own console line when a request fails, so these check only the count.
  const failures = {
    'a 404, which the server gives until its first count,': (res) => res.writeHead(404).end(),
    'a server error': (res) => res.writeHead(500).end('{"stars":705}'),
    'a broken connection': (res) => {
      res.writeHead(200, { 'content-length': 13 }).write('{"stars":7');
      setTimeout(() => res.destroy(), 100);
    },
  };
  for (const [name, answer] of Object.entries(failures)) {
    test(`${name} leaves the saved count`, async (t) => {
      const { page, reply } = await open(t, routes.docs);
      answer(reply);
      await sleep(500);
      assert.equal(await shown(page), saved);
    });
  }

  const bad = {
    'a page instead of a count': (res) => json(res, '<!doctype html>'),
    'an empty reply': (res) => json(res, ''),
    ...Object.fromEntries(['null', '{}', '{"stars":null}', '{"stars":"705"}', '{"stars":-1}', '{"stars":70.5}', '{"stars":1e99}'].map((body) => [body, (res) => json(res, body)])),
  };
  for (const [name, answer] of Object.entries(bad)) {
    test(`${name} leaves the saved count and an empty console`, async (t) => {
      const { page, logged, reply } = await open(t, routes.docs);
      answer(reply);
      await sleep(500);
      assert.equal(await shown(page), saved);
      assert.deepEqual(logged, []);
    });
  }

  test('a slow reply leaves the saved count', async (t) => {
    const { page, logged, reply } = await open(t, routes.docs);
    await sleep(5500);
    json(reply, '{"stars":705}');
    await sleep(500);
    assert.equal(await shown(page), saved);
    assert.deepEqual(logged, []);
  });

  test('with scripts off the saved count shows', async (t) => {
    const { page, requests } = await openPage(t, routes.docs, { javaScriptEnabled: false });
    assert.equal(await shown(page), saved);
    assert.deepEqual(requests.filter((url) => url.endsWith('/stars.json')), []);
  });
});
