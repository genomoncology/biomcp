export function markdownRoute(route) {
  return route === '/' ? '/index.md' : `${route.replace(/\/$/, '')}.md`;
}
