// The JSON Schema files the site serves at /schemas/NAME.json, as checked in with the program.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const SCHEMAS = fileURLToPath(new URL('../../../crates/biomcp-types/schemas', import.meta.url));
export const schemaFiles = () => fs.readdirSync(SCHEMAS).filter((f) => f.endsWith('.json')).sort();

// The schemas of whole replies: those whose own `schema` field holds one fixed name.
export function replySchemas() {
  return schemaFiles().flatMap((file) => {
    const schema = JSON.parse(fs.readFileSync(path.join(SCHEMAS, file), 'utf8'));
    const field = schema.properties?.schema;
    const def = field?.$ref ? schema.$defs?.[field.$ref.split('/').pop()] : field;
    const id = def?.const ?? (def?.enum?.length === 1 ? def.enum[0] : undefined);
    return id === undefined ? [] : [{ id, route: `/schemas/${file}`, schema }];
  }).sort((a, b) => a.id.localeCompare(b.id));
}
