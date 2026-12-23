# 1660 — The boxed warning sentence says when other labels were not checked

Status: COMPLETE. Landed by hand at ce5802b86.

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

## Where this stands

- **What changes:** the sentence in `boxed_warning_notice` has the new texts, and a label opened by name says how many other labels were not checked and how to check them.
- **What gets deleted:** the old closing sentence, "A few labels put the warning under another heading."
- **What proves it:** the new case `drug/label-others-unchecked`, which replays live flecainide replies, and live runs of the built program.

Done. The report has the details and what was not run.

## Report

**Where the sentence is written.** `boxed_warning::others_unchecked` adds the closing sentences after the whole read has finished, not in `label_elsewhere::settle`. Settle can hold a name other than the one typed: Tambocor has no label of its own and opens flecainide acetate's, and there the command would have named flecainide acetate. The finished reply holds the name typed and the same total. This needed three files the ticket doesn't list: one line each in `drug.rs` and `openfda_label.rs`, and `run.rs`, which calls it for one section and for several.

**The two replies agree.** Live on December 22, 2026:

| Name | Other labels not checked, in the sentence | Labels under the name, in the section read's `hint` |
| --- | --- | --- |
| flecainide | 24 | 20 of the 25 carry the section |
| ketorolac | 144 | 116 of the 145 |
| amiodarone | 48 | 28 of the 49 |

Vemurafenib has one label and gets no closing sentences. Warfarin's label has the section, and its sentence is unchanged.

**No sentence without a number.** A label name lookup reads every page or fails, and a failed one opens no label, so a cut-short count can't reach the sentence. No text was added for it.

**Every place that held or tested the old sentence:** `boxed_warning.rs`, the cases `label-boxed-warning` and `label-no-boxed-warning`, `release/notes.md`, and `CHANGELOG.md`, which described it. No recorded help example, site example or docs page quotes it.

**Forms tested in the cases:** a generic name; a name of two words, on the command line and through MCP; a brand that opened another name's label (Tambocor); a brand prefix (Sudafed, 16 others); a set ID; a read of the section itself; and an invented label BioMCP can't tell about, with one other label.

**Three size limits raised.** The new text is longer than the old one, and took three replies over their limits. Each limit went to the measured size rounded up to the next 40 bytes, the rule settled in ticket 1635. The reviewer should confirm this.

| Case | Old limit | Measured | New limit |
| --- | --- | --- | --- |
| `drug/label-no-boxed-warning` | 2600 | 2609 | 2640 |
| `drug/label-brand-prefix-many` | 4520 | 4522 | 4560 |
| `drug/label-section-elsewhere` | 4440 | 4444 | 4480 |

**Red, then green.** With main's code and the new expectations, the cases under `drug/label-` gave 117 passed and 4 failed: the new case, `label-boxed-warning`, `label-no-boxed-warning` and `label-brand-prefix-many`, each on `boxed_warning_notice`. With the change, all 324 cases under `drug/` pass, and so does the whole case suite (2,158 passed, 2 left out by default).

**The printed commands were run as printed** in a shell on live data, for `"flecainide acetate"`, `"insulin glargine"`, `"lidocaine and prilocaine"`, Tambocor and Sudafed. Each answered, and its count matched the sentence: 34 others of 35, 11 of 12, 17 of 18, 34 of 35 and 16 of 17.

**Other checks that pass, through `quick`:** lint, the ratchets, `make site-build`, `scripts/check_docs.py`, the help examples, and the query and types tests. The schema check reports no changed schema inputs.

**Not run.** `make handoff-check`, on the PM's instruction. `make docs-check` stops at its first step under `quick`, which has no Git history to compare help routes with. Its reference tests, help examples and README cases passed when run on their own or in the case suite; its release script tests did not run.

**Added by the PM after the handoff, December 22, 2026.** The practice release failed to build on Windows: `usize: From<i32>` in `terminal_width` (`crates/biomcp/src/command/encoding.rs`), because the width used where the terminal can't be asked had no stated type. It came with the plain-text help, and only a Windows build shows it. It is now `0_u16`. The change list no longer says that abstracts have no backslashes, because `get article 30651100 --format md` shows `HLA-B\*57:01`. One planning page links to a skill page that still exists.
