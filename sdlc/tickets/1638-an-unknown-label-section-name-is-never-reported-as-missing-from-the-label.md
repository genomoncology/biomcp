# 1638 — An unknown label section name is never reported as missing from the label

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Worth: A, because the reply says a label has no indications when it has them.
Reported by: The test runs Ian commissioned, sent on December 21, 2026, and checked again on the released 1.0.0.
Found in: 1.0.0.
Files: crates/biomcp-query/src/drug/openfda_label/section.rs, crates/biomcp-query/src/drug/ema_label/answers.rs, crates/biomcp-types/src/drug/mod.rs, crates/biomcp-types/src/drug/history.rs, crates/biomcp/src/grammar/sections.rs, crates/biomcp-types/src/response/error/messages.rs, crates/biomcp-types/schemas/error.json, tests/cases/drug/label-section-absent.yaml, tests/cases/drug/label-section-unknown.yaml, tests/cases/drug/several-sections-by-name.yaml, release/notes.md

1635 changes the same code and comes after this.

## Outcome

Asking a drug label for a section by a name BioMCP doesn't know never gets a `complete` reply saying the label has no such section.

## Evidence

Released 1.0.0 (commit e543b6b78), 2026-12-21. The code is the same on main bc81c1987.

`biomcp get drug sotorasib label --label-section indications` exits 0 with `status` `complete`, `label.state` `empty` and this `hint`: "LUMAKRAS's label (set c80a362c-…, version 20) has no indications section". The label does have its indications, under `indications_and_usage`, and the same reply lists that name further down. An agent can report that the label states no indication.

`--label-section zzz` gives the same reply, and so does `get drug Keytruda label --source ema --label-section zzz`.

Ticket 1149 set the rule for section numbers: "Never report `complete` for a section the request named but the reader could not interpret." Names don't follow it.

## Cause

`section_names`, `find` and `absent_heading` in `crates/biomcp-query/src/drug/openfda_label/section.rs` treat a name that `openfda_label_field` (`crates/biomcp-types/src/drug/mod.rs`) can't resolve like a known section this label lacks. The grammar already knows better: `heading` in `crates/biomcp/src/grammar/sections.rs` resolves a word that begins exactly one section name, but only for a section typed after the drug name.

The same cause is in `crates/biomcp-query/src/drug/ema_label/answers.rs` ("has no {asked} section"). Check `--find` with an unknown section, `label-history`, and several names separated by commas.

## Decisions (PM, 2026-12-21)

- A word that begins exactly one known section name, by the rule `heading` already uses, reads that section, and the reply says which section was read. `indications` reads `indications_and_usage`.
- A request for one section by any other name, one that is not a known section, printed name or number and that the label itself doesn't list, is refused with `usage.arguments` and exit code 2. The message repeats the name. `next` is the plain `label` read, which lists this label's sections.
- **A comma-separated list is never refused because of an unknown name in it.** 1.0.0 returns the text of the known sections, and [a 1.0.x release breaks nothing](../decisions/does-biomcp-keep-old-names-and-formats-working.md). Return the known sections as today, report each unknown name in `problems`, and mark the reply `partial`, with exit code 0. The unknown name's entry keeps its place in `parts`, so the others don't move, but is not `complete`. If every name in the list is unknown, refuse it like a single one.
- This replaces the part of ticket 1058 that answers "a section name openFDA does not use" as an absent section.

## Keeps

A known section the label really lacks still says so and points to other labels that have it (1058, 1414, 1578). Numbers and `warnings_and_precautions` still work.

## Proof

- Replay cases for the CLI and typed MCP: `indications` returns the text of `indications_and_usage`; `zzz` alone is refused and named; the EMA label refuses `zzz`. All fail today.
- `boxed_warning,not_a_heading,adverse_reactions` in `several-sections-by-name.yaml` still returns the text of both known sections in the same places. It is now `partial` and names `not_a_heading` in `problems`.
- `boxed_warning` on a label without one still answers as it does now.
