// The connection address in a real browser. Run from site/ after the build, with playwright and
// axe-core on NODE_PATH: node --test scripts/address.test.mjs
// PICTURES=folder also saves each page before and after a tap.
import assert from 'node:assert/strict';
import path from 'node:path';
import { describe, test } from 'node:test';
import { openPage, pictures, violations } from './browser.mjs';

const address = 'https://biomcp.org/mcp';
const routes = {
  home: '/',
  connect: '/getting-started/use-the-mcp/',
  'claude-desktop': '/getting-started/mcp-clients/claude-desktop/',
};

async function open(t, route, options) {
  const { page, touch } = await openPage(t, route, { permissions: ['clipboard-read', 'clipboard-write'], ...options });
  const box = page.locator('.bm-address');
  return { page, box, phone: touch, button: box.getByRole('button', { name: 'Copy address', exact: true }), status: box.getByRole('status') };
}

describe('the connection address', { concurrency: 4 }, () => {
  for (const [name, route] of Object.entries(routes)) {
    for (const width of [320, 390, 820, 1440]) {
      for (const colorScheme of ['light', 'dark']) {
        test(`${name} at ${width} px, ${colorScheme}`, async (t) => {
          const { page, box, phone, button, status } = await open(t, route, { width, colorScheme });
          const picture = (when) => pictures && page.screenshot({ path: path.join(pictures, `${name}-${width}-${colorScheme}-${when}.png`) });
          await box.scrollIntoViewIfNeeded();
          await picture('before');
          const line = await box.locator('code').boundingBox();
          const icon = await button.boundingBox();
          assert.ok(icon.y >= line.y && icon.y + icon.height <= line.y + line.height,
            `icon ${icon.y} to ${icon.y + icon.height} lies outside the address line ${line.y} to ${line.y + line.height}`);
          const textLines = await box.locator('code').evaluate((code) => {
            const range = document.createRange();
            range.selectNodeContents(code);
            return new Set([...range.getClientRects()].map((r) => r.top)).size;
          });
          assert.equal(textLines, 1, 'the address wraps');
          assert.ok(icon.width >= 44 && icon.height >= 44, `touch area ${icon.width} by ${icon.height}`);
          assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'the page scrolls sideways');
          assert.deepEqual(await violations(page), []);

          await (phone ? button.tap() : button.click());
          await status.filter({ hasText: 'Copied' }).waitFor();
          await picture('after');
          assert.deepEqual(await violations(page), []);
          assert.equal(await page.evaluate(() => navigator.clipboard.readText()), address);
          await page.waitForFunction(() => !document.querySelector('.bm-address [role=status]').textContent, null, { timeout: 5000 });
        });
      }
    }
  }

  test('a blocked copy selects the address and says so', async (t) => {
    const { page, button, status } = await open(t, routes.connect, { width: 320, permissions: [] });
    await page.evaluate(() => { navigator.clipboard.writeText = () => Promise.reject(new Error('blocked')); });
    await button.tap();
    await status.filter({ hasText: 'selected' }).waitFor();
    assert.equal(await page.evaluate(() => getSelection().toString().trim()), address);
    if (pictures) await page.screenshot({ path: path.join(pictures, 'connect-320-light-blocked.png') });
    assert.deepEqual(await violations(page), []);
  });

  test('the keyboard reaches the icon, shows focus and copies', async (t) => {
    const { page, box, button, status } = await open(t, routes.home, { width: 1440 });
    await box.locator('code').click();
    await page.keyboard.press('Tab');
    assert.ok(await button.evaluate((b) => b === document.activeElement));
    assert.notEqual(await button.evaluate((b) => getComputedStyle(b).outlineStyle), 'none');
    if (pictures) await page.screenshot({ path: path.join(pictures, 'home-1440-light-focus.png') });
    await page.keyboard.press('Enter');
    await status.filter({ hasText: 'Copied' }).waitFor();
    assert.equal(await page.evaluate(() => navigator.clipboard.readText()), address);
  });
});
