// Writes the reference pages under src/content/docs/reference/ from the built program:
//   biomcp help                  every command, argument, section and example (the versioned help contract)
//   biomcp --offline health      the source registry: names, use groups and terms (no requests)
//   ../crates/biomcp-types/schemas  the reply schemas, checked against `biomcp schema`
//   biomcp help key SOURCE       each credential's configuration key and environment variable
//   biomcp serve (tools/list)    the MCP tools and their input schemas
//   ../docs/reference/commands.md  the clap grammar's root options (written by make docs-generate)
//   ../crates/biomcp/src/exit.rs   the process exit codes
// Test-harness flags (--replay, --record, --case-cache, --observe) are left out.
//   node scripts/gen-reference.mjs           write the pages
//   node scripts/gen-reference.mjs --check   fail if the committed pages differ
// Hand-written notes about each source live in src/data/sources.yaml and are merged in.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import YAML from 'yaml';
import product from '../product.config.mjs';
import site from '../src/data/site.json' with { type: 'json' };
import { configRows } from './config-reference.mjs';
import { replySchemas as readReplySchemas, schemaFiles } from '../src/lib/schemas.mjs';
import { VERIFIED, same, stamp } from '../src/lib/verified.mjs';
import { DESCRIPTION_MAX, browserTitle } from '../src/lib/browser-title.mjs';

const check = process.argv.includes('--check');
const OUT = path.resolve('src/content/docs/reference');
const bin = path.join(path.resolve(product.binDir), product.binary);
const HARNESS = ['--replay', '--record', '--case-cache', '--observe'];
const files = new Map();
// Source pages live at /sources/SLUG/, the addresses the 0.9 site used where a 0.9 page existed.
const SOURCES_OUT = path.resolve('src/content/docs/sources');
const SLUG_09 = { ctgov: 'clinicaltrials-gov', car: 'clingen-allele-registry', erepo: 'clingen-erepo', hpa: 'human-protein-atlas', monarch: 'monarch-initiative', 'openfda-label': 'openfda', clinpgx: 'pharmgkb', 'who-pq': 'who-prequalification' };
const srcSlug = (s) => SLUG_09[s] ?? s;
const srcRoute = (s) => `/sources/${srcSlug(s)}/`;

// SITE_EXAMPLE_CONFIG, the machine's config file for the examples, applies here too: the help and
// health replies need no network, but a proxy setting changes whether BioMCP starts at all.
const isolated = fs.mkdtempSync(path.join(os.tmpdir(), 'biomcp-reference-'));
process.on('exit', () => fs.rmSync(isolated, { recursive: true, force: true }));
const baseEnv = { ...Object.fromEntries(Object.entries(process.env).filter(([k]) => !/(_API_KEY|_TOKEN|_SECRET|_PASSWORD)$/.test(k))), NO_COLOR: '1', HOME: isolated, XDG_CONFIG_HOME: path.join(isolated, 'config'), XDG_CACHE_HOME: path.join(isolated, 'cache'), XDG_DATA_HOME: path.join(isolated, 'data') };
if (process.env.SITE_EXAMPLE_CONFIG) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'biomcp-reference-'));
  fs.mkdirSync(path.join(dir, path.dirname(product.exampleConfig)), { recursive: true });
  const supplied = JSON.parse(fs.readFileSync(path.resolve(process.env.SITE_EXAMPLE_CONFIG), 'utf8'));
  fs.writeFileSync(path.join(dir, product.exampleConfig), JSON.stringify(Object.fromEntries(['proxy', 'ca_bundle'].filter((key) => supplied[key] !== undefined).map((key) => [key, supplied[key]]))));
  baseEnv.XDG_CONFIG_HOME = dir;
  process.on('exit', () => fs.rmSync(dir, { recursive: true, force: true }));
}
function run(args, input, env = baseEnv) {
  const r = spawnSync(bin, args, { input, encoding: 'utf8', env, timeout: 60000 });
  if (r.error) throw r.error;
  return r.stdout;
}
// A reply BioMCP could not give (status usage or local) stops the script with BioMCP's own message.
function json(args, input, env) {
  const reply = JSON.parse(run(args, input, env));
  if (reply.status === 'usage' || reply.status === 'local') {
    console.error(`reference: biomcp ${args.join(' ')} replied ${reply.status}: ${reply.error?.code ?? ''} ${reply.error?.message ?? JSON.stringify(reply)}`);
    console.error('On a network that needs a proxy, set SITE_EXAMPLE_CONFIG to a BioMCP config with proxy and ca_bundle (see site/README.md).');
    process.exit(1);
  }
  return reply;
}

