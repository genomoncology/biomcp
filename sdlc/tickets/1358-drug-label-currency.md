# 1358 — drug-label-currency

Status: COMPLETE.
Landed: 982457f651c9abf6518a10951fc71869d0556f29

Milestone: 10

## Outcome

BioMCP can say reliably whether a drug has a current label:

- `get drug Gavreto` and `get drug NDA213721` (label) find Gavreto's current label. Live openFDA gives all three Gavreto sets (16edd46e, 59984249, beb226ab) an empty openfda metadata block, so identity and currency come from DailyMed's list of current SPLs for the brand or application: DailyMed lists only 16edd46e. When openFDA holds an older version of that set than DailyMed (8 against 9), BioMCP serves it and names both versions. (Ruling 2026-12-02, PM, after review found the openFDA-metadata design cannot work on live data.)
- A label reached through free-text fallback or a set-ID read is marked not current only when DailyMed doesn't list that set as current; when DailyMed can't be checked, the reply says currency wasn't checked. A current set such as 16edd46e carries no warning. Examples are Exkivity, Truseltiq, Aliqopa and Pepaxto. It must not read like current prescribing information.
- Label history keeps the original submission's identity. The September 4, 2020 Gavreto original is ORIG 1, not SUPPL 1. Label history doesn't call a first-match date `complete` when an earlier approval is missing. Gavreto's medullary thyroid approval was December 1, 2020, but the history gave November 10, 2021 as `complete`.
- fda-withdrawn-approvals reads its page without the first read timing out. It lists the whole page when given no query, and its `valid_values` name only its own options.

## Why

The 1.0 persona review graded regulatory affairs B against an A- bar. The Sol MCP run missed 4 facts because it couldn't tell current labels from stale ones, and it used 65 calls. The CLI run scored only by leaving BioMCP for DailyMed. The wrong date marked `complete` is the riskiest correctness fault the run found.

## Proof

- Proof: regression witnesses on f7ac21c53, from the 1.0 qualification run (BioMCP-Eval branch ticket/0023-final-1-0-qualification-run; run record `sdlc/records/2026-12-02-final-1-0-run.md`; call logs at `records/<batch>/<case>/<arm>/1/1/record/calls-01-answer.jsonl` in the eval run data, call numbers 1-based) on candidate f7ac21c53:
  - q10-r1-sol-o-run ra-3 calls 20 and 33: Gavreto absent. Calls 56 and 62–64: search finds it.
  - Calls 46 and 51: an outdated Exkivity set is shown as plain text.
  - Calls 52 and 57: SUPPL 1, and a `complete` first match on the wrong date.
  - Calls 4 and 8–9: withdrawn-approvals refused, then timed out.
  - q10-r1-glm-o-run ra-3 call 12.
  - The saved sources are in BioMCP-Eval `cases/round-1/cases/ra-3/sources/`.
- Proof: outside-in CLI and typed-MCP cases for each of the four outcomes, replaying real saved openFDA and DailyMed replies, never hand-edited ones; one case proves a current set read carries no warning.
- Proof: focused checks and the landing gate through `pm job`.

## Starts from

- Starts from: the drug get label resolver for openFDA brand and application lookup, the free-text label fallback, the Drugs@FDA label-history submission mapping, and the fda-withdrawn-approvals adapter. These are faults 4 and 5 and findings N4 and N5 in the 0023 grades.

## Keeps

- Keeps: `absent` for brands with no current label. Keeps the set-ID reads.

## Defers

- Defers: the argument rules (1357).

## Changes

- Changes: the drug label resolver, label history, the fda-withdrawn-approvals adapter, and their cases.
