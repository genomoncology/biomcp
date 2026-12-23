import { defineEcConfig } from '@astrojs/starlight/expressive-code';
import { select } from '@expressive-code/core/hast';
import { codeThemes } from './src/lib/code-themes.mjs';
import { wholeWordsInLine } from './src/lib/whole-words.mjs';

export default defineEcConfig({
  themes: codeThemes(),
  useStarlightUiThemeColors: true,
  // The site check measures every token's contrast, so no color is adjusted here.
  minSyntaxHighlightingColorContrast: 0,
  // No page marks lines as added, removed or highlighted. Those marks bring colors that no theme sets.
  textMarkers: false,
  // Starlight's own choices for the parts of a code block, in the theme's tokens.
  customizeTheme: (theme) => {
    Object.assign(theme.styleOverrides.frames, {
      editorBackground: 'var(--card)',
      terminalBackground: 'var(--card)',
      editorActiveTabBackground: 'var(--card)',
      editorTabBorderRadius: 'var(--radius-code)',
      inlineButtonBorder: 'var(--line-strong)',
      inlineButtonBorderOpacity: '1',
      tooltipSuccessBackground: 'var(--ok-ink)',
      tooltipSuccessForeground: 'var(--bg)',
    });
  },
  styleOverrides: { borderRadius: 'var(--radius-code)', focusBorder: 'var(--accent)' },
  plugins: [{
    name: 'Whole words',
    hooks: {
      postprocessRenderedLine: ({ renderData }) => {
        const code = select('.code', renderData.lineAst);
        if (code) code.children = wholeWordsInLine(code.children);
      },
    },
  }],
});