// ---------- inputs ----------
const normalized = (c) => ({ command: [], ...c, arguments: (c.arguments ?? []).map((a) => ({ choices: [], aliases: [], ...a })), sections: c.sections ?? [], examples: c.examples ?? [] });
const grammar = fs.readFileSync(path.resolve('../docs/reference/commands.md'), 'utf8');
const commandBlocks = new Map([...grammar.matchAll(/^## (biomcp[^\n]*)\n([\s\S]*?)(?=^## |(?![\s\S]))/gm)].map(([, command, body]) => [command, body]));
const commandPaths = [...commandBlocks.keys()].filter((command) => command !== 'biomcp').map((command) => command.slice('biomcp '.length).split(' '));
const grammarUsage = (command) => commandBlocks.get(command)?.match(/^Usage: (.+)$/m)?.[1];
const skillInstallUsage = grammarUsage('biomcp skill install');
if (!commandPaths.length || !skillInstallUsage?.includes('<directory>')) throw new Error('reference: missing command grammar or skill install directory');
const help = [...new Map(JSON.parse(fs.readFileSync(path.resolve('src/data/help.json'), 'utf8')).commands.map(normalized).filter((c) => c.command.length).map((c) => [c.command.join(' '), c])).values()];
if (!help.length) throw new Error('reference: empty command help');
// Saved commands have their own CLI help and are outside the shared MCP grammar.
const rootHelp = json(['help']).result;
const savedRoot = rootHelp.commands.find((c) => c.command?.join(' ') === 'saved');
if (!savedRoot) throw new Error('reference: CLI help did not list saved work');
const savedCommands = json(['help', 'saved']).result.commands.filter((c) => c.command?.[0] === 'saved');
help.push(...[savedRoot, ...savedCommands].map(normalized));
// `biomcp help ...` describes other commands, so only `biomcp help` itself has a page. It lists the
// topics that are not commands, each with the page that holds the same facts.
const helpEntries = help.splice(0);
help.push(...helpEntries.filter((c) => c.command[0] !== 'help' || c.command.length === 1));
const helpTopic = (topic) => {
  const entry = helpEntries.find((c) => c.command.join(' ') === `help ${topic}`);
  if (!entry?.description) throw new Error(`reference: no help topic ${topic}`);
  return entry.description;
};
const health = json(['--offline', 'health']).result;
const disableGroups = new Set(health.disable_groups.map((group) => group.group));
const configGuide = fs.readFileSync(path.resolve('../docs/configuration.md'), 'utf8');
const groupLine = configGuide.match(/groups work with `--disable-sources`: ([^.]+)\./)?.[1] ?? '';
const documentedGroups = [...groupLine.matchAll(/`([a-z-]+)`/g)].map((match) => match[1]);
if (documentedGroups.sort().join(' ') !== [...disableGroups].sort().join(' ')) {
  throw new Error('reference: configuration disable groups differ from the built CLI health reply');
}
const registry = health.sources.map(({ source, use: usage, terms, terms_url }) => ({ source, usage, terms, terms_url }));
const registeredKeys = json(['key', 'list']).result.entries;
const keys = registeredKeys.map((entry) => {
  const reply = json(['help', 'key', entry.source]);
  return { name: entry.source, ...reply.result };
});
const discoverTools = (args = []) => {
  const msgs = [
    { jsonrpc: '2.0', id: 1, method: 'initialize', params: { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'site-reference', version: '1' } } },
    { jsonrpc: '2.0', method: 'notifications/initialized' },
    { jsonrpc: '2.0', id: 2, method: 'tools/list' },
  ];
  const out = run(['serve', ...args], msgs.map((m) => JSON.stringify(m)).join('\n') + '\n');
  const reply = out.split('\n').filter(Boolean).map((l) => JSON.parse(l)).find((m) => m.id === 2);
  const catalog = reply?.result?.tools;
  if (!Array.isArray(catalog) || !catalog.length) throw new Error(`reference: empty MCP tool catalog for ${args.join(' ')}`);
  return catalog;
};
const tools = discoverTools();
const singleTools = discoverTools(['--tool-mode', 'single']);
const typedTools = discoverTools(['--catalog', 'full']);
const notes = YAML.parse(fs.readFileSync(path.resolve('src/data/sources.yaml'), 'utf8')) ?? {};
// Cautions that belong to one source, moved off the old catch-all cautions page: "# source" blocks
// whose "## " headings become subsections of that source page's Cautions section.
const sourceCautions = new Map(fs.readFileSync(path.resolve('src/data/source-cautions.md'), 'utf8')
  .split(/^# /m).slice(1).map((block) => { const [head, ...body] = block.split('\n'); return [head.trim(), body.join('\n').trim()]; }));
for (const source of sourceCautions.keys()) if (!registry.some((r) => r.source === source)) throw new Error(`reference: src/data/source-cautions.md names unknown source ${source}`);
const meanings = YAML.parse(fs.readFileSync(path.resolve('src/data/envelope.yaml'), 'utf8'));

const rootBlock = commandBlocks.get('biomcp') ?? '';
const globalOptions = [...rootBlock.matchAll(/^ {6}(--[a-z-]+)(?: (<[\w-]+>)|(\[=<[\w-]+>\]))? *\n((?: {10}[^\n]*\n|\n)*)/gm)]
  .map(([, name, required, optional, details]) => ({
    name, value: required ?? optional ?? null,
    choices: details.match(/\[possible values: ([^\]]+)\]/)?.[1],
    defaultValue: details.match(/\[default: ([^\]]+)\]/)?.[1],
    description: details.split('\n').map((line) => line.trim()).filter((line) => line && !line.startsWith('[')).join(' '),
  }))
  .filter((option) => !HARNESS.includes(option.name));
const expectedOptions = ['--format', '--disable-sources', '--source-pacing', '--config', '--offline', '--fresh'];
const missingOptions = expectedOptions.filter((name) => !globalOptions.some((option) => option.name === name && option.value && option.description));
if (missingOptions.length) throw new Error(`reference: missing global options or values: ${missingOptions.join(', ')}`);
for (const name of ['--offline', '--fresh']) {
  const option = globalOptions.find((option) => option.name === name);
  if (!option.value.startsWith('[=') || option.choices !== 'true, false') {
    throw new Error(`reference: expected optional boolean choices for ${name}`);
  }
}

const exitSrc = fs.readFileSync(path.resolve('../crates/biomcp/src/exit.rs'), 'utf8');
const exitCodes = [...exitSrc.matchAll(/Self::(\w+) => (\d+),/g)].map(([, status, code]) => ({ code: Number(code), status }))
  .sort((a, b) => a.code - b.code);

// ---------- helpers ----------
const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const cell = (s) => esc(s).replace(/\|/g, '\\|').replace(/\n+/g, ' ');
const code = (s) => '`' + String(s).replace(/`/g, "'") + '`';
const words = (c) => c.command.filter((w) => !/^[<[]/.test(w));
const name = (c) => words(c).join(' ');
const slug = (c) => words(c).join('-').replaceAll('.', '');
const route = (c) => `/reference/commands/${slug(c)}/`;
const quote = (a) => (/^[A-Za-z0-9_.:\/@=,+-]+$/.test(a) ? a : `'${a.replace(/'/g, "'\\''")}'`);
// tab is the browser and search title, which may differ from the visible heading, title.
const fm = ({ title, tab, ...o }) => `---\n${YAML.stringify({ title, head: browserTitle(tab), ...o, kind: 'reference', verified: VERIFIED }).trim()}\n---\n\n`;
// Glossary terms (src/data/glossary.json) a newcomer would not know: on each page, the first use
// in prose links to the page that defines the term, unless a link to that page comes first.
const glossary = JSON.parse(fs.readFileSync(path.resolve('src/data/glossary.json'), 'utf8')).terms;
function linkTerms(text) {
  const m = text.match(/^---\n[\s\S]*?\n---\n/);
  const head = m ? m[0] : '';
  const lines = text.slice(head.length).split('\n');
  for (const [term, g] of Object.entries(glossary)) {
    const pages = Array.isArray(g.page) ? g.page : [g.page];
    const re = new RegExp(g.pattern ?? `\\b${term}s?\\b`, 'i');
    let fence = false;
    for (let i = 0; i < lines.length; i++) {
      const l = lines[i];
      if (/^\s*(```|~~~)/.test(l)) { fence = !fence; continue; }
      if (fence || /^#/.test(l) || /^import /.test(l)) continue;
      // In a schema's field tables "entity" is usually a source's own word, not BioMCP's entity.
      if (term === 'entity' && /^\|/.test(l)) continue;
      // Prose only: leave inline code, link text and link targets alone.
      const parts = l.split(/(`[^`]*`|\[[^\]]*\]\([^)]*\))/);
      let done = false;
      for (let k = 0; k < parts.length && !done; k++) {
        if (pages.some((pg) => parts[k].includes(`](${pg}`))) { done = true; break; }
        if (k % 2) continue;
        const hit = re.exec(parts[k]);
        if (!hit) continue;
        parts[k] = parts[k].slice(0, hit.index) + `[${hit[0]}](${pages[0]})` + parts[k].slice(hit.index + hit[0].length);
        lines[i] = parts.join('');
        done = true;
      }
      if (done) break;
    }
  }
  return head + lines.join('\n');
}
const write = (rel, text) => files.set(path.join(OUT, rel), linkTerms(text).replace(/\n{3,}/g, '\n\n').trimEnd() + '\n');
const helpCell = (description) => String(description ?? '').replace(/```[\s\S]*?```/g, '').trim().split(/\n+/).map(cell).join('<br />');
const firstSentence = (s) => (s.split(/(?<=\.)\s/)[0] ?? s).trim();
const ENTITY_OF = (c) => (['search', 'get'].includes(c.command[0]) ? c.command[1] ?? 'housekeeping' : c.command[0]);
const entities = [...new Set(help.filter((c) => c.command.length > 1 && ['search', 'get'].includes(c.command[0])).map((c) => c.command[1]))];
// Plain one-sentence descriptions of each command, in src/data/command-notes.yaml.
const { plain: commandNotes = {}, short: shortNotes = {} } = YAML.parse(fs.readFileSync(path.resolve('src/data/command-notes.yaml'), 'utf8')) ?? {};
for (const n of Object.keys(shortNotes)) if (!help.some((c) => name(c) === n)) throw new Error(`reference: command-notes.yaml short names unknown command ${n}`);
const plainOf = (c) => {
  const t = commandNotes[name(c)];
  return t ?? firstSentence(c.description?.trim() || c.summary?.trim() || '');
};
// A command page's search description: what the command does, and what else the page holds when that fits.
const searchDescription = (n, plain) => {
  const does = `biomcp ${n}: ${shortNotes[n] ?? plain}`;
  const all = `${does} See its options, limits and reply.`;
  return all.length > DESCRIPTION_MAX ? does : all;
};
const sourcesFor = (c) => c.arguments.find((a) => a.name === '--source')?.choices ?? [];
const canonical = new Set(registry.map((r) => r.source));

// The reply schemas, from the checked-in files. The built program must list the same schemas.
const replySchemas = readReplySchemas();
const catalog = json(['schema']).result.schemas.length;
if (catalog !== schemaFiles().length) throw new Error(`reference: biomcp schema lists ${catalog} schemas, the repository has ${schemaFiles().length}`);
// The formats each command's help declares; no source requests are needed.
const schemaOf = new Map(help.map((c) => [name(c), c.reply_schemas ?? []]));
const schemaLink = (id) => {
  const found = replySchemas.find((r) => r.id === id);
  if (!found) throw new Error(`reference: no schema file for ${id}`);
  return `[${code(id)}](${found.route})`;
};
// Text with each line wrapped at `width` characters, at spaces.
const wrapText = (text, width = 80) => String(text).split('\n').map((line) => {
  const indent = line.match(/^\s*(?:[-*] )?/)[0].replace(/[-*]/, ' ');
  const out = [];
  let cur = '';
  // A word longer than a line, such as a list of section words, breaks after a | or a comma.
  const pieces = line.split(' ').flatMap((w) => (w.length > width - indent.length ? w.split(/(?<=[|,])/) : [w]).map((p, i) => (i ? `\u0000${p}` : p)));
  for (const p of pieces) {
    const glued = p.startsWith('\u0000');
    const w = glued ? p.slice(1) : p;
    const joined = glued ? `${cur}${w}` : cur ? `${cur} ${w}` : w;
    if (cur && joined.length > width) { out.push(cur); cur = indent + w; } else cur = joined;
  }
  out.push(cur);
  return out.join('\n');
}).join('\n');
// A shell command as lines of at most `width` characters, broken before an option with \.
const wrapCommand = (words, width = 80) => {
  const tokens = [];
  for (const w of words) { const last = tokens.at(-1); if (last && /^--/.test(last) && !last.includes(' ') && !/^--/.test(w)) tokens[tokens.length - 1] = `${last} ${w}`; else tokens.push(w); }
  const lines = [];
  let cur = '';
  for (const t of tokens) {
    if (cur && `${cur} ${t}`.length > width - 2) { lines.push(`${cur} \\`); cur = `  ${t}`; } else cur = cur ? `${cur} ${t}` : t;
  }
  lines.push(cur);
  return lines.join('\n');
};
// ---------- one page per command ----------
// A group such as `biomcp protein` needs one of its commands and replies with none of its own.
const isGroup = (c) => /<COMMAND>/.test(grammarUsage('biomcp ' + name(c)) ?? '');
const usage = (c) => {
  // The parser's own usage line is the truth: it names every required option and positional,
  // and grammar::reference_contract::docs_contract_usage_lines_parse runs each one through the parser.
  const fromParser = grammarUsage('biomcp ' + name(c));
  if (fromParser) return fromParser;
  const pos = c.arguments.filter((a) => a.position !== undefined).sort((a, b) => a.position - b.position)
    .map((a) => (a.required ? `<${a.name}${a.value_type === 'array' ? '...' : ''}>` : `[${a.name}${a.value_type === 'array' ? '...' : ''}]`));
  const opt = c.arguments.some((a) => a.position === undefined) ? ['[OPTIONS]'] : [];
  const trailingSections = c.command[0] === 'get' && c.sections.length && !pos.some((word) => word.includes('section'));
  return ['biomcp', ...c.command, ...opt, ...pos, ...(trailingSections ? ['[SECTION...]'] : [])].join(' ');
};
// The guide that shows a housekeeping command at work, for the Next line of its page.
const TASK_GUIDE = (c) => {
  const [w0] = c.command;
  const g = w0 === 'sync' || (w0 === 'store') ? ['Local data', '/local-data/', 'downloads bundles and cleans the store']
    : w0 === 'key' ? ['Keys and configuration', '/getting-started/api-keys/', 'shows how to set keys and network options']
    : w0 === 'health' ? ['Data sources', '/sources/', 'checks that sources answer and turns a use group off']
    : w0 === 'serve' ? ['Run as a server', '/getting-started/remote-http/', 'starts the HTTP server']
    : w0 === 'skill' ? ['Give a shell agent the BioMCP skill', '/getting-started/mcp-clients/agent-skill/', 'installs and checks the skill']
    : w0 === 'schema' ? ['Reply formats', '/reference/schemas/', 'explains a reply and lists every format']
    : w0 === 'mcp-config' ? ['Connect an agent', '/getting-started/mcp-clients/', 'adds the server to each client']
    : null;
  return g ? `[${g[0]}](${g[1]}) ${g[2]}. The [commands index](/reference/commands/) lists every command.` : null;
};
// The guide that shows an entity's commands at work, for the Next line of each of its commands.
const ENTITY_GUIDE = {
  gene: ['Genes and proteins', '/genes-and-proteins/'], protein: ['Genes and proteins', '/genes-and-proteins/'], pathway: ['Genes and proteins', '/genes-and-proteins/'],
  drug: ['Drugs and safety', '/drugs-and-safety/'], 'adverse-event': ['Safety reports', '/drugs-and-safety/adverse-events/'],
  pgx: ['CPIC guidelines and gene-drug pairs', '/how-to/pgx-guidelines/'], diagnostic: ['Companion diagnostics', '/how-to/companion-diagnostics/'],
  disease: ['Diseases and phenotypes', '/diseases-and-phenotypes/'], phenotype: ['Diseases and phenotypes', '/diseases-and-phenotypes/'], gwas: ['Diseases and phenotypes', '/diseases-and-phenotypes/'],
  'cell-line': ['Studies and cell lines', '/studies-and-cell-lines/'], study: ['Studies and cell lines', '/studies-and-cell-lines/'],
  article: ['Search and read biomedical literature', '/how-to/find-articles/'], author: ['Search and read biomedical literature', '/how-to/find-articles/'],
  trial: ['Find clinical trials', '/how-to/find-trials/'], variant: ['Look up a variant', '/how-to/annotate-variants/'],
  biomarker: ['NCI', '/sources/nci/'], organization: ['NCI', '/sources/nci/'], grant: ['NIH RePORTER', '/sources/nih-reporter/'],
};
for (const e of entities) if (!ENTITY_GUIDE[e]) throw new Error(`reference: no guide for entity ${e}`);
// Topics of `biomcp help` that are not commands, with the page that holds the same facts.
const HELP_TOPICS = [
  ['config', 'Configuration settings', '/reference/settings/'],
  ['network', 'Company networks', '/getting-started/api-keys/config-file/#company-networks'],
  ['sources', 'Data sources', '/reference/data-sources/'],
  ['questions', 'Commands', '/reference/commands/'],
  ['relations', 'Links between records', '/reference/entities/#links-between-records'],
  ['examples', 'Worked examples', '/reference/use-cases/'],
  ['exit', 'Exit codes', '/reference/error-codes/'],
];
for (const c of help) {
  const n = name(c);
  const args = [...c.arguments].sort((a, b) => (a.position ?? -1) - (b.position ?? -1) || a.name.localeCompare(b.name));
  const plain = plainOf(c);
  const replies = schemaOf.get(n) ?? [];
  const lines = [
    fm({ title: `biomcp ${n}`, tab: `biomcp ${n} command reference`, description: searchDescription(n, plain), goal: `Look up the arguments, sections and examples of biomcp ${n}.`, reader: 'A BioMCP user or agent checking one command', sidebar: { label: n } }),
    ...esc(c.description || plain).split('\n'),
    '',
    '## Usage',
    '',
    '```text',
    n === 'skill install' ? skillInstallUsage : n === 'help' ? grammarUsage('biomcp help') : usage(c),
    '```',
    '',
  ];
  if (n === 'key set') lines.push('See [company networks](/getting-started/api-keys/config-file/#company-networks) for the separate certificate setting.', '');
  if (n === 'help') {
    lines.push('Name a command to see its arguments, sections and examples, such as `biomcp help get gene`. Its page in the [commands index](/reference/commands/) shows the same help. `biomcp help key SOURCE` names the settings of one key, listed under [set a key](/reference/commands/key-set/#keys).', '',
      '## Topics', '', 'These topics are not commands. Each links to the page here that covers it:', '', '| Topic | What it prints | Page |', '| --- | --- | --- |',
      ...HELP_TOPICS.map(([topic, title, page]) => `| ${code('biomcp help ' + topic)} | ${cell(firstSentence(helpTopic(topic)).replace(/^Process exit codes:[^]*/, 'Show what each exit code means.'))} | [${title}](${page}) |`), '',
      '## Examples', '',
      '```sh', 'biomcp help get gene', 'biomcp help network ca_bundle', 'biomcp help get gene --format md', '```', '');
  }
  if (args.length) {
    lines.push('## Arguments', '', '| Argument | Type | Required | Limits | Choices | Description |', '| --- | --- | --- | --- | --- | --- |');
    for (const a of args) {
      const limits = [a.minimum !== undefined ? `min ${a.minimum}` : '', a.maximum !== undefined ? `max ${a.maximum}` : ''].filter(Boolean).join(', ');
      lines.push(`| ${code(a.name)}${a.position !== undefined ? ` (position ${a.position + 1})` : ''} | ${cell(a.value_type || 'value')} | ${a.required ? 'yes' : 'no'} | ${limits} | ${a.choices.map(code).join(', ')} | ${helpCell(a.description)} |`);
    }
    lines.push('');
  }
  if (c.sections?.length) {
    lines.push('## Sections', '', esc(c.section_rule ?? ''), '', '| Section | Description |', '| --- | --- |');
    for (const s of c.sections) lines.push(`| ${code(s.word)} | ${helpCell(s.description)} |`);
    lines.push('');
  }
  const src = sourcesFor(c).filter((s) => canonical.has(s));
  if (src.length) {
    lines.push('## Sources', '', `${code('--source')} picks the source to ask: ${src.map((s) => `[${s}](${srcRoute(s)})`).join(', ')}.`, '');
  }
  if (c.examples?.length) {
    lines.push('## Examples', '');
    for (const e of c.examples) lines.push('```sh', wrapCommand(['biomcp', ...e.map(quote)]), '```', '');
  }
  if (n === 'key set') {
    lines.push('## Keys', '', '| Source name | Environment variable | Field in config.json |', '| --- | --- | --- |',
      ...keys.map((k) => `| ${code(k.name)} | ${code(k.environment)} | ${code(k.config)} |`), '',
      '[Keys and configuration](/getting-started/api-keys/) says which sources need one.', '');
  }
  if (replies.length && !isGroup(c)) {
    lines.push('## Reply', '', `The reply is one JSON object. ${replies.length > 1 ? 'Its format is one of' : 'Its format is'} ${replies.map(schemaLink).join(', ')}. [Reply formats](/reference/schemas/) explains how to read it.`, '');
  }
  const e = ENTITY_OF(c);
  lines.push('## Next', '', ENTITY_GUIDE[e] ? `[${ENTITY_GUIDE[e][0]}](${ENTITY_GUIDE[e][1]}) shows examples. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.` : TASK_GUIDE(c) ?? `The [commands index](/reference/commands/) lists every command.`);
  write(`commands/${slug(c)}.md`, lines.join('\n'));
}

// ---------- commands index ----------
{
  const groups = new Map();
  for (const c of help) {
    const g = entities.includes(ENTITY_OF(c)) ? ENTITY_OF(c) : 'housekeeping';
    if (!groups.has(g)) groups.set(g, []);
    groups.get(g).push(c);
  }
  const lines = [
    fm({ title: 'Commands', tab: 'BioMCP command list: every command by topic', description: 'Every BioMCP command grouped by topic, from searching genes, variants, trials and papers to managing keys and local data.', goal: 'Find the reference page for one BioMCP command.', reader: 'A BioMCP user or agent looking up a command' }),
    `BioMCP has ${help.length} commands. They are grouped below by [entity](/reference/entities/), the kind of record they read, such as gene or trial. Each links to its page with arguments, sections and examples.`,
    '',
  ];
  for (const [g, cs] of [...groups].sort(([a], [b]) => (a === 'housekeeping') - (b === 'housekeeping') || a.localeCompare(b))) {
    lines.push(`## ${g === 'housekeeping' ? 'Setup, keys, data and server' : g}`, '', '| Command | Description |', '| --- | --- |');
    for (const c of cs) lines.push(`| [${code('biomcp ' + name(c))}](${route(c)}) | ${cell(plainOf(c))} |`);
    lines.push('');
  }
  lines.push('## Next', '', '[Command grammar](/concepts/progressive-disclosure/) explains how search, get, sections and relation commands fit together.');
  write('commands/index.md', lines.join('\n'));
}

// ---------- reply formats: one short page, and the schema files it links ----------
write('schemas/index.mdx', [
  fm({ title: 'Reply formats', tab: 'BioMCP reply formats: an example and JSON Schema files', description: 'See a BioMCP reply field by field, learn what its status and problems tell you, and open the JSON Schema file for each reply format.', goal: 'Read a first BioMCP reply, and find the schema file of its format.', reader: 'Someone reading a BioMCP reply for the first time' }),
  "import Example from '../../../../components/Example.astro';",
  '',
  `${site.product} answers a command with one JSON object, called a reply. This shortened reply says how often gnomAD saw the variant BRAF V600E:`,
  '',
  '<Example id="reply-format" />',
  '',
  '| Field | What it tells you |',
  '| --- | --- |',
  '| `schema` | The name and version of this format. |',
  '| `status` | Whether you got a full answer. |',
  '| `result` | The answer. Here `ac` counts the copies of the variant gnomAD saw, among the `an` copies it read. |',
  '| `sources` | Which sources BioMCP asked, and whether each one answered. `car` is the ClinGen Allele Registry. |',
  '| `problems` | Values BioMCP could not read. Most replies have none. |',
  '',
  'Many replies also have `next`, a list of commands you can run next, such as one for the next page.',
  '',
  '## Read the status',
  '',
  '- `complete`: you have the full answer. A search that found nothing is also `complete`.',
  '- `partial`: there is an answer, but part of it is missing or may be out of date. The `incomplete` list says which part.',
  '- `absent`: the sources answered, and none has this record.',
  '- `failed`: no source gave an answer. Look at `sources` for the reason, then try again.',
  '',
  'If the command itself was wrong, the reply has an `error` that says how to fix it. [Reply envelope](/reference/envelope/) lists every value.',
  '',
  '## Read the problems',
  '',
  'Each entry names one value from a source that BioMCP could not read or had to leave out. The rest of the reply still stands. In the example, gnomAD sent a `joint.dataset_version` that BioMCP does not recognize, so check that one field with gnomAD if you need it. [Problem codes](/reference/envelope/#problemscode) explains each `code`.',
  '',
  '## Format files',
  '',
  'If you write a program that reads replies, find the name in `schema` below. Each link opens a JSON Schema file that defines every field. The number goes up when a format changes.',
  '',
  '<div class="bm-files">',
  '',
  ...replySchemas.map(({ id }) => `- ${schemaLink(id)}`),
  '',
  '</div>',
  '',
  '## Next',
  '',
  '[Read BioMCP results](/results/) shows a partial, a failed and an empty reply.',
].join('\n'));

// ---------- entities ----------
{
  const lines = [
    fm({ title: 'Entities and sections', tab: 'BioMCP record types and their sections', description: 'Every kind of record BioMCP can search or read, such as gene, variant, drug and trial, with the sections you can ask for.', goal: 'Find which commands and sections each BioMCP entity has.', reader: 'A BioMCP user or agent choosing a command' }),
    `BioMCP groups commands by [entity](/concepts/progressive-disclosure/#entities), the kind of record they read. Each row lists the entity's commands and the [section words](/concepts/progressive-disclosure/#sections-disclose-more) its ${code('get')} command accepts.`,
    '',
    '| Entity | Commands | Sections of get |',
    '| --- | --- | --- |',
  ];
  for (const e of entities) {
    const cs = help.filter((c) => ENTITY_OF(c) === e);
    const get = help.find((c) => c.command[0] === 'get' && c.command[1] === e);
    lines.push(`| ${e} | ${cs.map((c) => `[${name(c)}](${route(c)})`).join('<br/>')} | ${(get?.sections ?? []).map((s) => code(s.word)).join(' ')} |`);
  }
  const links = helpTopic('relations').split('\n').map((line) => line.match(/^(\S+) -> (.+)$/)).filter(Boolean);
  if (!links.length) throw new Error('reference: biomcp help relations lists no links');
  lines.push('', '## Links between records', '', 'To move from one kind of record to another, read a section with `get` or add an option to `search`. A link repeats what the source says; it does not decide what the link means clinically.', '',
    '| From | To |', '| --- | --- |',
    ...links.map(([, from, to]) => `| ${from} | ${to.split(/, (?=\S+ \()/).map((x) => x.replace(/^(\S+) \(get section (\S+)\)$/, (_, t, w) => `${t}: ${code(`get ${from}`)} section ${code(w)}`).replace(/^(\S+) \(search (--\S+)\)$/, (_, t, o) => `${t}: ${code(`search ${t} ${o}`)}`)).join('<br/>')} |`));
  write('entities.md', lines.join('\n'));
}

// ---------- sources ----------
// Key use: a source whose key is required reports reason no_key in an offline health check run
// without keys. Every other source that a key belongs to takes it as optional.
const KEY_VARS = keys.map((k) => k.environment);
const requiredKey = (() => {
  const env = Object.fromEntries(Object.entries(baseEnv).filter(([k]) => !KEY_VARS.includes(k)));
  return new Set(json(['--offline', 'health'], undefined, env).result.sources.filter((x) => x.reason === 'no-key').map((x) => x.source));
})();
const keyNotes = YAML.parse(fs.readFileSync(path.resolve('src/data/keys.yaml'), 'utf8'));
const keyOf = (s) => keys.find((k) => k.source === s || k.name === s || k.name === notes[s]?.key);
const keyUse = (s) => (requiredKey.has(s) ? 'Required' : keyNotes[keyOf(s)?.name]?.optional ?? 'Optional');
// Complete, generated help is checked against the built CLI by the grammar gate.
const helpSources = (command) => new Set(
  command.description?.match(/\bSources: ([a-z0-9-]+(?:, [a-z0-9-]+)*)\./)?.[1].split(', ') ?? [],
);
const commandsFor = (source) => help.filter((command) => helpSources(command).has(source));
// Source names in reusable summaries must be supported by the data route. For
// commands with several selectors, a source-specific description belongs on the
// source page, where it cannot be reused for a different selector.
const sourceAliases = {
  car: 'ClinGen Allele Registry', ctgov: 'ClinicalTrials.gov', drugsfda: 'Drugs@FDA',
  gtr: 'Genetic Testing Registry', opentargets: 'Open Targets',
};
const sourceNames = registry.map(({ source }) => {
  const alias = sourceAliases[source] ?? source.replaceAll('-', ' ');
  const escape = (word) => word.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return [source, new RegExp(`(?:^|[^a-z0-9-])(?:${escape(source)}|${escape(alias)})(?![a-z0-9-])`, 'i')];
});
for (const command of help) {
  const summary = commandNotes[name(command)];
  const actual = helpSources(command);
  if (!summary || !actual.size) continue;
  // A PubMed identifier can identify an input, even on a different service.
  const text = summary.replace(/\bPubMed IDs?\b/gi, 'identifier')
    .replace(/\bClinGen Allele Registry\b/gi, 'car');
  const mentioned = sourceNames.filter(([, pattern]) => pattern.test(text)).map(([source]) => source);
  const unsupported = mentioned.filter((source) => !actual.has(source));
  if (unsupported.length) {
    throw new Error(`reference: ${name(command)} summary names unsupported sources: ${unsupported.join(', ')}`);
  }
  const selectable = sourcesFor(command).filter((source) => actual.has(source));
  if (selectable.length > 1 && mentioned.length && selectable.some((source) => !mentioned.includes(source))) {
    throw new Error(`reference: ${name(command)} summary must apply to all its source choices`);
  }
}
const mdx = (s) => String(s ?? '').split(/(`[^`]*`)/).map((part, i) => (i % 2 ? part : part.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/\{/g, '&#123;').replace(/\}/g, '&#125;'))).join('');
const mcell = (s) => mdx(s).replace(/\|/g, '\\|').replace(/\n+/g, ' ');
const pageTitle = (route) => {
  for (const ext of ['.mdx', '.md']) {
    const base = route.replace(/^\/|\/$/g, '');
    const f = [path.resolve('src/content/docs', base + ext), path.resolve('src/content/docs', base, 'index' + ext)].find((p) => fs.existsSync(p)) ?? path.resolve('src/content/docs', base + ext);
    if (fs.existsSync(f)) return YAML.parse(fs.readFileSync(f, 'utf8').split('---')[1]).title;
  }
  throw new Error(`reference: no page for guide ${route}`);
};
const exitOfExample = (id) => { const f = path.resolve('examples', id, 'exit'); return fs.existsSync(f) ? Number(fs.readFileSync(f, 'utf8').trim()) : 0; };
const sourceRows = [];
const liveChoices = new Map();
function checkSourceChoice(command, source) {
  const label = name(command);
  if (!liveChoices.has(label)) {
    const live = json(['help', ...command.command]).result.commands.find((entry) => name(entry) === label);
    liveChoices.set(label, sourcesFor(normalized(live ?? {})));
  }
  if (!liveChoices.get(label).includes(source)) {
    throw new Error(`reference: biomcp ${label} does not accept --source ${source} in its live help`);
  }
}
// The hosted service uses only sources whose terms allow commercial use (/sources/).
const HOSTED_LEAVES_OUT = new Set(['noncommercial', 'licensed']);
const OWN_COPY = 'The hosted service at biomcp.org [leaves this source out](/getting-started/use-the-mcp/#sources-the-hosted-service-leaves-out), so [install BioMCP](/getting-started/installation/) to use it from your own copy.';
for (const r of registry) {
  const n = notes[r.source] ?? {};
  const ownCopyOnly = HOSTED_LEAVES_OUT.has(r.usage);
  const label = n.name ?? r.source;
  const available = commandsFor(r.source);
  const selectable = available.filter((command) => sourcesFor(command).includes(r.source));
  for (const command of selectable) checkSourceChoice(command, r.source);
  const reading = available.filter((command) => !selectable.includes(command));
  const key = keyOf(r.source);
  const use = key ? keyUse(r.source) : null;
  const exampleId = `src-${r.source}`;
  const hasExample = fs.existsSync(path.resolve('examples', exampleId, 'run.sh'));
  const entry = health.sources.find((source) => source.source === r.source);
  const metadata = Object.fromEntries(['source', 'use', 'state', 'reason'].map((key) => [key, entry[key] ?? null]));
  for (const field of ['title', 'description', 'limits', 'guide']) if (!n[field]) { console.error(`reference: src/data/sources.yaml ${r.source} needs ${field}`); process.exit(1); }
  if (ownCopyOnly !== n.description.includes('Only in your own copy of BioMCP.')) { console.error(`reference: src/data/sources.yaml ${r.source} is ${r.usage}, so its description must ${ownCopyOnly ? '' : 'not '}say "Only in your own copy of BioMCP."`); process.exit(1); }
  sourceRows.push({ source: r.source, name: label, use: r.usage, key: key ? `${use}: ${key.name}` : '', keyUse: use, keyName: key?.name ?? null, terms: r.terms, terms_url: r.terms_url, route: srcRoute(r.source) });
  const lines = [
    fm({ title: n.name ? `${n.name} (${r.source})` : r.source, tab: n.title, description: n.description, goal: `Find what BioMCP reads from ${label}, which commands reach it, its key, its terms and its limits.`, reader: 'A BioMCP user checking one data source', sidebar: { label: r.source } }),
    "import Example from '../../../components/Example.astro';",
    '',
    `${n.what ? mdx(n.what) : mdx(label) + ' is a BioMCP source.'}${r.source !== 'purple-book' && (n.bundle || /bundle/i.test(n.what ?? '')) ? ` A [bundle](/local-data/) is a local copy of the source that ${code('biomcp sync' + (n.bundle ? ' ' + n.bundle : ''))} downloads.` : ''} Replies and ${code('--disable-sources')} use the name ${code(r.source)}.`,
    '',
    ...(ownCopyOnly ? [OWN_COPY, ''] : []),
    '| Field | Value |',
    '| --- | --- |',
    `| Source name | ${code(r.source)} |`,
    `| Use group | ${code(r.usage)} |`,
    `| Terms | ${mcell(r.terms)} |`,
    `| Terms page | [${r.terms_url}](${r.terms_url}) |`,
    `| Key | ${key ? `${use}. Set it with [${code('biomcp key set ' + key.name)}](/reference/commands/key-set/) or the environment variable ${code(key.environment)}.` : 'None.'} |`,
    ...(n.bundle && r.source !== 'purple-book' ? [`| Local bundle | [${code('biomcp sync ' + n.bundle)}](/reference/commands/sync/#arguments) |`] : []),
    ...(r.source === 'purple-book' ? [`| Import a local CSV | ${code('biomcp sync purple-book --file PATH')} |`] : []),
    '',
    '## Example',
    '',
    ...(hasExample ? [
      ...(n.example_note ? [mdx(n.example_note), ''] : []),
      `<Example id="${exampleId}" />`,
    ] : [
      'Inspect the source registry without a network request:',
      '',
      '```sh',
      `biomcp --offline health | jq '.result.sources[] | select(.source == "${r.source}") | {source, use, state, reason}'`,
      '```',
      '',
      'Output:',
      '',
      '```json',
      JSON.stringify(metadata, null, 2),
      '```',
    ]),
    '',
    ...(exitOfExample(exampleId) === 4 ? [`${r.source === 'nci' ? 'NCI was skipped because no key was configured' : 'The source did not answer this run'}, so the reply's status is ${code('failed')} and BioMCP exits with code 4. [Limits](#limits) says what the source needs.`, ''] : []),
    '## Commands',
    '',
  ];
  const table = (cs) => ['| Command | Description |', '| --- | --- |', ...cs.map((c) => `| [${code('biomcp ' + name(c))}](${route(c)}) | ${mcell(plainOf(c))} |`)];
  if (selectable.length) lines.push(`Pick this source with ${code('--source ' + r.source)} on these commands:`, '', ...table(selectable), '');
  if (reading.length) lines.push(`These commands can read ${mdx(label)} through their own options or sections. They do not take ${code('--source ' + r.source)}:`, '', ...table(reading), '');
  if (!selectable.length && !reading.length) lines.push(`No command lists this source in its help. The example shows a source registry entry or a request that uses it.`, '');
  const cautions = sourceCautions.get(r.source);
  lines.push('## Limits', '', mdx(n.limits), '',
    ...(cautions ? ['## Cautions', '', ...cautions.split('\n').map((line) => (/^#+ /.test(line) ? `#${line}` : mdx(line))), ''] : []),
    '## Turn it off', '', `Leave this source out of one command with ${code('--disable-sources ' + r.source)}, or add ${code(JSON.stringify(r.source))} to ${code('disable_sources')} in ${code('config.json')}. ${disableGroups.has(r.usage) ? `The group ${code(r.usage)} also excludes sources and fields in that [category](/concepts/glossary/#category).` : 'Use the source name to exclude it; this terms category is not a disable group.'} See [keys and configuration](/getting-started/api-keys/).`, '',
    '## Next', '', n.guide === '/sources/' ? '[Data sources](/sources/) lists every source.'
      : `${n.guide.startsWith('/reference/') ? 'See' : `The task guide for ${mdx(label)} is`} [${mdx(pageTitle(n.guide))}](${n.guide}). [Data sources](/sources/) lists every source.`, '',
    );
  const sourcePage = path.join(SOURCES_OUT, `${srcSlug(r.source)}.mdx`);
  if (check && fs.existsSync(sourcePage)) {
    const body = fs.readFileSync(sourcePage, 'utf8').split('## Commands\n')[1]?.split('## Limits\n')[0] ?? '';
    const actual = [...body.matchAll(/\]\((\/reference\/commands\/[^)]+)\)/g)].map((match) => match[1]).sort();
    const expected = available.map(route).sort();
    if (actual.join(' ') !== expected.join(' ')) {
      throw new Error(`reference: ${r.source} command table differs from help Sources lines; regenerate the reference`);
    }
  }
  files.set(sourcePage, linkTerms(lines.join('\n')).replace(/\n{3,}/g, '\n\n').trimEnd() + '\n');
}
files.set(path.resolve('src/data/sources.json'), JSON.stringify(sourceRows, null, 2) + '\n');
{
  const groups = [...new Set(registry.map((r) => r.usage))];
  const lines = [
    fm({ title: 'Data sources', tab: 'Biomedical source licenses, terms and keys | BioMCP', description: 'Compare the reuse terms, publisher and key for each public source BioMCP reads, and see which ones limit commercial use.', goal: 'Find a BioMCP source, its terms, its key and the commands that read it.', reader: 'A BioMCP user choosing or checking sources' }),
    `BioMCP reads ${registry.length} sources. Each belongs to one use group, a label for its terms: ${groups.map((g) => `${registry.filter((r) => r.usage === g).length} ${code(g)}`).join(', ')}. The table lists every source with its use group, key and publisher terms, as ${code('biomcp --offline health')} reports them without sending a request. The [data sources guide](/sources/) explains use groups and how to turn sources off, and each source links to its own page.`,
    '',
    '| Source | Use group | Key | Terms |',
    '| --- | --- | --- | --- |',
    ...registry.map((r) => `| [${r.source}](${srcRoute(r.source)}) | ${r.usage} | ${keyOf(r.source) ? `${keyUse(r.source).split(';')[0].toLowerCase()}, ${code(keyOf(r.source).environment)}` : ''} | [${cell(r.terms)}](${r.terms_url}) |`),
    '',
    '## Next',
    '',
    'The [data sources guide](/sources/) shows how to check that sources answer and how to turn a use group off.',
  ];
  write('data-sources.md', lines.join('\n'));
}

// ---------- embedded skill examples ----------
{
  const skills = [...run(['skill', 'list']).matchAll(/^(\d+-[a-z0-9-]+): (.+)$/gm)];
  if (!skills.length) throw new Error('reference: empty skill list');
  const rows = skills.map(([, id, title]) => {
    const command = run(['skill', id]).match(/^```sh\n(biomcp[^]*?)\n```/m)?.[1];
    if (!command) throw new Error(`reference: missing first command for skill ${id}`);
    return `| ${cell(title)} | ${code('biomcp skill ' + id)} | ${code(command.replace(/\\?\n\s*/g, ' ')).replaceAll('|', '\\|')} |`;
  });
  write('use-cases.md', [
    fm({ title: 'Embedded worked examples', tab: 'Biomedical research workflows for AI agents | BioMCP', description: 'Worked examples for treatment evidence, trial recruitment, variant pathogenicity, pharmacogenomics and more, each with its first command.', goal: 'Find an embedded example for a question.', reader: 'An agent builder or researcher' }),
    'Run the command in the Read column to see each workflow and how to read its reply. Each one is a starting point for a kind of question, not a complete answer. The [agent skill](/getting-started/mcp-clients/agent-skill/) carries the same examples.',
    '',
    '| Workflow | Read | First command |', '| --- | --- | --- |',
    ...rows, '',
  ].join('\n'));
}

// ---------- configuration file ----------
const settingDefaults = YAML.parse(fs.readFileSync('src/data/config-defaults.yaml', 'utf8'));
const settingExample = (key, value) => {
  const filename = path.join(isolated, 'setting-example.json');
  fs.writeFileSync(filename, JSON.stringify(value), { mode: 0o600 });
  const reply = JSON.parse(run(['--config', filename, '--format', 'json', 'key', 'list']));
  if (reply.status !== 'complete') throw new Error(`configuration: binary rejected the example for ${key}`);
};
const settingShape = (key) => JSON.stringify({ [key]: settingDefaults[key].example }, null, 2);
write('settings.md', [
  fm({ title: 'Configuration settings', tab: 'BioMCP settings and default values', description: 'Every setting BioMCP accepts in its configuration file, with the default value and an example.', goal: 'Look up a configuration setting.', reader: 'A BioMCP operator or user' }),
  'All top-level settings are optional. [Write config.json](/getting-started/api-keys/config-file/) shows how to select and check a file.',
  '',
  '| Setting | Value type | Default | Example JSON | Purpose |',
  '| --- | --- | --- | --- | --- |',
  ...configRows(YAML.parse(fs.readFileSync('src/data/config-settings.yaml', 'utf8')), settingDefaults, settingExample),
  '',
  '## Source pacing',
  '',
  'Use a source bucket name as the key. Each rate supplies a number of requests and an interval in seconds. Set `in_flight` for concurrency. Omitted fields keep the registered values.',
  '',
  '```json', settingShape('source_pacing'), '```', '',
  '## Source keys',
  '',
  'Use the configuration property reported by `biomcp key list`. The value below is a placeholder. Run `biomcp key set ncbi` to store the credential without typing it into a shell command.',
  '',
  '```json', settingShape('keys'), '```', '',
].join('\n'));

// --fields stays out of the root help's option list, which a size ratchet bounds; each search's and
// section's help names its fields. This sentence restates the option's own help text.
const FIELDS_NOTE = `${code('--fields NAMES')} keeps only the named row fields, or dotted paths inside them, of a search or of a named section. Each such command's help lists the field names it accepts; other commands refuse it. [Ask for less](/concepts/progressive-disclosure/#ask-for-less-or-for-several-sections) shows it.`;
// ---------- global options ----------
write('global-options.md', [
  fm({ title: 'Global options', tab: 'BioMCP options that work with every command', description: 'Set the output format, work offline, skip saved replies, turn off sources or choose a configuration file with any BioMCP command.', goal: 'Look up the options shared by every BioMCP command.', reader: 'A BioMCP user or agent' }),
  `Put global options before or after the command.`,
  '',
  '| Option | Value | Choices | Default | Description | Guide |',
  '| --- | --- | --- | --- | --- | --- |',
  ...globalOptions.map((o) => `| ${code(o.name)} | ${o.value ? code(o.value) : 'none'} | ${o.choices ? o.choices.split(', ').map(code).join(', ') : '—'} | ${o.defaultValue ? code(o.defaultValue) : '—'} | ${cell(o.description)} | ${{ '--format': '[Results](/results/)', '--disable-sources': '[Data sources](/sources/)', '--source-pacing': '[Keys and configuration](/getting-started/api-keys/)', '--config': '[Keys and configuration](/getting-started/api-keys/)', '--offline': '[Local data](/local-data/)', '--fresh': '[Local data](/local-data/)' }[o.name] ?? ''} |`),
  '',
  FIELDS_NOTE,
  '',
].join('\n'));

// ---------- exit codes ----------
const MEANING = {
  Success: 'The command finished with status `complete` or `partial`. A partial reply\'s `incomplete` list names what it is missing and where; read it and the source outcomes. [How status is decided](/reference/envelope/#how-status-is-decided) gives the rules.',
  Absent: 'The command finished and the sources returned no matching record. Status `absent`. This is the answer for that source, query and filters, not proof that the thing does not exist.',
  Usage: 'The arguments were wrong, a selector is retired, or a pool cursor does not match its search. A rejected ClinicalTrials.gov continuation request can also return this code. The error names a code such as `usage.arguments` and often the replacement command.',
  Expired: 'A retained pool or snapshot expired. The reply carries the command that restarts the search.',
  Failed: 'No source the command needed answered: each failed or was skipped. Status `failed`. Each source outcome names its reason, such as `deadline-exceeded` or `rejected`.',
  Local: 'A local step failed: the configuration file, the cache, a saved file or writing the output. The error code is `local.failure`.',
};
write('error-codes.md', [
  fm({ title: 'Error and exit codes', tab: 'BioMCP exit codes and error codes', description: 'What each BioMCP exit code means and what a script or agent should do next.', goal: 'Find what a BioMCP exit code means and what to do next.', reader: 'A developer or agent scripting BioMCP' }),
  `BioMCP sets each command's exit code from the reply's ${code('status')}. A script can branch on the exit code without reading the output.`,
  '',
  '| Exit code | Status | Meaning |',
  '| --- | --- | --- |',
  ...exitCodes.map((e) => `| ${e.code} | ${e.status} | ${MEANING[e.status] ?? ''} |`),
  '',
  'Read [results](/results/) for the reply envelope and [troubleshooting](/troubleshooting/) for the common failures.',
  '',
].join('\n'));

// ---------- MCP tools ----------
{
  const lines = [
    fm({ title: 'MCP server tools', tab: 'BioMCP MCP tools: names, inputs and safety', description: 'Every tool the BioMCP MCP server offers, with inputs, search and fetch support for ChatGPT, and what a tool can change on your computer.', goal: 'Look up the MCP tools, their arguments and descriptions.', reader: 'A developer connecting an MCP client to BioMCP' }),
    '[Connect an agent](/getting-started/mcp-clients/) to set up a client, or [run an HTTP server](/getting-started/remote-http/) to configure a network listener.',
    '',
    '## Default tools',
    '',
    `A plain ${code('biomcp serve')} advertises ${tools.length} tools, which reach every [typed tool](#typed-entity-tools).`,
    '',
  ];
  const describe = (t) => {
    const props = Object.entries(t.inputSchema?.properties ?? {});
    lines.push(`### ${t.name}`, '', '| Argument | Type | Required |', '| --- | --- | --- |',
      ...props.map(([k, v]) => `| ${code(k)} | ${v.type}${v.items ? ` of ${v.items.type}` : ''} | ${(t.inputSchema.required ?? []).includes(k) ? 'yes' : 'no'} |`), '');
    if (t.annotations) lines.push(`Annotations: ${Object.entries(t.annotations).map(([k, v]) => `${code(k)} ${v}`).join(', ')}.`, '');
    lines.push('Description sent to the client, with its lines wrapped at 80 characters:', '', '```text', wrapText(t.description), '```', '');
  };
  tools.forEach(describe);
  lines.push('## Single mode tools', '', `${code('biomcp serve --tool-mode single')} advertises ${singleTools.length} tools.`, '');
  singleTools.forEach(describe);
  lines.push(
    "## Search and fetch",
    "",
    "For research clients that expect two read-only tools, set `\"mcp_compact_research_tools\": true` to add `search` and `fetch` to the default pair. Single mode includes them too.",
    "",
    "Give `search` an entity and arguments such as `gene BRAF --limit 2`, or plain article text. Pass a result ID such as `gene HGNC:1097` to `fetch` to read the record in Markdown with its sources. Use the `biomcp` tool for rows without an exact record ID. A remote client needs a reachable [HTTP server](/getting-started/remote-http/) with authentication in front of it.",
    "",
    "**Never include patient names, record numbers or other identifying details.** Your search words go to the public sources.",
    "",
    "## What the tools can change",
    "",
    "Over stdio, `call_tool` can run the `biomcp` tool with your configuration and cache.",
    "",
    "- `sync` downloads a [bundle](/local-data/) into the store.",
    "- `store clean` removes expired local state and older cache files.",
    "- `--fresh` requests data again instead of using a cached reply.",
    "- File saves such as `article text --save` create files. They cannot overwrite a file over MCP.",
    "- In typed mode, the default, the separate `saved` tool can write and delete [saved searches, lists and notes](/how-to/saved-work/). The `biomcp` tool cannot run `saved`.",
    "",
    "HTTP refuses sync, cleanup, fresh reads and file saves. Saved work over HTTP requires `--saved-folder` and is separate for each account. Both transports refuse `key` commands.",
    "",
  );
  const mcpDocs = fs.readFileSync(path.resolve('../docs/reference/mcp-tools.md'), 'utf8');
  const [, modeDocs] = mcpDocs.split('## Tool modes\n');
  if (!modeDocs?.includes('## MCP reply form')) throw new Error('reference: missing MCP mode or reply form documentation');
  const typedExamples = new Map([...modeDocs.matchAll(/^\| `(\w+)` \| [^|]+\| [^|]+\| (.+?) \|$/gm)].map(([, tool, example]) => [tool, example]));
  if (!typedExamples.size) throw new Error('reference: empty typed MCP example table');
  const mcpGuide = modeDocs.trim()
    .replace(/^\|.*\n/gm, '')
    .replace('](../../release/notes.md#typed-tool-names-for-0x-and-hosted-users)', '](/upgrade-from-0-9/#steps)')
    .replace('](../../site/src/content/docs/reference/settings.md)', '](/reference/settings/)');
  lines.push('## Typed entity tools', '', '| Tool | Actions | Example arguments |', '| --- | --- | --- |', ...typedTools.map((tool) => {
    const props = Object.keys(tool.inputSchema?.properties ?? {});
    if (!props.length) throw new Error(`reference: missing input properties for MCP tool ${tool.name}`);
    if (!props.includes('action')) {
      if (typedExamples.has(tool.name)) throw new Error(`reference: missing action selector for MCP tool ${tool.name}`);
      return `| ${code(tool.name)} | Direct arguments: ${props.map(code).join(', ')} | — |`;
    }
    const actions = props.filter((name) => name !== 'action' && name !== 'fields');
    if (!actions.length) throw new Error(`reference: empty MCP Actions cell for ${tool.name}`);
    return `| ${code(tool.name)} | ${actions.map(code).join(', ')} | ${typedExamples.get(tool.name) ?? '—'} |`;
  }), '', '## Tool modes', '', mcpGuide, '');
  write('mcp-server.md', lines.join('\n'));
}

// ---------- reply envelope: the enums every reply uses, from the JSON schemas ----------
const envelopeFacts = {};
{
  const defs = Object.fromEntries(replySchemas.flatMap(({ schema }) => Object.entries(schema.$defs ?? {}).map(([name, def]) => [name.replace(/^Reply_/, ''), def])));
  for (const [name, def] of Object.entries(defs)) {
    if (def['x-extensible-enum']) defs[name] = { ...def, enum: def['x-extensible-enum'] };
    if (!def.enum && (def.anyOf || def.oneOf)) defs[name] = { ...def, enum: (def.anyOf ?? def.oneOf).flatMap((part) => part.enum ?? (part.const !== undefined ? [part.const] : [])) };
  }
  const HIDE = ['replay-miss'];
  const table = (d, head) => {
    const xs = d['x-enum-descriptions'] ?? [];
    return [`| ${head} | Meaning |`, '| --- | --- |', ...d.enum.map((v, i) => [v, (xs[i] ?? '').trim()]).filter(([v]) => !HIDE.includes(v)).map(([v, m]) => `| ${code(v)} | ${cell(m)} |`)].join('\n');
  };
  const list = (d) => d.enum.filter((v) => !HIDE.includes(v)).map(code).join(', ');
  // status and sources[].state: the schema gives the values, src/data/envelope.yaml their meanings.
  for (const [field, def] of [['status', defs.Status], ['state', defs.SourceState], ['kind', defs.StepKind], ['problem', defs.ProblemCode]]) {
    const want = def.enum.filter((v) => !HIDE.includes(v));
    const have = Object.keys(meanings[field] ?? {});
    const missing = want.filter((v) => !have.includes(v));
    const extra = have.filter((v) => !want.includes(v));
    if (missing.length || extra.length) { console.error(`reference: src/data/envelope.yaml ${field} differs from the schema: missing ${missing.join(', ') || 'none'}, extra ${extra.join(', ') || 'none'}`); process.exit(1); }
  }
  const exitOf = (v) => exitCodes.find((e) => e.status.toLowerCase() === v)?.code ?? 0;
  envelopeFacts.status = defs.Status.enum.map((v) => ({ value: v, meaning: meanings.status[v], exit: exitOf(v) }));
  envelopeFacts.state = defs.SourceState.enum.filter((v) => !HIDE.includes(v)).map((v) => ({ value: v, meaning: meanings.state[v] }));
  envelopeFacts.kind = defs.StepKind.enum.map((v) => ({ value: v, meaning: meanings.kind[v] }));
  const meaningTable = (field) => [field === 'status' ? '| Status | Meaning | Exit code |' : `| ${field === 'kind' ? 'Kind' : 'State'} | Meaning |`, field === 'status' ? '| --- | --- | --- |' : '| --- | --- |',
    ...envelopeFacts[field].map((r) => `| ${code(r.value)} | ${cell(r.meaning)} |${field === 'status' ? ` ${r.exit} |` : ''}`)].join('\n');
  write('envelope.md', [
    fm({ title: 'Reply envelope', tab: 'BioMCP reply fields: status, sources and errors', description: 'The exact values a BioMCP reply can use for its status, source state, failure reason, reuse terms and error code.', goal: 'Look up the exact values of the fields every BioMCP reply carries.', reader: 'A developer or agent parsing BioMCP JSON' }),
    `Every ${site.product} reply is one JSON object. Data replies carry ${code('schema')}, ${code('status')}, ${code('query')}, ${code('result')}, and ${code('sources')}. Pages can add ${code('page')}. Replies include ${code('next')} when a follow-up command is available. Errors carry ${code('schema')} ${code(replySchemas.find(({ id }) => id.startsWith('biomcp.error/')).id)}, ${code('status')} and ${code('error')}. The values below come from the reply schemas; ${code('biomcp schema ID')} prints a full schema. [Results](/results/) explains how to read them.`,
    '',
    '## status',
    '',
    `${esc(defs.Status.description)} Values: ${list(defs.Status)}. Error replies use ${list(defs.ErrorStatus ?? { enum: [] }) || code('usage') + ' or ' + code('local')}.`,
    '',
    meaningTable('status'),
    '',
    '## How status is decided',
    '',
    ...meanings.rules.flatMap((rule) => [rule, '']),
    '## sources[].state',
    '',
    `${esc(defs.SourceState.description)} Values: ${list(defs.SourceState)}.`,
    '',
    meaningTable('state'),
    '',
    '## sources[].reason',
    '',
    esc(defs.Reason.description),
    '',
    table(defs.Reason, 'Reason'),
    '',
    '## sources[].use',
    '',
    `${esc(defs.Use.description)} Values: ${list(defs.Use)}. [Data sources](/sources/) explains each group.`,
    '',
    '## problems[].code',
    '',
    `${esc(defs.ProblemCode?.description ?? '')} Each problem also names its ${code('source')}, ${code('record')} and ${code('field')}.`,
    '',
    '| Code | Meaning |',
    '| --- | --- |',
    ...Object.entries(meanings.problem).map(([v, m]) => `| ${code(v)} | ${cell(m)} |`),
    '',
    '## next[].kind',
    '',
    `${esc(defs.StepKind.description)} Values: ${list(defs.StepKind)}. Each entry's ${code('args')} is a complete command without the leading ${code('biomcp')}.`,
    '',
    meaningTable('kind'),
    '',
    '## local_error',
    '',
    `Names a failure on your own computer. The sources may still have answered. Values: ${list(defs.CacheProblem)}.`,
    '',
    '## error.code',
    '',
    `${esc(defs.ErrorCode.description)} Values: ${list(defs.ErrorCode)}. [Exit codes](/reference/error-codes/) maps each status to a process exit code.`,
    '',
  ].join('\n'));
}

// ---------- 0.9 to 1.0 command map, from the parity ledger's generated table ----------
{
  const up = fs.readFileSync(path.resolve('../sdlc/planning/upgrade.md'), 'utf8');
  const block = up.split('<!-- upgrade-commands -->')[1].split('<!-- /upgrade-commands -->')[0];
  const rows = block.split('\n').filter((l) => l.startsWith('| `')).map((l) => l.split('|').slice(1, -1).map((c) => c.trim()));
  const reader = fs.readFileSync(path.resolve('../docs/upgrade.md'), 'utf8');
  const replacements = new Map();
  for (const line of reader.split('\n').filter((line) => line.startsWith('| `'))) {
    const [, before, after] = line.split('|');
    for (const [old] of before.matchAll(/`[^`]+`/g)) replacements.set(old, after.trim());
  }
  if (!rows.length || !replacements.size) throw new Error('reference: empty 0.9 command map');
  const counts = {};
  for (const r of rows) counts[r[1]] = (counts[r[1]] ?? 0) + 1;
  write('upgrade-map.md', [
    fm({ title: 'Command map from 0.9 to 1.0', tab: 'Map old BioMCP commands to current ones', description: 'Find an old BioMCP command and see whether it was kept, renamed or dropped, and what to run instead.', goal: 'Find what happened to one 0.9 command or option in BioMCP 1.0.', reader: 'A BioMCP 0.9 user moving scripts or agents to 1.0' }),
    `This map lists ${rows.length} ${site.product} 0.9 commands and their outcome in ${site.version}: ${Object.entries(counts).map(([k, v]) => `${v} ${k.toLowerCase().replace(' by ruling', '')}`).join(', ')}. [Upgrading from 0.9](/upgrade-from-0-9/) explains the main changes.`,
    '',
    'Add `biomcp` before the commands in the table. Dropped commands have no equivalent. Deferred commands and options are unavailable in 1.0.',
    '',
    '| 0.9 command | 1.0 command | Outcome | Dropped options | Deferred options |',
    '| --- | --- | --- | --- | --- |',
    ...rows.map(([old, outcome, dropped, deferred]) => {
      const replacement = replacements.get(old);
      const ported = outcome === 'Ported or renamed';
      if (ported && (!replacement?.includes('`') || replacement.startsWith('Unavailable'))) {
        throw new Error(`reference: missing 1.0 command for ${old} in docs/upgrade.md`);
      }
      return `| ${old} | ${ported ? replacement : 'Unavailable'} | ${outcome.replace(' by ruling', '')} | ${dropped} | ${deferred} |`;
    }),
    '',
  ].join('\n'));
}

// ---------- reference index ----------
write('index.md', [
  fm({ title: 'Reference', tab: 'BioMCP reference: commands, sources and MCP tools', description: 'Look up every BioMCP command, option, source, setting, MCP tool, error code and reply format.', goal: 'Find the reference page for a command, entity, source, option, exit code or MCP tool.', reader: 'A BioMCP user or agent looking up an exact fact' }),
  `Look up a command, a source or a reply field.`,
  '',
  `- [Commands](/reference/commands/): all ${help.length} commands, one page each.`,
  `- [Entities and sections](/reference/entities/): the ${entities.length} kinds of record and the parts each one can add.`,
  `- [Sources](/reference/data-sources/): the ${registry.length} sources, their terms and keys.`,
  '- [Configuration settings](/reference/settings/): accepted config.json properties.',
  '- [Global options](/reference/global-options/): options every command accepts.',
  '- [Reply envelope](/reference/envelope/): statuses, source states, reasons, use groups and error codes.',
  '- [Exit codes](/reference/error-codes/): what each exit code means.',
  '- [Glossary](/concepts/glossary/): terms for sources, records and paging.',
  '- [Reply formats](/reference/schemas/): what a reply looks like, with a schema file for each format.',
  '- [Worked examples](/reference/use-cases/): a starting command for each kind of question.',
  '- [Command map from 0.9](/reference/upgrade-map/): what happened to each 0.9 command.',
  `- [MCP tools](/reference/mcp-server/): the ${tools.length} tools the server offers.`,
  '',
  `Run ${code('biomcp help')} to discover commands, or ${code('biomcp help get gene')} for one command. ${code('biomcp schema ID')} prints a reply's JSON schema, such as ${code('biomcp schema ' + replySchemas.find(({ id }) => id.startsWith('biomcp.gene-cards/')).id)}.`,
  '',
].join('\n'));

// ---------- facts for the guide pages ----------
const facts = { envelope: envelopeFacts, commands: help.length, entities: entities.length, entity_names: entities, sources: registry.length, tools: tools.length, keys: keys.map((k) => ({ source: k.name, environment: k.environment, config: k.config })) };
files.set(path.resolve('src/data/reference.json'), JSON.stringify(facts, null, 2) + '\n');

// ---------- the counts in site.json must match the build ----------
for (const [k, v] of Object.entries({ entities: entities.length, sources: registry.length, commands: help.length, mcp_tools: tools.length, typed_mcp_tools: typedTools.length, keys: keys.length })) {
  if (!check) site.counts[k] = v;
  if (site.counts?.[k] !== v) { console.error(`reference: site.json counts.${k} is ${site.counts?.[k]}, the build has ${v}`); process.exit(1); }
}

if (!check) files.set(path.resolve('src/data/site.json'), JSON.stringify(site, null, 2) + '\n');

// The tools sentence in site.json names every tool the server lists.
for (const t of tools) if (!String(site.mcp_tools ?? '').includes(`\`${t.name}\``)) { console.error(`reference: site.json mcp_tools does not name the tool ${t.name}`); process.exit(1); }

// ---------- write or check ----------
const existing = (dir) => (fs.existsSync(dir) ? fs.readdirSync(dir, { recursive: true }).map((f) => path.join(dir, f)).filter((f) => fs.statSync(f).isFile()) : []);
if (check) {
  const diffs = [];
  for (const [f, text] of files) if (!fs.existsSync(f) || !same(fs.readFileSync(f, 'utf8'), text)) diffs.push(path.relative('.', f));
  for (const f of [...existing(OUT), ...existing(SOURCES_OUT).filter((f) => !f.endsWith('index.mdx'))]) if (!files.has(f)) diffs.push(`${path.relative('.', f)} (stale)`);
  if (diffs.length) {
    console.error(`reference: ${diffs.length} page(s) differ from the build; run npm run reference\n` + diffs.slice(0, 20).join('\n'));
    process.exit(1);
  }
  console.log(`reference: ${files.size} files match the build`);
} else {
  const before = new Map([...files.keys()].filter((f) => fs.existsSync(f)).map((f) => [f, fs.readFileSync(f, 'utf8')]));
  fs.rmSync(OUT, { recursive: true, force: true });
  for (const f of existing(SOURCES_OUT)) if (!f.endsWith('index.mdx')) fs.rmSync(f);
  for (const [f, text] of files) {
    fs.mkdirSync(path.dirname(f), { recursive: true });
    fs.writeFileSync(f, stamp(text, before.get(f) ?? null));
  }
  console.log(`reference: wrote ${files.size} files`);
}
