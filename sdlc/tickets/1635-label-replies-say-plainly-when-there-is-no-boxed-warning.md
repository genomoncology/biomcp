# 1635 — Label replies say plainly when there is no boxed warning

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Worth: B, because the newcomer had to work out from a missing entry that a label has no boxed warning.
Reported by: [the newcomer test of the released 1.0.0](../records/2026-12-21-newcomer-test-of-1-0-0.md), task 4 and change 5.
Found in: 1.0.0.
Files: crates/biomcp-query/src/drug/openfda_label.rs, crates/biomcp-query/src/drug/openfda_label/section.rs, crates/biomcp-query/src/drug/openfda_label/read.rs, crates/biomcp-query/src/drug/openfda_label/untagged.rs, tests/cases/drug/label-no-boxed-warning.yaml, release/notes.md
After: 1638
Depends on: 1638

## Outcome

A drug label reply says in one plain sentence whether the label it read has a boxed warning.

## Evidence

Released 1.0.0, 2026-12-21:

- `biomcp get drug vemurafenib label` says nothing about a boxed warning. A reader must notice that `boxed_warning` is missing from the list of sections.
- With `--label-section boxed_warning` it does say so, but in a field called `hint` and in internal words: "has no boxed_warning section; sections lists the sections it has".
- Warfarin and metformin only list `boxed_warning` among their other sections.

## Decisions (PM, 2026-12-21)

- Both replies carry the statement: "This label has a boxed warning. Read it with …" or "This label (ZELBORAF, version 29) has no boxed warning section."
- Speak only about the label that was read. Never say the drug has no boxed warning: its other labels may differ.
- If the label couldn't be read in full, or is in the old format without named sections, say the reply can't tell.
- **Only add.** Any new field is optional, and `hint` stays in every reply that has it today, because [a 1.0.x release breaks nothing](../decisions/does-biomcp-keep-old-names-and-formats-working.md). The reply schema's major number doesn't change.

## Starts from

The drug label code in `crates/biomcp-query/src/drug/` (search for "pass sections as label_section") and the label cases under `tests/cases/drug/`.

## Keeps

Label choice and ranking, `status`, section names and the text of each section.

## Proof

- Recorded cases for the plain `label` reply: vemurafenib says none; warfarin and metformin say there is one and give the command. All fail today.
- An old-format label and a partly read label say the reply can't tell.
