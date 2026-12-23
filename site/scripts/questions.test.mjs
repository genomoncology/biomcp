// The homepage questions in a real browser. Run from site/ after the build, with playwright and
// axe-core on NODE_PATH: node --test scripts/questions.test.mjs
// PICTURES=folder also saves the page with the first question's commands shut and open.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { describe, test } from 'node:test';
import questions from '../src/data/homepage-questions.json' with { type: 'json' };
import { openPage, pictures, violations } from './browser.mjs';

const openOnes = (page) => page.locator('.bm-question').evaluateAll((all) => all.flatMap((q, i) => (q.open ? [i] : [])));
const fits = (page) => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth);

describe('the homepage questions', { concurrency: 4 }, () => {
  for (const [width, height] of [[320, 640], [390, 844], [820, 1180], [1440, 900]]) {
    for (const colorScheme of ['light', 'dark']) {
      test(`each opens by touch or mouse at ${width} px, ${colorScheme}`, async (t) => {
        const { page, touch } = await openPage(t, '/', { width, height, colorScheme });
        const press = (target) => (touch ? target.tap() : target.click());
        const picture = (when) => pictures && page.screenshot({ path: path.join(pictures, `questions-${width}-${colorScheme}-${when}.png`), fullPage: true });
        assert.deepEqual(await openOnes(page), [0]);
        await picture('open');
        if (width === 820) {
          const screens = await page.evaluate(() => document.documentElement.scrollHeight / innerHeight);
          assert.ok(screens <= 1.5, `the page is ${screens} screens tall`);
        }
        for (const [i, q] of questions.entries()) {
          const item = page.locator('.bm-question').nth(i);
          if (i) await press(item.locator(':scope > summary'));
          assert.deepEqual(await openOnes(page), [i]);
          assert.deepEqual(await item.locator('li').allInnerTexts(), q.steps);
          const commands = item.locator('pre');
          assert.equal(await commands.isVisible(), false);
          await press(item.getByText('behind this'));
          assert.equal(await commands.isVisible(), true);
          const copied = await commands.evaluate((pre) => { getSelection().selectAllChildren(pre); return getSelection().toString(); });
          assert.deepEqual(copied.trim().split(/\s*\n\s*/), q.commands);
          await page.evaluate(() => getSelection().removeAllRanges());
          assert.ok(await fits(page), 'the page scrolls sideways');
          assert.deepEqual(await violations(page), []);
          if (!i) await picture('commands');
        }
      });
    }
  }

  test('each opens by keyboard and shows focus', async (t) => {
    const { page } = await openPage(t, '/', { width: 1440 });
    const enter = async (target) => {
      assert.ok(await target.evaluate((e) => e === document.activeElement), 'Tab skipped it');
      assert.notEqual(await target.evaluate((e) => getComputedStyle(e).outlineStyle), 'none');
      await page.keyboard.press('Enter');
    };
    await page.locator('.bm-question > summary').first().focus();
    for (const i of questions.keys()) {
      const item = page.locator('.bm-question').nth(i);
      if (i) {
        await page.keyboard.press('Tab');
        await enter(item.locator(':scope > summary'));
      }
      assert.deepEqual(await openOnes(page), [i]);
      await page.keyboard.press('Tab');
      await enter(item.locator('.bm-steps summary'));
      assert.equal(await item.locator('pre').isVisible(), true);
    }
  });

  test('the Markdown copy holds every step and command', () => {
    const copy = fs.readFileSync('dist/index.md', 'utf8');
    for (const q of questions) {
      for (const line of [q.work, q.question, ...q.steps, ...q.commands]) assert.ok(copy.includes(line), line);
    }
  });
});
