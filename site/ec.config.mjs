import { defineEcConfig } from '@astrojs/starlight/expressive-code';
import { select } from '@expressive-code/core/hast';
import { wholeWordsInLine } from './src/lib/whole-words.mjs';

export default defineEcConfig({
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
