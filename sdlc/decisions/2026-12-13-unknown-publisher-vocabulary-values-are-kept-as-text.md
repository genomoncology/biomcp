# Unknown publisher vocabulary values are kept as text

Date: 2026-12-13. Decided by: Ian, on the PM's recommendation, relayed by Jarvis (Relay question 1952, 2026-12-12).

Ian, 2026-12-12: "Agree with BioMCP recommendations." The recommendation he agreed to was option B of the 1.0 adversarial review's finding R6.

## The rule

1. A value a publisher states from its own vocabulary (a code, a label, a status, a category, a date or a named assembly) that BioMCP does not recognise is kept in the reply as the publisher wrote it, with no problem raised for it. BioData's native vocabulary types already do this ("new values are retained unchanged").
2. A value BioMCP calculates with (a coordinate, a count, a sequence, a build it maps chromosomes with, a number it compares or sums) is still refused when it does not parse, with a flagged problem that names the field. BioMCP never guesses a value it calculates with.
3. When one publisher value serves both purposes, the reply keeps the publisher's text and leaves the calculated value empty with its problem. The publisher's text is never lost.

Option A (every parse site keeps text) and option C (only whole records keep text) were rejected.

## The case that started it

`get variant "TP53 R213X"`: the ClinGen Allele Registry states `referenceGenome: "NCBI36"` for `NC_000017.9:g.7518937G>A` and lists the GenBank notations `CM000679.2` and `CM000679.1`. Today the reply shows `build: null` with a `value.unknown` problem, and the two notations are dropped with a `representations.expression` problem. Under this rule the reply keeps the assembly the registry states and both notations as text. The registry lists an NCBI36 form for most variants, so most of its replies carry this problem today.

## Scope

Every adapter site that reads a publisher's vocabulary value, whether or not `crates/biomcp/tests/ratchets/adapter_value_audit.json` lists it: the audit catches only `.ok()`-style drops, not drops through the shared problems helper or closed enums. Identifiers BioMCP fetches, joins or links with (cross-references, PMIDs, HGNC, Ensembl and RefSeq IDs, symbols) are values it calculates with and keep rule 2 (PM, 2026-12-13, Relay question 2035).

This lands before the 1.0 tag. The 1.0 schema baseline is already cut, so the schema changes need a re-cut that the release tooling does not offer yet; that is its own ticket and lands first.
