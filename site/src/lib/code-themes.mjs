// The colors of code samples, from the theme's tokens. The build writes them into each page.
import { SCHEMES, readTheme } from './theme.mjs';

// The last matching line wins.
const SCOPES = {
  '--code-key': ['keyword', 'storage', 'support.type.property-name'],
  '--code-string': ['string', 'markup.inline.raw'],
  '--code-word': ['string.unquoted'],
  '--code-name': ['entity.name', 'support.function', 'constant.other.option', 'variable', 'markup.heading'],
  '--code-number': ['constant.numeric', 'constant.language', 'constant.character'],
  '--code-ink': ['punctuation.definition.string'],
  '--muted': ['comment', 'comment punctuation'],
};

export function codeThemes(theme = readTheme()) {
  return SCHEMES.toReversed().map((scheme) => ({
    name: `${theme.name}-${scheme}`,
    type: scheme,
    colors: { 'editor.background': theme.value('--card', scheme), 'editor.foreground': theme.value('--code-ink', scheme) },
    tokenColors: Object.entries(SCOPES).map(([token, scope]) => ({ scope, settings: { foreground: theme.value(token, scheme) } })),
  }));
}
