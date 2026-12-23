# 1660 — The boxed warning sentence says when other labels were not checked

Status: OPEN.

Worth: A, because a clinician who asks for a drug's label can be told it has no boxed warning section and stop there, while most labels for that drug have one.

Reported by: the adversarial review of 1.0.1 on December 22, 2026, finding 1. Confirmed the same day: `biomcp get drug flecainide label` reads set ee9595d5-08a1-4529-9215-ddc3c7f929c4, which prints its mortality warning under WARNINGS. 30 of openFDA's 35 flecainide labels have a `boxed_warning` section, and so do 28 of 51 for amiodarone. Ketorolac opens an eye drop's label; 82 of the first 100 ketorolac labels have the section.

Files: `crates/biomcp-query/src/drug/openfda_label/boxed_warning.rs`, `crates/biomcp-query/src/drug/label_elsewhere.rs`, `tests/cases/drug/`, `tests/replies/drug/`, `release/notes.md`, `CHANGELOG.md`

Small fix, for 1.0.1.

## Outcome

When the label a name opened has no boxed warning section, the sentence in `boxed_warning_notice` no longer reads as an answer about the drug. It says how many other labels under that name were not checked and gives the command that checks them.

PM decision, December 22, 2026: the texts are these.

- Opened by a name with other labels, no section asked: `This label (Flecainide Acetate, version 11) has no boxed warning section, but it may print the warning under another heading, such as Warnings. BioMCP did not check the 24 other labels under this name. Check them with: get drug flecainide label --label-section boxed_warning`. The number is the one BioMCP already holds from the name lookup. For one other label, say `the 1 other label` and `Check it with`.
- Opened by a name with no other label, by set ID, or in a `--label-section boxed_warning` read: `This label (ZELBORAF, version 29) has no boxed warning section, but it may print the warning under another heading, such as Warnings.` The section read already says in `hint` and `next` what the other labels carry, or that it could not check them.
- The sentences for a label that has the section, and for one BioMCP can't tell about, get no change when the label was opened by set ID or has no other label under its name. When BioMCP can't tell and there are other labels under the name, add the same two closing sentences.

## Starts from

`boxed_warning::state` writes the sentence for the label that was read. By then the query may hold the set ID, not the name. `label_elsewhere::settle` runs after the read of a label chosen by name, and has both the name asked and the candidates.

## Keeps

No new request to any source, no new or renamed JSON field, no schema change, and no change to `hint`, `next`, `status` or which label is opened.

## Proof

- A new case replays live flecainide replies recorded on the day: `get drug flecainide label` gives the new text, and running the command it names answers with the labels that carry the section. It fails on main.
- The command in the sentence runs as printed for a name of more than one word, such as `insulin glargine` or a combination, in a shell and through the `biomcp` MCP tool's argument list.
- `drug/label-boxed-warning`, `drug/label-no-boxed-warning` and every other case holding the old sentence expect the new one.
- `make handoff-check` passes.

## Defers

Which label a generic name opens, and finding a warning printed under another heading, stay as they are.
