# 1458 — Family I uses BioData: civic and oncokb statements

Status: COMPLETE.
Landed: 5223d837029a393d2b790e053349fb35b4481762

## Outcome

Every content type of this family (civic and oncokb statements) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family I of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

BioData half (M): CIViC profile, member, claim and its four vocabularies; OncoKB variant record and citation, in neutral names, with no OncoKB data in fixtures (decision 4). Core half (L): `response/variant_civic.rs`, `civic_vocabulary.rs`, `variant_oncokb.rs`, `drug/civic.rs` (`DrugCivicProfile`, `DrugCivicMember` reuse the moved types); adapters `civic`, `oncokb`. JSON: unchanged. L because CIViC claims feed both the variant and drug routes and two paging paths. Collides with: L and M on the `drug/` folder (I owns `drug/civic.rs` only).

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family I paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0041

## Report

BioMCP's CIViC and OncoKB content now lives in BioData records (biodata-public/0041); the reply types are wrappers that hold them.

- CIViC: `biodata::CivicProfile` (record, name, raw expression, subject, complex flag, members) is what the drug route's claim rows hold and what the variant route's `CivicProfile` flattens, beside BioMCP's `membership`, this page's claims and the two claim streams. `CivicMember` (now with `reference_build`, so `DrugCivicMember` and `DrugCivicProfile` are gone), `CivicStatement`, `CivicCommonStatement`, `CivicNativeClaim`, `CivicTherapy`, `CivicProfileName` and the `CivicStatus`, `CivicKind`, `CivicSignificance` and `CivicFeatureType` vocabularies are BioData re-exports under their old names. `CivicCondition` became `biodata::DiseaseConcept` (same fields). A CIViC record's identity is `biodata::PublisherRecord`, the shape of `SourceRecord`, so its JSON is unchanged.
- OncoKB: `VariantOncokb` flattens `biodata::CuratedVariant` (resolved gene and alteration, release, flags) beside the request echo, page and rows. `OncokbVariantRecord` stays a BioMCP row enum: its citation and implication variants flatten `biodata::TextCitation` and `biodata::CuratedImplication`; tumor types are `DiseaseConcept` and drugs `DrugConcept`. `OncokbConcept` and `OncokbCitation` are gone. The narrative text windows stay BioMCP's.
- Kept as wrappers, with reasons in `wrappers.txt`: `CivicEvidenceLevel`, `CivicEvidenceStatus`, `CivicEvidenceSignificance` (the caller's closed filter choices, spelled for the command line; CIViC's own vocabularies are BioData; PM told). Field exceptions: claim-stream totals, the near-name count, the OncoKB request echo, row field names and positions, the CIViC member ID and words of the offered OncoKB lookup, the profile ID name resolution found, and the drug row's copy of the claim's therapy relationship (kept so the drug JSON does not change).
- Schema versions: tumor types, drug labels and CIViC conditions now use BioData's concept records, whose schemas state a label as text and not also null, so the five replies holding them get new majors: `biomcp.drug-civic/13`, `biomcp.drug-sections/4`, `biomcp.variant-card/17`, `biomcp.variant-page/18`, `biomcp.variant-population/15` (lesson 4).
- `Envelope.query` gains a field exception: it passed before only because the OncoKB adapter's reply row was also named `Query`, and that row is now private.
- JSON: field names and values unchanged. Two visible differences: a variant CIViC profile now lists `membership` after `members` (Markdown sorts keys, so it is unchanged), and a CIViC feature type CIViC adds later is now kept as published instead of dropped (lesson 1). The variant route never fills `reference_build`; only the drug route asks CIViC for coordinates.
- Adapter rows: the OncoKB reply rows and CIViC's name-resolution result (`Named`) are now private to their adapters, so they are not listed; `oncokb::variant_annotation` reads and maps in one call.
- Conversions: `civic::to_profiles` (a saved `molecularProfiles` reply to `Vec<biodata::CivicProfile>`) and `oncokb::to_variant` (a saved annotation reply to `biodata::CuratedVariant`), each with a `biodata-convert-example` arm, built without the fetch layer, and tested in `saved_replies.rs`: a recorded CIViC reply (CC0), a synthetic CIViC reply with an unlisted feature type, and a synthetic OncoKB reply (no OncoKB data).
- Content-type ratchet: `i_civic_oncokb` at `max: 0`. Dropped-field lists for civic and oncokb rechecked: unchanged, since the adapters read the same fields.
- Pin: core pins a BioData branch holding the BioData commit core main pins (dc43ff8, after family D landed) plus only this family's two commits (2f9ac50); the lander gives the final commit. The BioData registries on that branch (`schemas/ids.json`, `published.rs`, `index.d.ts`) were merged as the union of both sides, since each lists one line per type; the reviewed BioData branch regenerates them with the make targets.
- Jobs: the first combined job found a raw-string typo in the new conversion test, a stale import, the `Envelope.query` listing and a key-order test helper that could not read a flattened struct (the helper now reads map keys; the OncoKB page case carries one row so its row list is written), and the schema contract refusing the narrower concept labels (hence the new majors). The second combined job passed schema generation and release checks, site reference and `make site-build`, the content-type ratchet, `biomcp-types` and conversion tests, the CIViC (28) and OncoKB (6) cases and the docs check; lint found one needless borrow, fixed on the final tip. Its variant and drug case runs failed 87 cases, all but two with `local.failure` (`local_error: busy`) from the shared local store under load, none in a CIViC or OncoKB case; the other two (a hotspot candidate and a drug-name pace case) touch no code this ticket changed. The fast check on the final tip is the last word.
- After merging core main (family D) and re-pinning, the third combined job regenerated schemas and reference pages with no change beyond formatting, and passed lint, the ratchet, `biomcp-types` and conversion tests, schema release check, docs check, `make site-build`, the CIViC cases and the variant search, variant get and drug sections cases whose schema IDs changed. The variant filter, label-application and OncoKB cases failed only with the same `local_error: busy` from the local store as before (the OncoKB cases had passed in the second job), so the fast check on the final tip decides them.

## Review

Fixed on the branch by the reviewer:

- The three CIViC filter choices map onto BioData's vocabularies in one place, `crates/biomcp-types/src/query/civic_filter.rs` (`CivicEvidenceLevel::code`, `CivicEvidenceStatus::status`, `CivicEvidenceSignificance::significance`, each an exhaustive match). The CIViC adapter builds its GraphQL arguments and its status check from those values instead of upper-casing or comparing spellings. `every_civic_filter_choice_maps_onto_biodata_vocabulary` in `crates/biomcp-types/tests/query.rs` reads every choice from the published schema and checks that each maps onto a listed, distinct BioData member, and that each significance is an evidence significance.
- `Envelope.query` needs no exception: it holds `T::Query`, which each reply body declares and which the ratchet checks where it is declared. The ratchet now treats a generic's associated type as the wrapper's own, as it already did for the generic itself, with a proof case that a foreign path still fails. No rename could pass honestly: one would pass only by sharing a name with a listed type, which is how the field passed before.
- `DrugCivicClaim.therapy_interaction_type` repeated `claim.therapy_interaction_type`, a CIViC value, in a wrapper, so it is gone with its exception. The drug replies already take new majors in this ticket (`biomcp.drug-civic/13`, `biomcp.drug-sections/4`).