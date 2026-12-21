// In the browser: words broken across two lines where they must stay whole. Reads ordinary words
// in table cells, and command options such as --format in any code.
export function splitWords() {
  const out = [];
  const broken = (nodes, from, to) => {
    const range = document.createRange();
    range.setStart(...nodes[from]);
    range.setEnd(nodes[to][0], nodes[to][1] + 1);
    const rects = [...range.getClientRects()].filter((r) => r.width > 0).sort((a, b) => a.top - b.top);
    return rects.some((r, i) => i && r.top >= rects[i - 1].bottom - 2);
  };
  // Join text nodes, so a word that crosses two colored spans still counts as one.
  const read = (root, skip) => {
    const nodes = [];
    let text = '';
    const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
    for (let n; (n = walk.nextNode());) {
      if (n.localName === 'br') { nodes.push([n, 0]); text += ' '; }
      if (n.nodeType !== Node.TEXT_NODE) continue;
      if (skip && n.parentElement.closest(skip)) { nodes.push([n, 0]); text += ' '; continue; }
      for (let i = 0; i < n.length; i++) nodes.push([n, i]);
      text += n.data;
    }
    return { nodes, text };
  };
  for (const cell of document.querySelectorAll('main :is(td, th)')) {
    const { nodes, text } = read(cell, 'code');
    for (const token of text.matchAll(/\S+/g)) {
      if (/[\d_]|:\/\/|\w\.\w/.test(token[0])) continue; // an ID or a URL may break anywhere
      for (const word of token[0].matchAll(/[\p{L}\p{M}'’]{2,}/gu)) {
        const at = token.index + word.index;
        if (broken(nodes, at, at + word[0].length - 1)) out.push({ where: 'table cell', word: word[0] });
      }
    }
  }
  for (const code of document.querySelectorAll('main :is(.ec-line .code, :not(pre) > code)')) {
    const { nodes, text } = read(code);
    for (const option of text.matchAll(/(?<=(?:^|\s)["'[(]*)--?[a-z][\w-]*/g)) {
      if (broken(nodes, option.index, option.index + option[0].length - 1)) out.push({ where: `code "${text.slice(Math.max(0, option.index - 20), option.index + 30)}"`, word: option[0] });
    }
  }
  return out;
}
