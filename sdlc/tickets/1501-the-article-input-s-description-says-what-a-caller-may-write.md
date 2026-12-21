# 1501 — The article input's description says what a caller may write

Status: COMPLETE.
Landed: 340c6892866b98269b3e1092806eab6d780bf634

## Outcome

No published schema or error message describes a value as "A validated canonical ArticleInput string". The article input's schema description, which also appears in usage errors as the valid value, says in words what a person may write: for example a PMID, a PMCID, a DOI or a Europe PMC ID, as the article commands accept.

## Why

1496 replaced the same generic text for protein changes. It found the article input's version still in 15 published schemas. The text names an internal type and tells a caller nothing.

## Starts from

The description 1496 fixed for `ProteinQuery`; the article input type and the code that builds its description; the 15 schemas under `crates/biomcp-types/schemas`.

## Keeps

Every accepted and refused input exactly as today.

## Proof

`make schema-generate` with the schemas regenerated; a usage-error case showing the new text; the docs check; the fast check.

## Notes

- The description is the fourth argument of `text_value!` for `ArticleInput`, as 1496 did for `ProteinQuery`. It is read from `ArticleInput::from_str` and the BioData parsers it calls: a PubMed ID is a positive number with no leading zero; a PMC ID is `PMC` and such a number; a DOI starts `10.`, digits, `/` and a suffix with no spaces, bare or after `https://doi.org/` or `http://doi.org/`; a Europe PMC ID is reached only through a `PPR` prefix. The parser itself is case-sensitive and refuses `PMID:` and `doi:` prefixes, but the command grammar retries a refused ID in capitals, trimmed and without those prefixes before refusing (1405), so the description names neither rule. The first job's draft said to write capitals and no prefix; its `pmc5606870` case was accepted and reached the source, which showed the retry. The examples are IDs the article cases already use.
- Accepted and refused inputs are unchanged: only the schema description moved, so the 15 schemas and the generated types page change by that one line each.
- Commands that take fewer forms (the reader takes no DOI) keep their own per-option descriptions; the shared type names every form the type accepts.
- Proof: `tests/cases/article/input-forms.yaml` refuses `article text "PMC 5606870"` and `get article "PMID 39214094"` offline and expects the new text as the valid value.

### After review (reject of 3079286)

- The shared text was right for the type, but every article command reported it, and some commands take fewer forms: the reader and supplements refuse a DOI, and citations, references, recommendations and evidence refuse a Europe PMC preprint ID. PM decision: when an option has its own description, a refused value names the option's text, not the type's.
- `described` in `crates/biomcp/src/grammar/validation.rs` gives the option's first line before the type's text. A survey of every command schema found about 40 shared types where both texts exist. For 12 of them the type's text names the forms and the option's text names only its role (for example the protein-change, variant-ID, UniProt, HPO, PMID, CURIE, author-ID, date and row-range types), so `TYPE_TEXT_WINS` keeps the type's text for those and no error there changes. The others now name the option's text, which is as specific or more; one case changed, `get trial "lung cancer"`, which now names "1–20 NCT IDs in caller order."
- Option texts now name exactly the forms each command takes: the reader (PubMed, PMC or Europe PMC preprint ID), supplements (PubMed or PMC ID; a preprint ID parses but has no PMC supplements), get (all four), pdf (all four), recommendations (PubMed, PMC or DOI). Citations, references and evidence already did.
- The type text now names the http://doi.org/ form too.
- Cases in `tests/cases/article/input-forms.yaml`: the reader refusing a DOI and a malformed ID names no DOI; citations refusing a Europe PMC preprint ID names none; get names all four.
- The batch help line for `get article` now names Europe PMC preprint IDs too ("PubMed, PMC, DOI or Europe PMC preprint IDs in order").
- Review: the author-ID type joined the list, since `get author` and `author papers` options name only "exact qualified IDs" while the type names the semantic-scholar:ID and ORCID forms; `tests/cases/author/usage.yaml` now checks that text.
- The site's saved `biomcp get gene` usage example now names "Gene symbols or checked identifiers, in input order." instead of the gene input type's text (job m5:865's site build caught it; everything else in that job passed).
