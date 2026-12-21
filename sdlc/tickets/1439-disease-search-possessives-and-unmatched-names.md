# 1439 — disease-search-possessives-and-unmatched-names

Status: COMPLETE.
Landed: 33e8afe5d8e9275dd4abdcd7f086287650a94d4a

## Outcome

`search disease` finds the disease a person names in ordinary spelling, and never answers with unrelated diseases when it has no match:

1. A possessive form finds the same top result as the plain form: `search disease "Alzheimer's disease"` ranks Alzheimer disease (MONDO:0004975) first, as `search disease "Alzheimer disease"` does, and `"Parkinson's disease"` ranks Parkinson disease (MONDO:0005180) first. The same holds for Huntington's, Crohn's and Hodgkin's, with straight and curly apostrophes.
2. A condition MONDO lacks is not answered with unrelated MONDO diseases. `search disease "mild cognitive impairment"` today returns X-linked intellectual disability, a congenital myopathy and a skeletal dysplasia; `search disease "limbic-predominant age-related TDP-43 encephalopathy"` returns zero rows. After this ticket each returns the matching concept from an ontology BioMCP's existing disease sources already serve, labelled with the ontology it came from, or, where no existing source has it, an honest empty result whose notice says no disease concept matched the name. Rows that match only scattered words of the query are not presented as matches.

## Why

Reported 2026-12-09 from a neurology investigation on the 1.0.0 release candidate, with the exact commands above. The possessive case hides the most common diseases behind rare familial subtypes; the second case is complete for the wrong thing, which is a proxy bug (Ian, 2026-12-08).

## Starts from

- Starts from: the disease search route and its ranking under `crates/biomcp-query/src/` (disease search and name matching), the OLS and Monarch adapters under `crates/biomcp-adapters/`, and the name rules of tickets 1421 and 1427 (gene names) and 1420 (drug names) for how a typed name is normalized once and reported in the reply. First reproduce each command on current main through a job and save the replies.

## Keeps

- Keeps: exact-name and ID searches that work today keep their first result; the reply says what was searched when a name was normalized, as the other name rules do; statuses stay honest (`absent` or an empty page is not `complete` with unrelated rows).

PM decision, 2026-12-09: no new data source is added in this ticket. If the fix for item 2 needs an ontology none of BioMCP's current disease sources serves (for example MeSH for the TDP-43 term), return the honest empty result and name the gap in the handoff; adding a source is a separate decision for Ian.

## Proof

- Proof: saved-reply cases for the commands above (both apostrophe forms; mild cognitive impairment; the TDP-43 term), each failing on main; a probe through a job of 20 eponymous diseases in plain and possessive form with equal first results, recorded in the ticket; the landing gate.

## Defers

- Defers: spelling variants of biomarker names in `search trial --criteria` ("p-tau217", "ptau217", "p-tau 217" return 13, 12 and 3 trials) are a separate idea for after 1.0: the registry's own text search decides those matches.

## Cause

Reproduced on main in pm job j60075. BioMCP sent the typed text to OLS's search unchanged and showed OLS's rows in OLS's order, so both faults were the source's own answer to BioMCP's query:

- OLS ranks "Alzheimer's disease" and "Alzheimer disease" differently, although MONDO:0004975 lists both as exact names. Its exact-name search (`exact=true`) finds MONDO:0004975 for either spelling with a straight apostrophe and nothing for a curly one.
- OLS's default search also matches description text. The 29 MONDO rows for "mild cognitive impairment" are diseases whose descriptions mention it as a feature; no MONDO term has that name. The Disease Ontology (DOID:0080832) and the NCI Thesaurus (NCIT:C215366) do. No ontology BioMCP reads has the TDP-43 term.

## What changed

- Disease search asks OLS for terms by label, synonym and ID only, so a description that mentions the words no longer makes a row.
- It also asks OLS which terms carry exactly the typed name. The list is those of the selected ontology, then OLS's listing without them, and an offset is a row of that list, so the same terms lead at every page size and following the next offsets reaches every row once. Every OLS read is one reply of at most 50 rows.
- A possessive ending or curly apostrophe is set aside before the listing is asked, so each spelling gets the same terms; a notice names what was searched.
- When the selected ontology has no term for the name, the reply holds the terms with exactly that name from the other OLS ontologies BioMCP reads, each row naming its ontology, with a notice. When none has it, the page is empty and the notice says no disease concept matched.

## Probe

Twenty eponymous diseases, plain and possessive (`tests/probes/1439-names.json`), and the reported commands (`tests/probes/1439-cases.json`), against live OLS:

- Main, pm job j60075: 8 of 20 had a different first result for the possessive (Alzheimer, Parkinson, Cushing, Sjogren, Meniere, Hirschsprung, Ewing, Burkitt).
- This branch, pm job j60082: all 20 have the same first result and the same total in every spelling, including the curly apostrophe for Alzheimer, Parkinson, Huntington, Crohn and Hodgkin. "mild cognitive impairment" returns DOID:0080832 and NCIT:C215366; the TDP-43 term returns an empty page with the notice.

## Review fix

Review of 5c3f8cd found that `search disease "Alzheimer's disease" --ontology doid --limit 1` gave 1 of 19 with no next page: the named term filled page one, and the next offset counted only OLS rows. Offsets now count rows of the combined list, and the saved-reply case walks all 19 DOID rows by next offsets at limits 1, 2, 3 and 7, each in the same order.

Review of 6e9e7dd found that every page past row 50 of such a name failed with `bad-reply`: a later page asked OLS for up to 1000 rows, and OLS replies hold at most 50 (the reviewer's live walk). A later page now reads in 50-row blocks. `tests/cases/disease/name-walk.yaml` walks MONDO's 250 rows for "lymphoma", whose named terms OLS lists at rows 1, 102 and 103, at limits 7 and 50, and reads offset 200 directly; on 6e9e7dd its limit-7 walk fails at offset 49.

## Cost

- A name with no exactly named term in the selected ontology: one OLS request per page, for the page's own rows, as before.
- With named terms, the first page: one request for its own rows.
- A later page: 50-row blocks from OLS's first row until it has met every named term in the listing, usually the first block alone, because until then it cannot tell which listing rows the named terms took; then the one or two blocks that hold its rows. Replies are cached for a day, so pages walked in order read each block from OLS once. For "lymphoma" in MONDO a cold page at offset 200 makes four block requests (rows 0, 50, 100 and 200) plus the exact-name request.
- The rare cost: a named term OLS ranks far down, or does not list at all, makes a later page read every block before its own rows. The answer stays exact; a page past several thousand rows can then run out of time and say so.

## Left open

- No ontology BioMCP reads has "limbic-predominant age-related TDP-43 encephalopathy" (MONDO, DOID and NCIT were asked). Reading another, such as MeSH, is a separate decision.
- A plain spelling is not turned into a possessive. Where an ontology names a term only in the possessive form, the plain spelling still gets OLS's own first row; none of the twenty does this in MONDO.
- A gene symbol typed into disease search now finds terms named for the gene, not diseases that only mention it in their description.
- A full term address (an `http://purl.obolibrary.org/...` IRI) typed as search text matches no row of OLS's listing, which reads names, synonyms and IDs, but OLS's exact match still finds the term, so `search disease http://purl.obolibrary.org/obo/MONDO_0004975` returns MONDO:0004975 as its one row.