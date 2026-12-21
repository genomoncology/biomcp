import fs from 'node:fs';
import path from 'node:path';
import redirects from '../src/data/redirects.json' with { type: 'json' };
import { markdownRoute } from '../src/lib/markdown-route.mjs';

export const hosted = new Set(['/privacy', '/terms', '/support']);

// Both sides of a redirect must be plain local paths the server can serve.
function checkPath(value) {
  if (typeof value !== 'string' || !value.startsWith('/') || value.startsWith('//') ||
      /[?#%\\]|[^!-~]/.test(value) || value.split('/').some((part) => part === '.' || part === '..')) {
    throw new Error(`invalid redirect path: ${value}`);
  }
}

// Direct files and hosted pages have no separate Markdown copy.
export function serverRedirects(source = redirects) {
  const map = {};
  for (const [from, target] of Object.entries(source)) {
    checkPath(from);
    checkPath(target);
    if (!target.endsWith('/') && !hosted.has(target) && fs.existsSync(path.join('dist', target, 'index.html'))) {
      throw new Error(`redirect ${from} -> ${target}: use ${target}/ to avoid a second redirect`);
    }
    map[from] = { status: 301, target };
    if (from.endsWith('/')) {
      map[markdownRoute(from)] = { status: 301, target: target.endsWith('/') ? markdownRoute(target) : target };
    }
  }
  return map;
}
