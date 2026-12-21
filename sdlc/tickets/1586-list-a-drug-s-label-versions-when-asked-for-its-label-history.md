# 1586 — List a drug's label versions when asked for its label history

Status: COMPLETE.
Landed: 15b7ddeb7f7d7fffd12a691012a083d14f1f6ea0

## Outcome

`get drug NAME label-history` with nothing else answers: it lists the drug's label versions with their dates, so an agent can see when a label changed before searching inside it.

## Why

This is the refusal agents hit most often and the one our fixes have helped least. Over saved agent runs, refusals of `label-history` or label calls for a missing `--find` or `--label-section` fell only from 1.36 to 1.11 per 100 BioMCP calls after tickets 1149, 1357, 1368, 1388 and 1434. On aa6b60a6f `get drug Aimovig label-history` still exits 2 with "label-history needs --find TEXT and a supported --label-section". Agents on three model families ask for the history first and the wording second.

## Starts from

- `crates/biomcp-types/src/drug/query_validation.rs` and the label-history reader.

## Decisions

- PM decision 2026-12-18: with neither option, return the label versions newest first: date, supplement or version, what FDA or DailyMed says changed when it is stated, and document ID. Do not open label PDFs for this. Use the records already read for `approvals` and DailyMed history.
- With only `--find`, search every supported section. With only `--label-section`, list versions and say that `--find` searches the wording. Keep the limits on PDFs opened per call, and say when they cut the search short.
- `next` offers one worked search inside a section.

## Keeps

- Calls that give both options, and their replies.

## Proof

- Cases for neither option, each one alone, both, a drug with no history, and the same over typed and compact MCP.

## Defers

- A full text comparison between versions.
