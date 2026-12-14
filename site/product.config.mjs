// Everything that differs between the BioMCP and ThinkThen sites.
export default {
  name: 'BioMCP',
  site: 'https://biomcp.org',
  description: 'BioMCP is a command line tool and MCP server that searches and fetches biomedical data from public sources: genes, variants, trials, articles, drugs, diseases and more.',
  binary: 'biomcp',
  binDir: process.env.BIOMCP_SITE_BIN_DIR ?? '../target/debug',
  // The command that prints the version (and the build commit, when the program reports one).
  versionArgs: ['version', '--verbose'],
  exampleMode: 'live',
  exampleEnv: {},
  exampleWorkers: Math.min(3, Math.max(1, Number.parseInt(process.env.BIOMCP_JOB_WORKERS, 10) || 3)),
  // The bundle-sizes example downloads every bundle, about 100 MB, which takes longer than two minutes.
  exampleTimeoutMs: 300000,
  // SITE_EXAMPLE_CONFIG, when set, is copied here inside the examples' own config folder.
  exampleConfig: 'biomcp/config.json',
  // A reply with top-level status "failed" fails its example unless examples/<id>/expect-status names it.
  exampleFailedStatus: true,
  // Examples that synchronize a bundle run one at a time before the others start.
  exampleFirst: '\\bbiomcp sync\\b',
  // Keyless requests to some sources are rate limited; a failed example runs again after a pause.
  exampleRetries: 2,
  exampleRetryDelayMs: 20000,
  // Pages written by the reference, answer and BioData generators, under src/content/docs.
  generatedPages: '^(reference|answers|biodata)(/|$)|^sources/(?!index\\.)',
  // Old addresses the build does not make; the publishing step must serve each. npm run check:publish fails while one is missing from dist/.
  hostFiles: {
    '/install.sh': "The site build copies release/install.sh to the site root.",
  },
  logo: { light: './src/assets/biomcp-mark-light.svg', dark: './src/assets/biomcp-mark-dark.svg', alt: 'BioMCP microscope mark' },
  favicon: '/favicon.svg',
  // The link-preview card; scripts/social-card.mjs renders it to public/social-card.png.
  socialCard: {
    mark: 'src/assets/biomcp-mark-dark.svg',
    markHeight: 150,
    background: '#110A1D',
    text: '#F5F1FA',
    muted: '#A89BBE',
    accent: '#CDB4FF',
    fonts: [
      { family: 'BMCP Fraunces', file: 'public/fonts/Fraunces-Bold.ttf', weight: 700 },
      { family: 'BMCP Noto', file: 'public/fonts/NotoSans-Regular.ttf', weight: 400 },
      { family: 'BMCP Mono', file: 'public/fonts/IoskeleyMono-Regular.woff2', weight: 400 },
    ],
    nameFont: "'BMCP Fraunces'",
    bodyFont: "'BMCP Noto'",
    monoFont: "'BMCP Mono'",
    tagline: 'A command line tool and MCP server for biomedical data from public sources: genes, variants, trials, articles and drugs.',
    command: 'biomcp get gene BRAF',
  },
  // A link to a heading inside a closed <details> block (the schema pages' other types) opens it.
  head: [{ tag: 'script', content: "(()=>{const o=()=>{const id=decodeURIComponent(location.hash.slice(1));const el=id&&document.getElementById(id);const d=el&&el.closest('details');if(d&&!d.open){d.open=true;el.scrollIntoView();}};addEventListener('hashchange',o);addEventListener('DOMContentLoaded',o);})();" }],
  social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/genomoncology/biomcp' }],
  // The landing checks (scripts/check-landing.mjs, npm run landing): which generator writes which pages.
  // pattern matches the path under src/content/docs.
  landing: {
    generators: [
      { pattern: '^biodata/', generator: 'scripts/gen-biodata.mjs', template: 'BioData reference', source: 'checked-in schemas at the Cargo.toml BioData revision' },
      { pattern: '^answers/', generator: 'scripts/gen-answers.mjs', template: 'answers page', source: 'the question list entry in questions/' },
      { pattern: '^reference/schemas/', generator: 'scripts/gen-reference.mjs', template: 'schema page', source: "the program's JSON schemas, written by the generator" },
      { pattern: '^reference/commands/', generator: 'scripts/gen-reference.mjs', template: 'command page', source: "the program's help text, written by the generator" },
      { pattern: '^reference/', generator: 'scripts/gen-reference.mjs', template: 'reference page', source: "the program's help text or registry, written by the generator" },
      { pattern: '^sources/(?!index\\.)', generator: 'scripts/gen-reference.mjs', template: 'source page', source: "the program's source registry and src/data/sources.yaml, written by the generator" },
    ],
  },
  // The spine in reading order, for llms.txt. Slugs.
  spine: [
    '', 'getting-started/use-the-mcp', 'getting-started/installation', 'getting-started/first-query', 'getting-started/mcp-clients', 'concepts/progressive-disclosure', 'results',
    'how-to/find-articles', 'how-to/find-trials', 'how-to/annotate-variants', 'genes-and-proteins', 'drugs-and-safety',
    'diseases-and-phenotypes', 'studies-and-cell-lines',
    'sources', 'getting-started/api-keys', 'local-data', 'getting-started/remote-http', 'troubleshooting', 'upgrade-from-0-9', 'reference',
  ],
  sectionNames: { biodata: 'BioData', answers: 'Answers', reference: 'Reference', blog: 'Blog', articles: 'Articles', 'user-guide': 'Entities', sources: 'Sources', 'how-to': 'How-to', 'getting-started': 'Getting started', concepts: 'Concepts' },
  sidebar: [
    { label: 'Start', items: ['getting-started/use-the-mcp', 'getting-started/installation', 'getting-started/first-query',
      { label: 'Connect an agent', collapsed: true, items: ['getting-started/mcp-clients', 'getting-started/mcp-clients/claude-desktop', 'getting-started/mcp-clients/claude-code', 'getting-started/mcp-clients/chatgpt', 'getting-started/mcp-clients/codex', 'getting-started/mcp-clients/cursor', 'getting-started/mcp-clients/vs-code', 'getting-started/mcp-clients/check-connection', 'getting-started/mcp-clients/agent-skill', 'getting-started/mcp-clients/what-the-tool-can-change'] }] },
    { label: 'Understand', items: ['concepts/progressive-disclosure', 'results', 'concepts/glossary'] },
    { label: 'Capabilities', items: ['how-to/find-articles', 'how-to/find-trials', 'how-to/annotate-variants', 'genes-and-proteins', 'drugs-and-safety', 'diseases-and-phenotypes', 'studies-and-cell-lines'] },
    { label: 'Set up and run', items: ['sources', 'getting-started/api-keys', 'local-data', 'getting-started/remote-http', 'troubleshooting', 'upgrade-from-0-9', 'changes', 'archive-0-9'] },
    { label: 'Entities', collapsed: true, items: [{ autogenerate: { directory: 'user-guide' } }] },
    { label: 'Sources', collapsed: true, items: [{ autogenerate: { directory: 'sources' } }] },
    { label: 'Reference', collapsed: true, items: [{ autogenerate: { directory: 'reference' } }] },
    { label: 'How-to', collapsed: true, items: ['how-to', 'how-to/clinvar-classification', 'how-to/gnomad-frequency', 'how-to/faers-reports', 'how-to/pgx-guidelines', 'how-to/companion-diagnostics', 'how-to/saved-work', 'how-to/guide-workflows'] },
    { label: 'BioData', collapsed: true, items: [{ autogenerate: { directory: 'biodata' } }] },
    { label: 'Answers', link: '/answers/' },
    { label: 'Blog', collapsed: true, items: [{ autogenerate: { directory: 'blog' } }] },
    { label: 'Articles', collapsed: true, items: [{ autogenerate: { directory: 'articles' } }] },
  ],
};
