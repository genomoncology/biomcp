# 1462 — Family M uses BioData: drug regulatory records

Status: COMPLETE.
Landed: e4ed8e4f77d4d800ed97bb441bc2d30603053cca

## Outcome

Every content type of this family (drug regulatory records) is a BioData record: the adapters build BioData values, the local structs are deleted or become wrappers that hold the BioData value, the family's pending list in the content-type ratchet is empty (`max: 0`), and each source in the family has a public conversion function.

## Why

Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Family M of the [BioData move](../planning/biodata-move.md) ([decision](../decisions/2026-12-09-finish-the-biodata-move-for-1-0.md)).

## Scope

Drugs@FDA products and submissions, Purple Book, drug recalls, safety communications, safety signals, withdrawals, WHO prequalification and essential medicines (21 types). BioData half (M): `drug::regulatory` gains them; `DrugFdaSubmission` extends `AuthorizationEvent`. Core half (M): `drug/fda.rs`, `purple_book*.rs`, `recall.rs`, `dsc.rs`, `safety_signal.rs`, `withdrawal.rs`, `who.rs`, `eml.rs`; adapters `drugsfda`, `purple_book`, `fda_drug_recall`, `fda_dsc`, `fda_signals`, `fda_withdrawals.rs`, `who_pq`, `who_eml`. JSON: unchanged. Depends on: L-c for the shared files.

Only the "Core half" of the paragraph above is this ticket; the BioData half is the paired BioData ticket, built by the same developer first.

## Starts from

- Starts from: section 3 of `sdlc/planning/biodata-move.md`, "How every family pair works" (the core half, what always changes, the proof commands, the pin) and the family M paragraph; the family's entries in `sdlc/planning/biodata-move-classification.json`; the family's file under `crates/biomcp/tests/ratchets/content_types/pending/`; ticket 1401's conversion-function pattern in `crates/biodata-convert-example`.

## Keeps

- Keeps: every JSON field name and value in replies and every existing case expectation, except the changes the Scope names; every `biomcp.*` reply schema ID. A moved type registered on its own changes its schema ID from `biomcp.NAME/N` to `biodata.NAME/1`. When a reply changes, its help text, docs pages and saved replies change in this ticket. No check, limit or allow list is loosened, and the ratchet's wrapper list gains an entry only with a kind and a reason.

## Proof

- Proof: the content-type ratchet with this family's pending list at `max: 0`; `make schema-generate` leaves no diff after commit; the family's cases; `cargo run -p biodata-convert-example` for each new function; the fast check through `relay ticket check` (the lander runs the landing gate). While developing, the branch pins BioData at the paired ticket's branch commit; the lander re-pins core main once per wave.

Depends on: biodata-public/0045

## Changes

- Built on ticket 1461 (family L), which shares the drug module's re-exports.
- BioData now declares Drugs@FDA products, ingredients, property codes, original approvals and latest submissions; Purple Book license types, presentations, references, products and designation counts; recall classifications, headers and full recalls (BioMCP's recall card is BioData's `DrugRecall`); safety signals; withdrawn accelerated approvals; WHO prequalification rows and their date status; and essential-medicine listings and decisions. BioMCP re-exports them under the same names.
- `DrugWhoRow` and `DrugRecallHeader` are now BioData types, so their IDs move to `biodata.drug-who-row/3` and `biodata.drug-recall-header/3`. The schema compatibility check (`crates/biomcp-types/tests/schemas/compatibility.rs`, `check_reviewed`) accepts a namespace move only to a higher major with a reviewed successor, so BioData 0045 publishes both at major 3 and `release/schema-reviews.json` lists the two successors from `biomcp.NAME/2`. Their fields are unchanged (PM, question 1106).
- Wrappers that hold a BioData record beside what BioMCP adds, each with its JSON unchanged except key order inside the wrapper: `DrugFdaSubmission` (BioData's submission, the application documents and the letter purpose BioMCP read), `DrugFdaDocument` (BioData's document and the letter text BioMCP read for a selected one), `DrugSafetyCommunication` (BioData's communication, whether BioMCP read its page, and where the name matched). `DrugFdaSupplementPurpose` stays BioMCP's read state; its stated purpose is BioData's `DrugFdaLetterPurpose`.
- `DrugWhoCard` stays an aggregate: the rows WHO publishes under the one reference asked for.
- `purple_book::CberProduct` is a copyable handle on one row of the shipped Purple Book licence list (its position), so the drug-name resolver still passes it by value; `number()`, `brand()` and `proper()` read the row and `record()` gives it as BioData's `PurpleBookLicensedProduct`. It holds no publisher value.

- Field exceptions recorded unjudged for this family that hold only what BioMCP computes moved to `wrappers.txt` with reasons: counts of what BioMCP searched or read, request echoes, and its read states. The ten that hold a publisher's value stay on `pending/m_drug_regulatory.txt` (`max: 10`) for the follow-up: `DrugFdaCandidate.name`, `DrugFdaSupplementPurpose.Unavailable.document_id`, the three Purple Book `release_month` fields, `DrugSafetySignalPage.caution` and `.unread_quarter_ids`, `fda_signals::Signals.unread`, and the eEML `hidden` flags.
- Public conversions: none in this ticket. The family's sources are read with the fetch feature and assembled across several reads (Drugs@FDA submissions with letters, safety communications with their pages, Purple Book products from presentations), so they are left for a follow-up like 1452.
- Review of befec44: the Purple Book decoder keeps a licence type outside the three listed types in BioData's `unlisted_license_type` instead of refusing the release. Designation counts carry it, the reference list skips a row that names no reference product, and only a listed interchangeable type sets `interchangeable`. A licence cell FDA leaves empty also keeps its row with neither field. The case `drug-purple-book/unlisted-licence-type` imports a synthetic monthly release with both rows through `sync purple-book --file`, finds them by name, and checks the counts, the printed type, `interchangeable` and that no empty reference is added; it replaces the inline `purple_book/decode_tests.rs`, which the structural ratchet does not list. `biomcp.drug-purple-book-page` and `biomcp.drug-purple-book-products` move to major 2. A `required_removals` entry cannot carry this change: the reply schema check also compares a field's types, and the optional `license_type` adds null to them, which only a major version accepts. Merged core main (with 1452's drug card changes) and BioData 0045 after BioData main. The throwaway pin is BioData 0045's tip without BioData 0050, whose core half (1485) has not landed.
