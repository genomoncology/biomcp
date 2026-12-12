# 1507 — An ambiguous drug label subsection is partial and lists every heading in BioData

Status: OPEN.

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
