# 1555 — Polish cell-line paging, trial/Europe PMC hints, and SKILL.md guidance from Round-2 evals

Status: COMPLETE.
Landed: 206cecb2cc628f8131f4de20777e77a5176ce36c

# Polish cell-line paging, trial/Europe PMC hints, and SKILL.md guidance from Round-2 evals

## Problem

Round-2 evaluations and a `skills/SKILL.md` audit identified several small, high-leverage agent UX and documentation gaps:

1. `get cell-line` caps `section_limit` at 25 (forcing extra paging errors on multi-section cell-line lookups) and `CellLineAllPaging` lacks a structured MCP `next` continuation.
2. Live Europe PMC timeouts emit a CLI-style `kind: "fresh"` (`--fresh`) `next` step that makes no sense on an already-live timeout; 0-hit `search trial --acronym` gives no hint to try `--query` / title matching; and `search trial` repeats per-trial `interventions omitted` notices even when `--fields` explicitly excludes `interventions`.
3. `skills/SKILL.md` omits several shipped 1.0 capabilities: `drug` in batch IDs (`SKILL.md:20`), `--biomarker` on `search diagnostic --source fda-cdx` (`SKILL.md:34`), what `approvals` returns (supplement numbers, approval dates, classes, letter/label URLs, `--document-id` for postmarketing commitments, `SKILL.md:37`), `search drug TEXT --source openfda-label` label-text fallback (`SKILL.md:41`), LitSense plain-phrase matching vs PubMed + `article references --source europepmc|icite|pubmed`, and a short `search variant --gene G --coding C` example.

## Goal

1. Raise `get cell-line` `section_limit` max from 25 to 100 and emit a clean structured `next` step on `CellLineAllPaging`.
2. Remove the pointless `kind: "fresh"` `next` step on live Europe PMC timeouts, add a concise 0-hit `search trial --acronym` guidance hint suggesting `--query`, and suppress per-trial `interventions omitted` notices when `--fields` excludes `interventions`.
3. Update `skills/SKILL.md` (and `help get cell-line` / `help search article` where helpful) with the missing shipped 1.0 guidance, keeping `skills/SKILL.md` compact.
4. Cover each behavior change with focused outside-in tests and confirm zero unintended schema regressions.
