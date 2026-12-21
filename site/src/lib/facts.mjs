// One home per fact: src/data/site.json. Pages read facts through <Fact k="..."/>.
import site from '../data/site.json' with { type: 'json' };

import reference from '../data/reference.json' with { type: 'json' };

export function fact(key) {
  if (key === 'entity_names') return reference.entity_names.map((name) => '`' + name + '`').join(', ');
  const v = key.split('.').reduce((o, k) => (o == null ? o : o[k]), site);
  if (v === undefined) throw new Error(`unknown fact: ${key}`);
  return String(v);
}
