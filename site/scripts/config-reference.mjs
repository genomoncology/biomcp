// The released binary deserializes config.json into these Rust structs. Its schema
// command exposes reply schemas only, so read the file contract from the decoder.
import fs from 'node:fs';

const configSource = '../crates/biomcp/src/config/file.rs';

function fields(source, name) {
  const body = source.match(new RegExp(`struct ${name} \\{\\n([\\s\\S]+?)^\\}`, 'm'))?.[1];
  if (!body) throw new Error(`configuration: missing ${name} in ${configSource}`);
  return body.trim().split('\n').map((line) => {
    const field = line.trim().match(/^(?:pub\(super\) )?(\w+): (.+),$/);
    if (!field) throw new Error(`configuration: cannot parse ${name} field ${line.trim()}`);
    const [, key, type] = field;
    return [key, type.replace(/^Option<(.+)>$/, '$1')];
  });
}

const valueType = (name, type) => {
  if (name === 'drug_approvals_limit' || name === 'drug_batch_bytes' || name === 'drug_label_bytes' || name === 'trial_batch_bytes') return 'positive integer';
  if (type === 'bool') return 'boolean';
  if (/^(String|PathBuf)$/.test(type)) return 'string';
  if (/^(?:u\d+|usize)$/.test(type)) return 'nonnegative integer';
  if (/^std::num::NonZero/.test(type)) return 'positive integer';
  if (type === 'Vec<String>') return 'array of strings';
  if (type.startsWith('BTreeMap<')) return 'object';
  const choices = {
    'crate::grammar::Format': '`"json"`, `"md"`',
    'crate::command::DeclaredUse': '`"restricted"`, `"commercial"`, `"academic"`',
    ToolMode: '`"single"`, `"typed"`',
    McpCatalog: '`"full"`, `"compact"`',
    ReplyForm: '`"once"`, `"both"`, `"structured-only"`, `"text-only"`',
  };
  if (!choices[type]) throw new Error(`configuration: unknown value type ${type}`);
  return choices[type];
};

// Read the checked-in numeric defaults from the Rust declarations that apply
// them. Limit this reader to integer arithmetic and familiar wrappers.
function rustDefault(reference) {
  const [file, symbol] = reference.split('#');
  const source = fs.readFileSync(`../crates/${file}`, 'utf8');
  const initializer = source.match(new RegExp(`^\\s*(?:(?:pub(?:\\(crate\\))? )?const )?${symbol}\\s*[:=]\\s*(?:[^=;\\n]+ = )?([^;,\\n]+)`, 'm'))?.[1].trim();
  if (initializer === 'true' || initializer === 'false') return initializer;
  const value = initializer?.replace(/^(?:Duration::from_secs|NonZeroU32::new)\((\d+)\)(?:\.unwrap\(\))?$/, '$1');
  if (!value || !/^\d[\d_]*(?: \* \d[\d_]*)*$/.test(value)) {
    throw new Error(`configuration: cannot read default ${reference}`);
  }
  return String(value.split(' * ').reduce((result, factor) => result * Number(factor.replaceAll('_', '')), 1));
}

const jsonCode = (value) => '`' + JSON.stringify(value).replaceAll('|', '\\|') + '`';

export function configRows(notes, defaults, validate) {
  const source = fs.readFileSync(configSource, 'utf8');
  const settings = fields(source, 'ConfigFile').flatMap(([key, type]) =>
    type === 'Http' ? fields(source, type).map(([child, kind]) => [`${key}.${child}`, kind]) : [[key, type]]);
  const names = new Set(settings.map(([name]) => name));
  for (const name of new Set([...Object.keys(notes), ...Object.keys(defaults)])) {
    if (!names.has(name)) throw new Error(`configuration: notes for unknown setting ${name}`);
  }
  return settings.sort(([a], [b]) => a.localeCompare(b)).map(([name, type]) => {
    const info = defaults[name];
    if (!notes[name] || !info || info.example === undefined || (info.default === undefined && !info.from)) {
      throw new Error(`configuration: setting ${name} needs a description, default and example`);
    }
    const example = name.split('.').reduceRight((value, key) => ({ [key]: value }), info.example);
    validate(name, example);
    const base = info.from ? rustDefault(info.from) : Array.isArray(info.default) ? jsonCode(info.default) : String(info.default);
    const defaultValue = info.mcp
      ? `${base} on CLI, ${rustDefault(info.mcp)} on MCP`
      : info.alternate
        ? `${base} with output schemas enabled, ${rustDefault(info.alternate)} otherwise`
        : base;
    return `| \`${name}\` | ${valueType(name, type)} | ${defaultValue} | ${jsonCode(example)} | ${notes[name]} |`;
  });
}
