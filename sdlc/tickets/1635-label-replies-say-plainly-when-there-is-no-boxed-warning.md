# 1635 — Label replies say plainly when there is no boxed warning

Status: COMPLETE.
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

- Both replies carry the statement: "This label has a boxed warning section. Read it with …" or "This label (ZELBORAF, version 29) has no boxed warning section."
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

## Report

**What it does.** Two label replies carry a new optional field, `boxed_warning_notice`: the plain `label` reply, and a `--label-section boxed_warning` read that finds no text. In a reply with several sections, the `boxed_warning` part carries it. A read that returns the warning's text doesn't need it. The sentence comes from one new file, `openfda_label/boxed_warning.rs`, called once from `read.rs`.

Replies from the built program on 2026-12-22. The first four are live and the last is an invented recording. The first row's second sentence was added later and checked on its recorded reply:

| Label | Statement |
| --- | --- |
| `get drug vemurafenib label` | This label (ZELBORAF, version 29) has no boxed warning section. A few labels put the warning under another heading. |
| `get drug warfarin label` | This label has a boxed warning section. Read it with: get drug 8ad881e0-ca41-42ad-9d7d-eb85b3a30af0 label --source openfda-label --label-section boxed_warning |
| `get drug metformin label` (opens Glumetza) | This label has a boxed warning section. Read it with: get drug fb832474-88d9-4e29-95cd-fbc446944cc4 label --source openfda-label --label-section boxed_warning |
| Old format, no named sections (set 4c871c01-0564-411f-87e2-478aa42503cf) | This reply can't tell whether this label (sacubitril and valsartan, version 1) has a boxed warning: its text has no named sections. |
| Partly read | This reply can't tell whether this label (Synthetic label, version 2) has a boxed warning: part of the label could not be read. |

"No named sections" means the label has only product data, a package panel, indexing data or unclassified text. "Partly read" means BioMCP rejected any section's value. A label with no name is given by its set ID.

**1.0.x.** Only an optional field was added. `hint` is unchanged, `biomcp.drug-label/9` and `biomcp.drug-sections/6` keep their numbers, and the comparison with the old schema baseline passed before the baseline was cut again. A ticket that also changes a schema will conflict in `release/schema-baseline.*`: whoever lands second runs `make schema-baseline-recut`.

**Shared with 1638.** `find`, `find_all`, `absent_heading` and `section_names` each gained one line, `boxed_warning_notice: None,`, because Rust needs every field named where they build the reply. Nothing else in them changed.

**Red, then green.** On commit 92969cbc7, `quick cargo test -q -p biomcp --test cases -- boxed-warning` failed both cases, with `/result/boxed_warning_notice` missing. On cb6f93672, `label-boxed-warning.yaml` passes, as do the other drug, MCP matching, Markdown, field and schema cases, except three that failed on size (below).

**Checks.** On the final code, formatting, lint, the structure checks and the 304 `biomcp-types` tests pass through `quick`, and the baseline equals the checked-in schemas. The structure checks asked for the new field to be listed as BioMCP's own text in `content_types/wrappers.txt`, which it now is. The handoff job was cancelled on the PM's instruction before it finished, so the full case suite, the other library tests, the site build and ticket 1654's check have not run on this branch.

**Settled: three size limits raised.** The sentence took three replies over limits set before it existed, and nothing else in them can go under the 1.0.x rule. The PM decided to raise a limit only where the sentence is why the case fails, to the measured size rounded up to the next 40 bytes:

| Case | Old limit | Measured | New limit |
| --- | --- | --- | --- |
| `drug/label-no-boxed-warning.yaml` | 2520 | 2591 | 2600 |
| `drug/label-brand-prefix-many.yaml` | 4400 | 4504 | 4520 |
| `drug/label-section-elsewhere.yaml` | 4300 | 4426 | 4440 |

**Settled: a box filed under another section.** Some labels mention their own boxed warning but have no `boxed_warning` section. One is tacrolimus ointment, set 6b601eaf-4f3a-4a8b-8cd8-1000defa9822. In openFDA on 2026-12-22, of 24,768 prescription labels without the section, 24 say "see boxed warning" in a warnings, precautions or adverse reactions section, and 11 say "boxed warning" in an unnamed one; the two groups overlap. The PM decided that every label without the section says so and adds "A few labels put the warning under another heading." BioMCP does not search the label's text for the phrase, because it doesn't guess meaning from text. This replaces the shorter sentence in the decisions above.
