# 1507 — An ambiguous drug label subsection is partial and lists every heading in BioData

Status: COMPLETE.
Landed: ab03ac9cbe12158b8ee51617d98901bcece80aee

## Outcome

When a drug label subsection request matches more than one heading, the reply is `partial`. Every matching heading is in the BioData `outline.sections`, and the hint is a fixed BioMCP sentence pointing to them. No publisher heading is quoted inside BioMCP's own prose.

## Why

The 1.0 adversarial review (2026-12-12, finding R5): today the reply says `complete` with an empty label and quotes two headings in the hint (`crates/biomcp-query/src/drug/openfda_label/section.rs:95-101,128-145`), while the adapter already returns every match as `biodata::DrugLabelHeading` (`crates/biomcp-adapters/src/openfda_label/page.rs:110-121`). Ambiguity is `partial` and names every candidate elsewhere. It rides the 1.0 baseline cut (1495).

## Starts from

The files above and `tests/cases/drug/label-subsections.yaml`; the `DrugLabel.hint` and `DrugLabelPart.hint` lines in `wrappers.txt` (reword to match).

## Keeps

Unambiguous label reads unchanged.

## Proof

The changed case; the drug cases; schemas with no drift; the fast check.

## Report

- `crates/biomcp-query/src/drug/openfda_label/section.rs`: an ambiguous subsection now puts every matching `biodata::DrugLabelHeading` (its heading text, in label order) in `outline.sections`, sets the fixed hint `AMBIGUOUS`, and settles the reply as the label-name and CIViC ambiguity does: `partial` when otherwise complete, with an `incomplete` entry at `/result/sections` for `openfda-label`. The old hint that quoted two publisher headings is gone. Schemas are unchanged.
- `tests/cases/drug/label-subsections.yaml`: the ambiguous step now expects `partial`, both headings in `sections`, the fixed hint and the `incomplete` entry. It moved to the last step so the main-versus-tip comparison runs every unambiguous step before it.
- `wrappers.txt`: the `DrugLabel.hint` and `DrugLabelPart.hint` reasons now say the ambiguous hint is a fixed sentence that quotes no heading.
- Not done: no next step per matching heading (other ambiguous lookups offer one). The hint says how to read one by number instead.
- Comparison (the first combined job): this checkout was built with main's `section.rs`, the only Rust file that differs from main, and every drug case ran with that binary and with the tip's. 269 of 270 label case steps gave byte-identical CLI and MCP replies. The only one that differed was the ambiguous step.
