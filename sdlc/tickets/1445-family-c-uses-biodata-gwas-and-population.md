# 1445 — Family C uses BioData: GWAS and population

Status: COMPLETE.
Landed: 9e798ee67e4bf52a3b7cf07af282def0b104ee2e

## Outcome

Every content type of this family (gwas and population counts) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family C of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Outcome: GWAS associations, studies, loci and ancestries, and gnomAD group counts, are BioData records. BioData half (S): `gwas` module gains 11 types; `variant::population` gains the group count record extending `PopulationFrequency`. Core half (M): `gwas/response.rs`, `response/variant_population.rs` (both the GWAS and gnomAD halves, which is why they are one ticket); adapters `gwas`, `gnomad` (7 carriers). JSON: unchanged. Collides with: nothing, provided ticket I leaves `variant_population.rs` alone.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family C paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate once per wave). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0035

## Notes

- The eleven GWAS types are BioData records (BioData ticket 0035); `biomcp-types` re-exports them so paths keep working. `GwasStudy` stays in core as the `biomcp.gwas-study` reply body that holds `biodata::GwasStudy` under `#[serde(flatten)]` (the `Article` pattern), because a reply schema ID must name a core type.
- `VariantPopulation` stays in core as a wrapper: it flattens `biodata::GnomadPopulation` (allele, dataset, release, exome and genome counts) and keeps `joint` as a `Section` of `biodata::GnomadCounts`, so the joint totals keep their empty and unavailable states. `GnomadCounts` is BioData's.
- The seven gnomAD adapter carriers are now private wire rows. The adapter builds the BioData values itself: the release check, group strata and frequency projection moved from the query crate into `gnomad/variant/project.rs`, and `gnomad::variant::population` returns `Population`, an adapter result that holds only BioData values.
- Conversions: `gwas::to_association` and `gnomad::variant::to_population`, with example arms and saved-reply tests. Both build without the fetch feature: `gwas` now compiles without it with its network items gated, and without fetch `gnomad` holds only its `variant` module, so family D's `gnomad/mod.rs` is untouched.
- The pending list's seven field exceptions are judged and listed in `wrappers.txt` with reasons: five are counts BioMCP computes (decision 8), and the two trait-match fields are a name-resolution trace; `TraitCandidate` and `TraitMatch` change kind from `adapter-result` to `name-resolution`.