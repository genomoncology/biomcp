// The Markdown form of this site's own components, for the Markdown twins and llms-full.txt.
// scripts/pages.mjs renders the shared components; a component missing from both fails the build.
import { fact } from './facts.mjs';
import { envelopeMarkdown } from './envelope.mjs';
import { sourceTableMarkdown } from './sources.mjs';
import { keyTableMarkdown } from './keys.mjs';
import questions from '../data/homepage-questions.json' with { type: 'json' };

export default {
  Address: (a) => '```text\n' + a.url + '\n```',
  PatientNotice: () => '**Never include patient names, record numbers or other identifying details.** Your search words go to the public sources.',
  InstallLine: (a) => '```sh\n' + fact(a.k ?? 'install.script') + '\n```',
  EnvelopeTable: (a) => envelopeMarkdown(a.field),
  SourceTable: (a) => sourceTableMarkdown(a.field, a.group),
  KeyTable: () => keyTableMarkdown(),
  Questions: () => questions.map((q) => [
    `### ${q.work}: "${q.question}"`,
    q.steps.map((step, i) => `${i + 1}. ${step}`).join('\n'),
    '```sh\n' + q.commands.join('\n') + '\n```',
  ].join('\n\n')).join('\n\n'),
};
