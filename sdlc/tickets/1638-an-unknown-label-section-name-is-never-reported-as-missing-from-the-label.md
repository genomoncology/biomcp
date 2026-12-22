# 1638 — An unknown label section name is never reported as missing from the label

Status: COMPLETE.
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

## Report

**What changed.** The check that runs before any source is read now refuses a label read when every section name in it is unknown, so the command line, typed MCP and a call for several drugs all answer alike. It lives in `crates/biomcp-query/src/drug/section_name.rs`. The rule for a word that begins one section name moved from the grammar into `openfda_label_field`, so label reads, `--find`, the pointer to other labels and `label-history` all share it.

**Replies**, run live on 2026-12-22 (the refusals name no source, because they come before one is read):

| Call | Status | Exit | What it says |
| --- | --- | --- | --- |
| `sotorasib`, `indications` | `complete` | 0 | The text of `indications_and_usage`. `hint`: "indications begins one section name; this reply reads openFDA's indications_and_usage field" |
| `sotorasib`, `zzz` | `usage` | 2 | "Unknown label section: zzz. The call in next lists the sections this label has." `next` is `get drug sotorasib label --source openfda-label` |
| `boxed_warning,not_a_heading,adverse_reactions` | `partial` | 0 | The text of both known sections, in the first and third places. The second part is `partial`, its `problems` holds `label_section: not_a_heading` with `value.unknown`, and its `hint` says "not_a_heading is not a section name BioMCP knows; sections lists the sections this label has, …" |
| `sotorasib`, `zzz,not_a_heading` | `usage` | 2 | "Unknown label section: zzz, not_a_heading. The call in next lists the sections this label has." |
| `sotorasib`, `boxed_warning` | `complete` | 0 | As in 1.0.0: "LUMAKRAS's label (set c80a362c-7ac3-4894-a076-0691e68ef8c1, version 20) has no boxed_warning section; sections lists the sections it has, …" |
| `Keytruda --source ema`, `zzz` | `usage` | 2 | "Not a section name European labels use: zzz. The call in next lists the sections this label has." `next` is `get drug Keytruda label --source ema` |

The list was run live on `warfarin`, whose own name lookup already makes every part `partial`. In the replay case, whose lookup is certain, the known parts stay `complete`.

**The places the ticket said to check.** `--find` with an unknown section is refused the same way. `label-history` already refused an unknown name; it now also takes `indications`. A subsection such as `adverse_reactions:Postmarketing Experience` with `--find` was also reported as missing, because `--find` searches whole sections. It is now refused by name.

**European labels.** The PM ruled on December 22, 2026: with `--source ema`, a name only US labels use, such as `indications_and_usage`, is refused when asked for alone, and the message says European labels don't use it. A European section the label lacks still says so.

**Two existing cases expected the old answer and changed:** `4.10` in `ema-label.yaml`, a number no European label uses, and `warnings_precautions` in `label-printed-names.yaml`. The European "section not found" step now asks for section 12, which is real and which that label lacks.

**1.0.x.** No command, option, listed value or JSON field was removed or renamed, and no schema number or cache version was raised. The unknown part of a list keeps `label.state` `empty`, as in 1.0.0. The error schema's message pattern gained two sentences and still accepts every published one. `release/schema-reviews.json` holds that change for the merge, and the schema baseline is left as it is on main: the PM cuts it once for the merged tickets. Until then `make changed-schema-release-check` fails on this branch and asks for that cut. Tickets 1634 and 1639 change the same pattern, so the merge regenerates `error.json` and rewrites the `from` and `to` of this entry.

**Changed in review.** A word that begins a section this label lacks now names that section. `sotorasib` with `patient` said "has no patient section", though the label has `information_for_patients`. It now says "has no patient_medication_information section, the one section name patient begins". A step in `label-section-unknown.yaml` covers it.

**Red, then green.** On 902857256 plus the new case, `quick` with `BIOMCP_CASE_FILTERS=drug/label-section-unknown` failed: `/result/hint` was "AIMOVIG's label (set b998ed05-…, version 25) has no indications section; …". On the final code, the cases under `drug/label`, `drug/ema-label`, `drug/several-sections`, `drug/get-refusals`, `drug/incompatible`, `drug/retry-label` and `local/refusals` pass, with the types, query and adapters tests, lint across the workspace, and the ratchets.

**Not run.** No full handoff check finished: the PM stopped those per ticket on December 22, 2026, and runs one on the merged tickets. That run also makes the comparison with 1.0.0 from ticket 1654.
