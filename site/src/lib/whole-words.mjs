// Where a line may break inside a word. A browser breaks after the dashes of --format, and a
// long ID or URL can be wider than a table column. src/styles/brand.css styles the classes:
//   option an option name, which never breaks
//   whole  a short word, which breaks only in a table on a narrow screen
//   long   a word that may break at any character when it is wider than its box
// In inline code a <wbr> follows each underscore and comma. The styles use it in long words,
// and in tables on a narrow screen.
const LONG = 20;
const BREAKS = /[-–—/?!|&%})\]](?=\S)/;
const kind = (word) => (/^[_"'[(]*--?[a-z][\w-]*[_"'\]),.:;]*$/.test(word) ? 'option' : word.length > LONG ? 'long' : BREAKS.test(word) ? 'whole' : null);
const text = (node) => (node.type === 'text' ? node.value : (node.children ?? []).map(text).join(''));

const mark = (word) => {
  const [, option, value] = word.match(/^(--[a-z][\w-]*=)(.+)$/) ?? [];
  if (option) return `<span class="option">${option}</span>${mark(value)}`;
  const name = kind(word.replace(/&#?\w+;/g, '_'));
  const parts = word.replace(/[_,](?=[\w"&])/g, '$&<wbr>');
  return name ? `<span class="${name}">${parts}</span>` : parts;
};

// Rendered HTML: inline code, and links whose text is a URL or an ID with an underscore.
// A code block holds elements, so it doesn't match. The last pattern steps over every other tag
// whole: the copy button keeps a command in an attribute, and that text may look like a tag.
const ATTRIBUTES = `(?:"[^"]*"|'[^']*'|[^'">])*`;
const PARTS = new RegExp(
  `(<code\\b${ATTRIBUTES}>)([^<]+)(?=</code>)|(<a\\b${ATTRIBUTES}>)(https?://[^<\\s]+|\\w+_\\w+)(?=</a>)|<${ATTRIBUTES}>`,
  'g',
);
export const wholeWordsInHtml = (html) =>
  html.replace(PARTS, (all, code, words, link, word) =>
    code ? code + words.replace(/\S+/g, mark) : link ? link + mark(word) : all);

const span = (name, children) => ({ type: 'element', tagName: 'span', properties: { className: [name] }, children });
// A URL that is too long for its box breaks after a slash first.
const afterSlashes = (node) =>
  text(node).split(/(?<=[^/:]\/)(?=[^/])/).flatMap((part, i) => [
    ...(i ? [{ type: 'element', tagName: 'wbr', properties: {}, children: [] }] : []),
    node.type === 'text' ? { type: 'text', value: part } : { ...node, children: [{ type: 'text', value: part }] },
  ]);

// One line of a code block: its children are colored spans, and a word may cross several of them.
export function wholeWordsInLine(children) {
  const out = [];
  let run = [];
  const flush = () => {
    const word = run.map(text).join('');
    if (/^https?:/.test(word)) out.push(span('long', run.flatMap(afterSlashes)));
    else if (BREAKS.test(word)) out.push(span(kind(word), run));
    else out.push(...run);
    run = [];
  };
  for (const child of children) {
    const leaf = child.type === 'text' ? child : child.children?.length === 1 && child.children[0].type === 'text' ? child.children[0] : null;
    if (!leaf) { flush(); out.push(child); continue; }
    for (const part of leaf.value.match(/\s+|\S+/g) ?? []) {
      const node = leaf === child ? { type: 'text', value: part } : { ...child, children: [{ type: 'text', value: part }] };
      if (/\S/.test(part)) run.push(node);
      else { flush(); out.push(node); }
    }
  }
  flush();
  return out;
}
