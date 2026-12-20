// Keep file cleanup in the example runner's sandbox, out of copyable code.
import fs from 'node:fs';
import path from 'node:path';
import { EXAMPLES, readExample } from '../src/lib/examples.mjs';

function check(file, code) {
  const deletion = /(?:^|[\s;&|()'"`/])(?:rm|rmdir|unlink|shred|del|erase|rd|Remove-Item|rimraf)(?=\s|$)|\bfind\b[^\n]*\s-delete\b|\.(?:unlink|unlinkSync|rmtree|remove|removeSync|rmSync|rmdir|rm)\s*\(/im;
  if (deletion.test(code)) {
    console.error(`${file}: leave file deletion to the isolated example runner`);
    process.exitCode = 1;
  }
}

for (const id of fs.readdirSync(EXAMPLES)) {
  if (fs.existsSync(path.join(EXAMPLES, id, 'run.sh'))) check(id, readExample(id).show);
}

function markdown(file) {
  const source = fs.readFileSync(file, 'utf8');
  for (const match of source.matchAll(/(`{3,}|~{3,})[^\n]*\n([\s\S]*?)\n\s*\1|`([^`\n]+)`/g)) {
    check(file, match[2] ?? match[3]);
  }
}

markdown('../README.md');
for (const root of ['../docs', 'src/content/docs']) {
  for (const file of fs.readdirSync(root, { recursive: true })) {
    if (/\.mdx?$/.test(file)) markdown(path.join(root, file));
  }
}
