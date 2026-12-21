# 1459 — Family J uses BioData: other variant content

Status: COMPLETE.
Landed: 5223d837029a393d2b790e053349fb35b4481762

## Outcome

Every content type of this family (other variant content) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family J of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Hotspots, COSMIC record, predictor context, AlphaGenome (12 types and 6 vocabularies), transcript rows. BioData half (S). Core half (M): `response/variant_hotspots.rs`, `predictor.rs`, `response/alphagenome*.rs`, `response/variant.rs`; adapters `hotspots`, `myvariant`, `alphagenome`. JSON: `CosmicCoordinates`, `AlphaGenomeVariant` and `AlphaGenomeInterval` become BioData's interval and site shapes (field names change: `start`/`end` to BioData's `span`); otherwise unchanged. Collides with: nothing.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family J paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0042

## Changes (developer, 2026-12-10)

- Moved to BioData (biodata-public/0042) and used from there: `HotspotRecord`, `HotspotAlternate`, `CosmicRecord`, `PredictorContext`, `VariantTranscript`, `AlphaGenomeOntology`, `AlphaGenomeBiosample`, `AlphaGenomeTrack`, `AlphaGenomeGene`, `AlphaGenomeValue`, `AlphaGenomeScalar` and the six AlphaGenome vocabularies. `CosmicCoordinates`, `AlphaGenomeVariant` and `AlphaGenomeInterval` are gone: the COSMIC `hg19` field and AlphaGenome's `requested_interval` are BioData `GenomicInterval`s (`start`/`end` become `span`, zero-based half-open, with `build` and a canonical `chromosome`), and AlphaGenome's `variant` is a BioData VCF site (`chromosome`, `position`, `reference`, `alternates`). These are the JSON changes the Scope names.
- Split, so BioMCP's own fields stay in BioMCP: `HotspotCandidate` holds `membership` and the flattened `HotspotRecord`; `CosmicFragment` holds `myvariant_record` and `identity` and the flattened `CosmicRecord`; `VariantTranscriptRow` holds `source` and `matched` and the flattened `VariantTranscript`. Flattening keeps those replies' JSON.
- An AlphaGenome vocabulary number outside the published list no longer drops a track or an ontology term: the typed field is left out, the number is kept in `unlisted_strand`, `unlisted_endedness` or `unlisted_type`, and the field problem is still reported. An ontology term with an unlisted vocabulary is kept on the track as `unlisted_ontology_namespace` and `unlisted_ontology_id`, so `ontology_term` stays an identifier with a required `namespace` (the schema test `identifier_objects_use_namespace_and_id`). The admission case gains a track-strand mode and checks the kept number.
- The guard's unjudged field exceptions for this family moved to `wrappers.txt` with reasons: AlphaGenome decoder state and request position, MyVariant search paging counts, BioMCP's component registry names and reviewed terms, MyVariant snapshot identity (build, release, licence link, subcollection names), and the provider's rejection message.
- Public conversions: `hotspots::to_hotspots`, `myvariant::to_cosmic` and `myvariant::to_transcripts`, with arms in `biodata-convert-example` and tests (the COSMIC one on a synthetic reply, since COSMIC data may not be republished). The `hotspots` and `myvariant` modules now build without the fetch feature. AlphaGenome has no conversion function: its reply is a protobuf stream that decodes only against the scoring request BioMCP sent.
- The changed record shapes take new reply versions: `biomcp.variant-card/17`, `biomcp.variant-page/18` and `biomcp.variant-population/15`. The kept vocabulary numbers are 64-bit (`unlisted_*`), because the reply schema contract has no 32-bit integer format.
- The module-shape ratchet's parent-modules-with-logic allowance drops from 169 to 168, as measured after the `hotspots` and `myvariant` split.

## Review (2026-12-11)

- `VariantHeader.label` stays on the family's pending list (`max: 1`), not in `wrappers.txt`. It holds ClinVar's own variation title, copied as sent, and no BioData record holds that title (`biodata::Variant` has identifiers, representations and genes only). The 1446 ruling for `GeneHeader.name` excused a search row's copy of a name `biodata::Gene` already holds; this label has no BioData home, so it is a publisher value and moves to BioData in a follow-up, as the 2026-12-10 wrapper rule says.