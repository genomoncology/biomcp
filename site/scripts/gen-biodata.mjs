// Build the static reference and its filter index from Cargo's exact BioData revision.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { isDeepStrictEqual } from 'node:util';
import YAML from 'yaml';

const docs = 'src/content/docs/biodata';
const assets = 'public/biodata';
const readJSON = (file) => JSON.parse(fs.readFileSync(file, 'utf8'));
const cli = (command, args, cwd) => execFileSync(command, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim();

const familyRules = [
  ['trial', 'Trials', /^(trial|nct-id|ctgov|nci-trial|biomarker)(-|$)/],
  ['drug', 'Drugs', /^(drug|fda-drug|authorization-date-role|purple-book|who-date-status)(-|$)/],
  ['variant', 'Variants', /^(variant|allele|alteration|hgvs|iscn|clinvar|accession|coding|copy|population|sequence|transcript|genomic|chromosome|cigar|cytoband|ref-seq|refseq|mane|rs-id|vcv-id|scv-id|rcv-id|vrs-id|ca-id|cosmic-id|acmg-amp2015|amp-asco-cap2017|oncokb-level|oncokb-oncogenicity|civic-evidence-level|gnomad|category|nmd-escape|so-code|edit-kind|genotype-filter|predictor-score|profile|expression|representation|source-reference|reference-assembly|unchecked-notation|unchecked-representation|region|uncertain-location|assertion|unmapped-assertion|cosmic-record|alpha-genome|hotspot|vcf|predictor-context|civic-common-statement|civic-feature-type|civic-kind|civic-member|civic-native-claim|civic-profile|civic-significance|civic-statement|civic-status|civic-therapy|curated)(-|$)/],
  ['gene', 'Genes', /^(gene|hgnc|ensembl|ncbi-gene|clingen|clin-gen|gencc|constraint|withdrawn-gene|civic-gene|oncokb|tissue-ntpm|cancer-ptpm|rna-abundance|rna-unit|locus|match-kind|symbol-gene-ref)(-|$)/],
  ['disease', 'Diseases', /^(disease|mondo|omim|ncit|cbioportal-cancer|orphanet)(-|$)/],
  ['article', 'Articles and authors', /^(article|author|orcid|semantic-scholar|pub-med|pubmed|pmid|pmcid|doi|europepmc|mesh|publication|abstract|annotated-entity|annotation-kind|citation-intent|citation-classification|citation-context|figure-caption|litvar|lit-var|pmc-record|supplement-cell-text|supplement-file|supplement-sheet|supplement-url|text-citation|affiliation)(-|$)/],
  ['adverse-event', 'Adverse events', /^(adverse-event|faers|maude|vaers|report-id|report-date|with-unit-finite-number-faers)(-|$)/],
  ['diagnostic', 'Diagnostics', /^(diagnostic|companion|device|pma|fda-pma|gtr|who)(-|$)/],
  ['protein', 'Proteins', /^(protein|interaction|uni-prot|uniprot|inter-pro|interpro|amino-acids|residue)(-|$)/],
  ['pathway', 'Pathways', /^(pathway|reactome|wiki-pathways|wikipathways|complex-portal)(-|$)/],
  ['phenotype', 'Phenotypes', /^(phenotype|hp-id|hpo)(-|$)/],
  ['pharmacogenomics', 'Pharmacogenomics', /^(pgx|pharmacogenomic|clin-pgx|clinpgx|pa-id)(-|$)/],
  ['study', 'Studies', /^(study|gwas|github-contents)(-|$)/],
  ['cell-line', 'Cell lines', /^(cell-line|cellosaurus|chembl-cell)(-|$)/],
  ['grant', 'Grants', /^(grant)(-|$)/],
];
const shared = ['shared', 'Shared types'];
// Types that belong to no one family. Any other key that matches no family rule fails
// the build, so a renamed BioData key cannot slip into Shared types unnoticed.
const sharedKeys = new Set([
  'attribution', 'authorization-date', 'authorization-event', 'base', 'bound', 'build',
  'cohort-observation', 'cohort-unit', 'concept', 'condition-count', 'contig', 'curie',
  'direction', 'document-text', 'finite-number', 'fraction', 'identifier-int64', 'identifier-namespace',
  'identifier-nonzero-uint64', 'identifier-text', 'license', 'markdown', 'method',
  'partial-date', 'position1', 'predicate', 'proposition', 'publisher-record', 'scientific-p-value',
  'source-release', 'source-text', 'span0', 'statement', 'statistic-estimate', 'statistic-selector', 'strand',
  'subject', 'summary-source', 'term', 'text', 'uncertain-span0', 'with-unit-finite-number-text',
  'source-local-timestamp-value', 'source-release-date', 'source-release-version', 'source-timestamp-value',
]);
const familyOf = (key) => (familyRules.find(([, , pattern]) => pattern.test(key)) ?? shared)[0];
const route = (family) => `/biodata/${family}/`;
const escape = (value) => String(value).replace(/[&<>"|*_`\\\[\]~]/g, (char) => `&#${char.charCodeAt(0)};`);
const anchorPart = (value) => value.replace(/[^A-Za-z0-9_.-]/gu, (char) => `~${char.codePointAt(0).toString(16)}~`);
const code = (value) => `<code>${escape(value)}</code>`;
// A type or field without a description shows nothing rather than a placeholder.
const description = (schema) => escape(schema.description?.trim().replace(/\s+/g, ' ') ?? '');
const url = (entry) => `${route(entry.family)}#${entry.anchor}`;
const typeLink = (entry) => `<a href="${url(entry)}">${code(entry.name)}</a>`;
const shape = ({ $id, $schema, $defs, title, ...rest }) => rest;

function loadSchemas(checkout) {
  const dir = path.join(checkout, 'schemas');
  const registry = readJSON(path.join(dir, 'ids.json'));
  const entries = new Map();
  for (const file of fs.readdirSync(dir).filter((file) => file.endsWith('.schema.json')).sort()) {
    const schema = readJSON(path.join(dir, file));
    const match = /^biodata\.([a-z0-9-]+)\/(\d+)$/.exec(schema.$id);
    if (!match || file !== `biodata.${match[1]}-${match[2]}.schema.json`) {
      throw new Error(`Unexpected BioData schema ID in ${file}: ${schema.$id}`);
    }
    if (!schema.title || entries.has(schema.$id) || !Object.hasOwn(registry, schema.$id)) {
      throw new Error(`Missing title, duplicate ID or unregistered schema: ${file}`);
    }
    const [, key, version] = match;
    entries.set(schema.$id, {
      file, schema, family: familyOf(key), anchor: `${key}-${version}`, name: schema.title,
      rustType: registry[schema.$id].type, owner: null,
    });
  }
  const unplaced = [...entries.values()].filter(({ family, anchor }) => family === shared[0]
    && !sharedKeys.has(anchor.replace(/-\d+$/, ''))).map(({ anchor }) => anchor);
  if (unplaced.length) {
    throw new Error(`BioData types match no family; add each to a family rule or to sharedKeys: ${unplaced.join(', ')}`);
  }
  const missing = Object.keys(registry).filter((id) => !entries.has(id));
  if (!entries.size || missing.length) {
    throw new Error(`Pinned BioData revision lacks checked-in schemas${missing.length ? ` (first missing: ${missing[0]})` : ''}`);
  }
  return entries;
}

// Schemars embeds local definitions. Link to a public type only when its shape and
// the definitions it refers to agree. Keep other definitions with their owning schema.
function localDefinitions(entries) {
  const byName = new Map();
  for (const entry of entries.values()) {
    if (!byName.has(entry.name)) byName.set(entry.name, []);
    byName.get(entry.name).push(entry);
  }
  const definitions = new Map();
  for (const entry of entries.values()) {
    const local = new Map();
    for (const [name, schema] of Object.entries(entry.schema.$defs ?? {})) {
      const matches = (byName.get(name) ?? []).filter((candidate) =>
        sameDefinition(schema, entry.schema, candidate.schema, candidate.schema));
      const anchor = `${entry.anchor}--def-${anchorPart(name)}`;
      local.set(name, matches.length === 1 ? matches[0] : {
        schema, anchor, name, family: entry.family, owner: entry,
      });
    }
    definitions.set(entry, local);
  }
  return { byName, definitions };
}

const localRef = '#/$defs/';
const defName = (ref) => decodeURIComponent(ref.slice(localRef.length)).replaceAll('~1', '/').replaceAll('~0', '~');

function references(node) {
  if (!node || typeof node !== 'object') return [];
  return [
    ...(typeof node.$ref === 'string' ? [node.$ref] : []),
    ...Object.values(node).flatMap(references),
  ];
}

function sameDefinition(left, leftRoot, right, rightRoot, seen = new Set()) {
  if (!left || !right || !isDeepStrictEqual(shape(left), shape(right))) return false;
  return references(shape(left)).filter((ref) => ref === '#' || ref.startsWith(localRef)).every((ref) => {
    if (seen.has(ref)) return true;
    seen.add(ref);
    if (ref === '#') return sameDefinition(leftRoot, leftRoot, rightRoot, rightRoot, seen);
    const name = defName(ref);
    return sameDefinition(leftRoot.$defs?.[name], leftRoot, rightRoot.$defs?.[name], rightRoot, seen);
  });
}

function resolveRef(ref, root, entries, definitions) {
  if (ref === '#') return root;
  const target = ref.startsWith(localRef) ? definitions.get(root).get(defName(ref)) : entries.get(ref);
  if (!target) throw new Error(`${root.file}: unresolved type reference ${ref}`);
  return target;
}

function typeText(schema, resolve) {
  if (typeof schema === 'boolean') return schema ? 'Any JSON value' : 'No valid value';
  if (schema.$ref) return typeLink(resolve(schema.$ref));
  if (Object.hasOwn(schema, 'const')) return code(JSON.stringify(schema.const));
  if (schema.enum) {
    const values = schema.enum.map((value) => code(JSON.stringify(value)));
    if (schema['x-enum-open']) values.push(code(schema.type));
    return values.join(' or ');
  }
  const alternatives = schema.oneOf ?? schema.anyOf ?? schema.allOf;
  if (alternatives) return alternatives.map((item) => typeText(item, resolve)).join(schema.allOf ? ' and ' : ' or ');
  if (schema.prefixItems) return `Tuple of ${schema.prefixItems.map((item) => typeText(item, resolve)).join(', ')}`;
  if (schema.type === 'array' || schema.items) return schema.items ? `Array of (${typeText(schema.items, resolve)})` : 'Array';
  if (Array.isArray(schema.type)) return schema.type.map(code).join(' or ');
  if (schema.type === 'object' && typeof schema.additionalProperties === 'object') {
    return `Object with values of type ${typeText(schema.additionalProperties, resolve)}`;
  }
  return schema.type ? code(schema.type) : 'See schema';
}

function fieldRows(schema, entry, resolve, fields, parent = '', group = '') {
  const rows = [];
  for (const [name, field] of Object.entries(schema.properties ?? {})) {
    const label = parent ? `${parent}.${name}` : name;
    const anchor = `${entry.anchor}--${group}field-${anchorPart(label)}`;
    const required = schema.required?.includes(name) ? 'Required' : 'Optional';
    fields.push([label, anchor]);
    rows.push(`| <span id="${anchor}">${code(label)}</span> | ${typeText(field, resolve)} | ${required} | ${description(field)} |`);
    rows.push(...nestedRows(field, entry, resolve, fields, label, group));
  }
  return rows;
}

function nestedRows(schema, entry, resolve, fields, label, group) {
  const rows = fieldRows(schema, entry, resolve, fields, label, group);
  if (schema.items) rows.push(...nestedRows(schema.items, entry, resolve, fields, `${label}[]`, group));
  const variants = schema.oneOf ?? schema.anyOf ?? schema.allOf ?? [];
  for (const [i, variant] of variants.entries()) {
    rows.push(...nestedRows(variant, entry, resolve, fields, `${label} (shape ${i + 1})`, group));
  }
  return rows;
}

function renderEntry(entry, resolve, tree, names, index) {
  const { schema, name, anchor, owner } = entry;
  const label = owner ? `${owner.name} · ${name}` : names.length > 1 ? `${name} · ${schema.$id}` : name;
  const fields = [];
  const lines = [
    `<h2 id="${anchor}">${escape(label)}</h2>`,
    description(schema),
    owner ? `[Definition in ${escape(owner.name)}’s schema](${tree}/schemas/${owner.file})`
      // A Markdown code span, so the site's prose checks read the ID as code (IDs are checked above).
      : `[JSON Schema](${tree}/schemas/${entry.file}) · \`${schema.$id}\``,
  ];
  const variants = schema.oneOf ?? schema.anyOf ?? schema.allOf ?? [];
  const rows = fieldRows(schema, entry, resolve, fields);
  if (!rows.length && !variants.length) lines.push(`**JSON type** ${typeText(schema, resolve)}`);
  const table = (rows) => ['| Field | Type | Presence | Description |', '| --- | --- | --- | --- |', ...rows].join('\n');
  if (rows.length) lines.push(table(rows));
  const join = schema.allOf ? 'All of the following shapes apply.' : 'The schema lists the following shapes.';
  if (variants.length) lines.push(join);
  for (const [i, variant] of variants.entries()) {
    const choice = fieldRows(variant, entry, resolve, fields, '', `shape-${i + 1}-`);
    lines.push(`### Shape ${i + 1}`, variant.description && description(variant), choice.length ? table(choice) : typeText(variant, resolve));
  }
  index.push([label, anchor, fields, entry.rustType ?? '']);
  return lines.filter(Boolean).join('\n\n');
}

// label is the short name the BioData menu shows; site search and the browser tab show the full title.
function frontmatter(title, summary, verified, overview = false, label) {
  return `---\n${YAML.stringify({
    title,
    ...(label ? { sidebar: { label } } : {}),
    description: summary,
    goal: 'Find BioData record types and their JSON fields',
    reader: 'A developer or researcher reading structured biomedical records',
    kind: overview ? 'index' : 'reference',
    verified,
    tableOfContents: false,
    head: [
      { tag: 'link', attrs: { rel: 'stylesheet', href: '/biodata/filter.css' } },
      { tag: 'script', attrs: { src: '/biodata/filter.js', defer: true } },
    ],
  })}---\n\n`;
}

const filter = `<div data-biodata-filter data-pagefind-ignore="all" hidden>
<label for="biodata-query">Find a BioData type or field</label>
<input id="biodata-query" type="search" autocomplete="off">
<p role="status"></p>
<ul></ul>
</div>`;

function writeReference(entries, tree, verified) {
  const { byName, definitions } = localDefinitions(entries);
  const families = new Map();
  for (const entry of entries.values()) {
    for (const ref of references(entry.schema)) resolveRef(ref, entry, entries, definitions);
    if (!families.has(entry.family)) families.set(entry.family, []);
    families.get(entry.family).push(entry);
  }
  const index = [];
  const pages = new Map();
  const links = [];
  for (const [key, name] of [...familyRules, shared].sort((a, b) => a[1].localeCompare(b[1]))) {
    const family = families.get(key);
    if (!family) continue;
    links.push(`- [${name}](${route(key)})`);
    const types = [];
    const sections = [];
    family.sort((a, b) => a.name.localeCompare(b.name) || a.anchor.localeCompare(b.anchor));
    for (const entry of family) {
      const resolve = (ref) => resolveRef(ref, entry, entries, definitions);
      sections.push(renderEntry(entry, resolve, tree, byName.get(entry.name), types));
      for (const local of definitions.get(entry).values()) {
        if (local.owner === entry) sections.push(renderEntry(local, resolve, tree, [], types));
      }
    }
    index.push([key, types]);
    const names = family.map((entry) => `[${escape(entry.name)}](${url(entry)})`).join(' · ');
    pages.set(key, frontmatter(`BioData: ${name}`, `BioData ${name.toLowerCase()} types and their JSON field definitions.`, verified, false, name)
      + `<nav aria-label="BioData"><a href="/biodata/">BioData overview</a></nav>\n\n${filter}\n\n${names}\n\n<div data-pagefind-ignore="all">\n\n${sections.join('\n\n')}\n\n</div>\n`);
  }
  if (families.size !== pages.size) throw new Error('A BioData family has no reference page');
  pages.set('index', frontmatter('BioData', 'Browse the BioData JSON schemas and TypeScript types used by BioMCP.', verified, true)
    + `BioData defines reusable types for biomedical data. BioMCP uses these types for records and values inside its JSON replies. The [BioMCP results guide](/results/) explains the reply envelope that carries those records, along with source information and any problems.\n\n`
    + `Use the [versioned JSON Schemas](${tree}/schemas) with a Draft 2020-12 validator to check a matching record or value. Each type links to its own schema. In TypeScript, use the [matching declarations](${tree}/bindings/typescript/index.d.ts) to type the data your code reads. For example, copy the declarations directory into your project, then import a type with ${code("import type { Gene } from './biodata-types'")} if you saved it as ${code('biodata-types')}.\n\n`
    + `${filter}\n\n<h2>Families</h2>\n\n${links.join('\n')}\n`);
  fs.mkdirSync(docs, { recursive: true });
  fs.mkdirSync(assets, { recursive: true });
  for (const file of fs.readdirSync(docs)) {
    if (file.endsWith('.md') && !pages.has(path.basename(file, '.md'))) fs.unlinkSync(path.join(docs, file));
  }
  for (const [key, page] of pages) fs.writeFileSync(path.join(docs, `${key}.md`), page);
  fs.writeFileSync(path.join(assets, 'index.json'), JSON.stringify(index));
  console.log(`BioData: ${entries.size} schemas, ${pages.size - 1} family pages and an overview`);
}

const { git, rev } = JSON.parse(cli('python3', ['-c',
  "import json, tomllib; print(json.dumps(tomllib.load(open('../Cargo.toml', 'rb'))['workspace']['dependencies']['biodata']))",
]));
if (!/^[a-f0-9]{40}$/.test(rev ?? '')) throw new Error('Cargo.toml must pin BioData to a full Git revision');

const checkout = fs.mkdtempSync(path.join(os.tmpdir(), 'biomcp-biodata-'));
try {
  cli('git', ['init', '--quiet'], checkout);
  cli('git', ['fetch', '--quiet', '--no-tags', '--depth=1', git, rev], checkout);
  if (cli('git', ['rev-parse', 'FETCH_HEAD'], checkout) !== rev) throw new Error('Fetched BioData revision differs from Cargo.toml');
  cli('git', ['checkout', '--quiet', '--detach', 'FETCH_HEAD'], checkout);
  const verified = cli('git', ['show', '-s', '--format=%cs', 'HEAD'], checkout);
  writeReference(loadSchemas(checkout), `${git.replace(/\.git$/, '')}/tree/${rev}`, verified);
} finally {
  fs.rmSync(checkout, { recursive: true, force: true });
}
