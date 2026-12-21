# 1452 — Gene-section sources get their public conversions

Status: COMPLETE.
Landed: 5a129034f9a91203383490f694c477c1cb52f75d

## Outcome

Each gene-section source has a public conversion function that turns the source's raw reply into its BioData record without the fetch layer: ClinGen, GenCC, gnomAD constraint, OncoKB gene, CIViC gene and HGNC withdrawn genes, joining HPA (added in ticket 1446); and the same for family F's HPO, Monarch and WikiPathways (left out of ticket 1448 with reasons in its ticket file; its reviewer judged Monarch's reason the weakest).

## Why

The BioData move decision (`sdlc/decisions/2026-12-09-finish-the-biodata-move-for-1-0.md`) says each family adds one conversion per source, so other programs can build BioData records from the public data. Family D (1446) added only HPA's; its reviewer accepted the reasons and asked for this one follow-up. Those modules build only with the fetch feature, the three file-based sources need the fetch crate's CSV/TSV row parsing shared first, and gnomAD, OncoKB and CIViC share files with families C and I.

## Starts from

- Starts from: `hpa::to_expression` and its example arm and saved-reply test (1446); family C's `gnomad::variant::to_population` and its `#[path]` loading in the adapters' `lib.rs` (1445); the fetch crate's CSV/TSV row parsing. Do it after families C, D and I land, so the shared files are settled.

## Keeps

- Keeps: reply JSON; every source pace and deadline; builds with and without the fetch feature.

## Proof

- Proof: one conversion per listed source, each with an example arm and a test against a saved reply; the no-fetch build and lint; the conversion example tests; the fast check; the docs check.

## Widened 2026-12-10

Families L and M (drug identity and drug regulatory records, tickets 1461 and 1462) also deferred their conversion functions (question 867); add one public conversion per drug source the same way.

## Widened 2026-12-10 (second)

Family L's seven publisher-value fields left on the l_drug_identity pending list by 1461's review (DrugLabel.recent_major_changes, DrugLabel.sections, DrugLabelText.heading, LabelVersionMatch.heading, SubsectionPage.Ambiguous.0, DrugLevelCount.level, DrugRecords.version) move to BioData records here, bringing that list to 0.

## Widened 2026-12-11

- Family J: `VariantHeader.label` (ClinVar's own variant title) moves from the family J pending list to a BioData record, bringing that list to 0 (1459 review).
- AlphaGenome gets a public conversion function that takes both the request BioMCP sent and the streamed reply, since the reply can only be decoded against its request (1459 review).
- Drug names carry their kind (brand, synonym, code) through BioData's DrugCard so the abbreviation rule can tell a brand from an abbreviation (1473 finding: adapters flatten names into alternate_names).

## Report

Checked against main at cfd076fea: wave 2 landed none of the widened parts (family L's pending list was still 7, family J's 1, `DrugRecordDetails` had no name kind), so all of them were open. The BioData half is biodata-public/0049, built first; it landed on BioData main with 0048 as 6f4d067, which core pins. The site's BioData family rules gain 0048's article keys (affiliation, citation classification and context, LitVar ID, supplement sheets), since BioData main now holds them; ticket 1468 may add the same.

Done in this ticket:

- Gene-section conversions, each building with the fetch feature off, with an arm in `biodata-convert-example` and a test in `tests/gene_replies.rs` against a saved reply we may republish (or OncoKB's synthetic one): `gnomad::to_constraint`, `clingen::to_validity`, `clingen::to_dosage`, `gencc::to_submissions`, `oncokb::to_gene`, `civic::to_gene`, `hgnc::to_withdrawn` (HPA's `to_expression` came with 1446). File-based sources return each record beside the HGNC or Entrez identity the source files it under, since the records themselves carry none. A file line with the wrong number of cells, which BioMCP's bundle reader sets aside as a counted rejection, fails the conversion, as does a line whose cells do not decode as the source's row: a conversion returns records only, so it cannot leave a line out unseen (review). HGNC's published withdrawn file ends a row with no merge target with an empty last cell; the saved file had lost that cell on its BRCA3 row, so it now has it again, and the test reads BRCA3 as a withdrawn entry.
- Family F conversions, tested in `tests/phenotype_replies.rs`: `hpo::to_term` (HPO's term reply as its `PhenotypeCard`, synonyms and cross-references), `monarch::to_phenotype_matches` (takes the HP terms the request named plus the reply, as the 1448 review suggested, and returns the ranked `PhenotypeMatch` rows, the queried terms with Monarch's labels and Monarch's stated method) and `wikipathways::to_pathways` (either JSON catalog, human pathways only, repeated IDs refused as the stored catalog refuses them). The live HPO read, Monarch search and WikiPathways bundle reader now call the same mapping. HPO's disease match stays without a conversion, for 1448's reason: it is computed from the caller's terms across three release files, so no one reply holds it.
- The fetch crate's CSV and TSV splitting moved to `biomcp_decode::table`, which the fetch layer's bundle reader and the conversions share; the GraphQL alias reader builds without fetch too.
- Family L's seven publisher values and family J's ClinVar title hold BioData records: `DrugLabelText.heading` and the ambiguous-subsection list hold `DrugLabelHeading`; `LabelVersionMatch` flattens `DrugLabelPassage` (the heading above a match, which the label may not name); `DrugLabel` flattens `DrugLabelOutline` (recent major changes and section names; `hint` now comes before them in the JSON); `DrugLevelCount` flattens `DrugInteractionLevel`; `DrugRecords` flattens the existing `SourceRelease` (its `version`, plus an optional `updated`), which holds only a version the publisher states: the `sha256:` digest BioMCP computes for DDInter's downloaded files, which main showed as `version` on DDInter's card and interaction page, moves to BioMCP's own `content_revision` field on `DrugCard` and `DrugRecords` (listed in `wrappers.txt` as a computed value; BioData review of 0049), and `version` is left empty for DDInter; `VariantHeader` flattens `ClinvarVariationTitle` under the same optional `label` key. Both pending lists are at `max: 0`. JSON values and optionality are unchanged.
- Drug name kinds: `DrugRecordDetails` gains `brand_names` and `code_names` (BioData 0049, schema `/2`). ChEMBL and MyChem fill them from ChEMBL's `TRADE_NAME` and `RESEARCH_CODE` synonym types (MyChem also from its brand name field), openFDA labels from `openfda.brand_name`; other sources state no kind and leave them empty. The four name lists partition a record's names (PM, question 1324): each name appears once, as official, else brand, else code, else in `alternate_names`, so a card does not grow by repeating names. That changes what `alternate_names` holds, so `get drug` replies move to `biomcp.drug-card/8`. The partition is made when the card is written (`serialize_with` on its flattened details): in memory `alternate_names` still holds every name in the source's order, because BioMCP's name widening, caps and spelling choice depend on that order and a first try that partitioned in memory changed the names 14 recorded cases send. The `drug/member-values/openfda-label` case now finds the brand under `brand_names`.

Split out, with the PM (question 1272):

- Drug-source conversions for families L and M: ticket 1477, "Drug sources get their public conversions". Each drug module is fetch-only, MyChem's licence filter must stay in force, and a drug card needs a design choice (a BioData `DrugRecord` aggregate, recommended there).
- AlphaGenome's request-plus-reply conversion: ticket 1478, "AlphaGenome gets its public conversion". Its gRPC framing, zstd decompression and stream decoder live in the fetch crate, its values are built in `biomcp-query`, and no AlphaGenome reply may be saved in the repository, so it needs a crate move and a synthetic stream.

Ratchet bookkeeping: moving gnomAD's GraphQL `errors` default (`check` to `admit`) and HGNC's withdrawn-row mapping (`hgnc/map.rs` to `hgnc/withdrawn.rs`) moved four existing entries of the adapter value audit; their identities in `adapter_value_ceilings.txt` were swapped one for one, with the same counts. No new entry was added: the new conversions' ID checks go through the shared problem collector instead.

DDInter's interaction claims no longer carry the computed digest as `Attribution.version` (review): DDInter states no version, and the page's `content_revision` already holds the digest for every claim on it.

Known limit: HGNC's withdrawn file states two statuses, and BioData's `HgncStatus` is a closed list, so a third status would be refused, as BioMCP refuses it today; opening that vocabulary is a BioData change outside this ticket.
