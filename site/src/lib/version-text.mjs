// Finds a BioMCP version in text that should call the product by its name alone. A note that something
// needs a newer version, "BioMCP 1.2 or later", passes.
import product from '../../product.config.mjs';
import site from '../data/site.json' with { type: 'json' };

const NOTE = '(?! or (?:later|newer))';
const bare = (version) => new RegExp(`(?<![\\w.])${version.replaceAll('.', '\\.')}(?!\\w|\\.\\d)${NOTE}`);
const named = new RegExp(`\\b${product.name}(?:['’]s)? (?:version )?v?\\d+\\.\\d+(?:\\.\\d+)?(?![.\\d]*\\d)${NOTE}`);

// "BioMCP 1.0", or undefined.
export const namedVersionIn = (text) => String(text ?? '').match(named)?.[0];
// The same, or the current version's number by itself. Not for text that quotes a source's own 1.0.0.
export const versionIn = (text, version = site.version) => namedVersionIn(text) ?? String(text ?? '').match(bare(version))?.[0];
