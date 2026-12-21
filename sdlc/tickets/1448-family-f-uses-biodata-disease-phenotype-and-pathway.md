# 1448 — Family F uses BioData: disease, phenotype and pathway

Status: COMPLETE.
Landed: e3604694647531d6180574d6fca6443c79756345

## Outcome

Every content type of this family (disease, phenotype and pathway leftovers) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family F of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Outcome: SEER sites, Orphanet epidemiology, HPO disease matches, Monarch phenotype matches and pathway search rows are BioData records. BioData half (S): 8 new types across `disease` and `phenotype`. Core half (M): `response/disease.rs`, `disease_hpo.rs`, `phenotype/mod.rs`, `response/pathway.rs`; adapters `seer`, `orphadata`, `hpo`, `monarch`, `mydisease` (3 carriers), `reactome`, `wikipathways`. JSON: unchanged. This completes the disease half of 1396. Collides with: D (see D).

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family F paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate once per wave). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0038

## Notes (developer, 2026-12-10)

- Moved to BioData records (BioData ticket 0038): `DiseaseSite`, `OrphanetPrevalence`, `OrphanetEpidemiology`, `HpoGeneLink`, `HpoTermMatch`, `HpoDiseaseMatch`, `PhenotypeMatch`, `PhenotypeBestMatch`, `PhenotypeMatchTerm`, `PhenotypeMatchMethod`, `PhenotypeAncestor`, plus two that the field rule required: `DiseaseXref` (the publisher's outbound `target_url` beside the relation, replacing `DiseaseXrefItem`) and `PhenotypeTermStatus` (OLS's obsolete flag and named replacements, flattened into `PhenotypeAncestors` and held by the OLS ancestors adapter result). `HpoTermMatch` was a listed wrapper; it moves because `HpoDiseaseMatch` holds it.
- `PathwayHeader` is gone: search pages and relation headers hold BioData's `Pathway` with no description, summaries or references (`pathway_header` builds one). The WikiPathways GPML adapter result holds that `Pathway` in place of its own name and version fields. Search never fills BioData's optional `cited_in`, `description`, `references` and `summations` fields, so `help search pathway` offers only the fields search fills (`PathwayPage::ROW_FIELDS`, checked against `pathway_header`), as it did before (review fix).
- `PhenotypeMatchTerm` and `PhenotypeAncestor` were marked R (use `PhenotypeHeader` and `PhenotypeHierarchyLink`), but both of those require an attribution, and the hierarchy link a parent or child relation an ancestor row does not have, so either would change the reply. They are new BioData records with the fields they had.
- `OrphanetEpidemiology` splits: the Orphanet content is the BioData record; `OrphanetEpidemiologyItem` (wrapper, source-identity) flattens it and keeps the per-export attributions and Orphanet's notice, so the reply keeps its fields and order.
- `DiseaseHeader` keeps its shape: concept and attribution are already BioData values, and its `obsolete` flag is a field exception in `wrappers.txt` (search projects the BioData `Disease` record). Flattening the whole `Disease` record into the search row was tried and dropped: it adds four always-empty card fields to the search schema and pushes `help search disease` past its size limit.
- The MyDisease staging structs (`Record`, `Component`, `Value`, `Reference`) never leave the adapter, which returns BioData's `Disease`; they are now private to the module, as wire rows are. The facts only a live read uses (problems, synonyms, cross-references, parents, component names) are compiled only with the `fetch` feature, and the caller's requested identifier travels beside the record instead of inside it, so the no-fetch build has no unread fields and no suppression.
- The remaining field exceptions are BioMCP's own values and now carry a reason in `wrappers.txt`: paging counts (`received`, `consumed`, `source_limit`), BioMCP-computed aggregates (pathway gene and reference counts, left-out rows, SEER `catalog_total`), resolved request selectors (SEER `Selection`, `Statistic`, the Reactome miRBase mapping ID, OLS descendant lookup), the direct association scope, the source releases BioMCP read (`HpoDiseasePage.release`, `PathwayCard.release`, `PathwayGenes.release`), WikiPathways sync receipts, and `PathwayCard.description_truncated` (a text-window flag). A reviewer may read the three `release` fields as publisher content under BioData's 2026-11-01 note; moving them would change the reply from a string to an attribution object, so they stay as source identity.
- Conversions without fetch: `seer::to_sites` (catalog reply) and `reactome::to_pathways` (search reply), with arms in `biodata-convert-example` and saved-reply tests. MyDisease, OLS and Orphadata already had theirs. Not added: HPO (a disease match is computed from the caller's terms across three release files, so no single reply converts), Monarch (match rows depend on the caller's term list, and the module is fetch-only), and WikiPathways (its catalog decodes through the fetch layer's bundle reader). `reactome::to_pathways` applies the same reply check as a live search; Reactome's card and release replies and the card mapping build only with `fetch`, as does the SEER label map the statistic selectors read.