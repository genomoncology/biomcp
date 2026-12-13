# 1513 — Unknown publisher vocabulary values are kept as text, starting with the Allele Registry's NCBI36 forms

Status: COMPLETE.
Landed: 63650af1d4b7a0fcadd825ec6413ee66c52cc05f

## Outcome

`biomcp get variant "TP53 R213X"` keeps the Allele Registry's NCBI36 assembly and both `CM000679.x` notations as the registry wrote them, with no `representations.build` or `representations.expression` problem for them; and every adapter parse site that drops a publisher's vocabulary value keeps it as text instead, per the [vocabulary decision](../decisions/2026-12-13-unknown-publisher-vocabulary-values-are-kept-as-text.md).

## Starts from

`crates/biomcp/tests/ratchets/adapter_value_audit.json` (260 sites, each with a class and reason), `crates/biomcp-adapters/src/allele_registry/map.rs` (`genomic`, `expression_problem`), `Representation` in `crates/biomcp-types/src/response/variant.rs`.

## Decisions

- PM decision 2026-12-13: first classify every audit site as vocabulary (rule 1: keep the text) or calculated (rule 2: refuse with a flagged problem), and tell the PM the count and any site you can't place before changing code. Record the class in each site's reason.
- `Representation.build` stays the `Build` BioMCP maps chromosomes with; the representation gains the registry's stated assembly as BioData's new native vocabulary value. An unparsed notation is kept in BioData's unchecked notation text, never dropped.
- Schema changes are expected; re-cut the 1.0.0 baseline with the re-cut path from its own ticket, listing any major bump in the release notes.
- PM decision 2026-12-13 (Relay question 2035): scope is every vocabulary site, not only the audit's. This ticket covers the Allele Registry assembly and notations, the VariantValidator assembly key, the HGNC locus group and type, the ClinicalTrials.gov roles, site status and reference kind, GTR test type, UniProt isoform status, PubMed publication types, and the NCI phase that keeps its text but still raises a problem. Publisher dates that fail `PartialDate`, the FDA recall dates included, go to ticket 1514, stacked on this one.
- Identifiers BioMCP fetches, joins or links with stay rule 2.
- PM decision 2026-12-13 (Relay question 2054): PubMed's article `types` is a deliberate projection of 23 clinically useful MeSH publication types, not a parse of an unknown value, so the others are not kept and no `unlisted_types` list is added for PubMed; no reply byte budget is raised for this rule. Document the projection where `types` is described.
- Teach the audit test to catch a vocabulary value dropped through the shared problems helper or a closed enum, so these sites cannot come back.
- No check, limit or allow list is loosened.

## Keeps

Every existing case expectation, except where the reply now keeps a value it used to drop. Calculated values still refuse when they don't parse.

## Proof

A recorded case for TP53 R213X showing the NCBI36 assembly and both GenBank notations with no problem for them; a synthetic case for each other site moved to rule 1; the audit test passes with every reason naming its rule; schema generation with no drift, then `make schema-release-exact` on the branch after the re-cut; the fast check.

## Defers

Nothing.

## Depends on

Depends on: 1511
BioData 0058 (the new BioData values) for the code change; the classification step needs neither.
