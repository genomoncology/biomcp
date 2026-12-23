import assert from 'node:assert/strict';
import test from 'node:test';
import { wholeWordsInHtml, wholeWordsInLine } from '../src/lib/whole-words.mjs';

test('options and long words are marked without changing the text', () => {
  const html = '<p><code dir="auto">biomcp --format md &lt;ID&gt; a_b</code> <a href="/x_y">x_y</a></p>';
  const marked = wholeWordsInHtml(html);
  assert.match(marked, /<span class="option">--format<\/span>/);
  assert.equal(marked.replace(/<\/?span[^>]*>|<wbr>/g, ''), html);
});

test('a command that looks like a tag stays unchanged in the copy button', () => {
  const button = '<button title="Copy" data-code="echo <code>--format</code> <a href=\'x\'>a_b</a>"><div></div></button>';
  assert.equal(wholeWordsInHtml(button), button);
});

test('a code line keeps its text and its colors', () => {
  const colored = (value) => ({ type: 'element', tagName: 'span', properties: { style: '--0:#fff' }, children: [{ type: 'text', value }] });
  const text = (node) => (node.type === 'text' ? node.value : node.children.map(text).join(''));
  const line = [colored('curl --format'), colored('=md https://biomcp.org/'), colored('install.sh')];
  const out = wholeWordsInLine(line);
  assert.equal(out.map(text).join(''), line.map(text).join(''));
  assert.deepEqual(out.at(-1).properties.className, ['long']);
});
