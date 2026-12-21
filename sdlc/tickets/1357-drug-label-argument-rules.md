# 1357 — drug-label-argument-rules

Status: COMPLETE.
Landed: 2ece4284dd98ffa6fe44bb5c94cfaf81599f6096

Milestone: 10

## Outcome

An agent's ordinary drug label and label-history calls work the first time, or are refused with a reply that names the exact fix:

- label and label-history accept the same section names and aliases (`warnings_and_precautions`, `"1"`, `boxed_warning` and so on);
- `find` without `label_section` searches all sections, or the refusal suggests the section that actually contains the term;
- label-history accepts `section_limit` and `decision_from`/`decision_to`, or maps each to its real meaning with a runnable `next`; a refusal names the option the caller gave, not a different one;
- `decision_from` accepts the precisions its help text names, including a bare year;
- a paged label-history reply states what versions it covered and never phrases a page-local result as a whole-history answer;
- label-history can bound the boxed warning in the 2018 Olumiant original label (NDA207924 ORIG 1).

## Why

The 1.0 persona review graded pharmacovigilance B+ against an A- bar. The answers were correct, but these refusals and page-local answers wasted the most calls of any persona. The worst runs were:

- pv-3b with bash and MCP: 7 of 27 calls rejected;
- GLM pv-2: hit its $1 cap at 2.5M tokens without an answer, after a page-local reply (call 39) dated the Xeljanz MACE text to 2025 instead of 2021.

## Proof

- Proof: regression witnesses on f7ac21c53, from the 1.0 qualification run (BioMCP-Eval branch ticket/0023-final-1-0-qualification-run; run record `sdlc/records/2026-12-02-final-1-0-run.md`; call logs at `records/<batch>/<case>/<arm>/1/1/record/calls-01-answer.jsonl` in the eval run data, call numbers 1-based) on candidate f7ac21c53:
  - `find` without a section: q10-r1-sol-o-run pv-3b calls 3–5, msl-3 call 5; q10-modes-sol-m-run tb-2b calls 16 and 20.
  - `section_limit` on label-history: q10-r1-sol-o-run pv-2 calls 8–10, tb-2b 27–28; q10-r1-sol-l-run pv-2 calls 15–17, where the reply names `--section-limit` for a `--limit` request.
  - `decision_*` filters: q10-modes-sol-m-run pv-3b calls 12–15.
  - section names: q10-modes-sol-m-run pv-3b call 16; q10-modes-sol-c-run pv-3b 14–15; q10-r1-sol-o-run ra-3 call 35.
  - paging: q10-r1-glm-o-run pv-2 calls 37 and 39.
  - Olumiant ORIG 1 `section-not-bounded`: q10-r1-sol-l-run pv-2 call 17.
- Proof: outside-in CLI and typed-MCP cases for each refusal, now either accepted or carrying a runnable `next`.
- Proof: focused checks and the landing gate through `pm job`.

## Starts from

- Starts from: the drug label and label-history routes, their argument validation and section-alias table, and the label-history pager. The reviewer's notes are in the 0023 grades (findings N1 and N2, and faults 2, 3 and 7).

## Keeps

- Keeps: correct label-history first-match dates where they are right today; the catalog ceiling from 1356.

## Defers

- Defers: label currency and Gavreto resolution (1358).

## Changes

- Changes: the drug label and label-history routes, help text and cases.
