# Closing the content-type guard: the 163 pending entries and the tickets that empty them

Read-only study, 2026-12-12, of core `origin/main` at `3672d73f6` ("Family M's regulatory sources get their public conversions"). BioData read at the pinned commit `4498978` (`genomoncology/biodata` main tip). Nothing was built or run. Paths are relative to the core checkout unless they say BioData.

## PM decisions (2026-12-12)

- **Variant normalization (C5, the (d) question): content.** A normalizer's answer is the service's statement about a variant, so it becomes a BioData `variant` record (for example `HgvsNormalization`), flattened so reply JSON is unchanged. This reverses plan section 1's "name-resolution trace" ruling for these fields, under Ian's rule that BioMCP has no one-off data models outside BioData.
- **Release dates and versions (C3): small BioData values that keep the publisher's text as written**, not `SourceRelease`, so reply JSON is unchanged and an unknown format is kept as text.
- **The 708 `seeded:` reasons on wrapper type lines stay.** The ratchet allows them on type lines, and they are not pending entries. "Zero allow-list entries" means the pending lists are empty and deleted.
- **One BioData ticket carries every BioData half of C2 to C5**, so BioData lands once and core re-pins once.
- **C1 splits the remaining pending lines into one list per ticket (C2 to C5)**, so the four core tickets land in one batch without editing the same lines.
- **`EvidenceParagraph.markdown` is a publisher value (C1 review).** It holds a verbatim slice of the article paragraph's Markdown (`biomcp-query/src/article/evidence/text.rs`, `paragraphs`), so it is the publisher's text even though BioMCP picks the slice. It moves from C1 to C5; C1 moves 119 (a) lines plus `ArticleResolution.Resolved.card`, and C5 clears 16 lines. Any other field holding a slice of publisher text is treated the same way.

## Summary

All 163 entries are field exceptions (`Type.field`), not content types: every type in core is already on `wrappers.txt`. What remains is to say, for each field, whether BioMCP adds it or a publisher states it.

| Class | m_drug_regulatory | z_closing | Total |
|---|---|---|---|
| (a) BioMCP's own: belongs in `wrappers.txt` with a reason | 4 | 116 | 120 |
| (b) Publisher value: hold a BioData value | 6 | 20 | 26 |
| (c) Copied, misfiled or mis-flagged | 0 | 10 | 10 |
| (d) Unsure | 0 | 7 | 7 |
| **Total** | **10** | **153** | **163** |

Of the 26 in (b), 9 need no new BioData type: they use `Identifier<Text>`, `SupplementSheet`, `SupplementSheetRow`, `TrialLocation`, `TrialDocument` or `DrugLabelOutline`, which already exist. The rest need small BioData additions.

The tickets: five closing tickets (C1 to C5), then the plan's Z-1, Z-2 and Z-3. C1 is list edits only and lands first. C2 to C5 run in parallel, each with a BioData half, and land as one batch. Then Z-1 deletes the pending folder, and Z-2 and Z-3 close BioData and the schema baseline.

## Proposed tickets

### How they fit together

- **Order.** C1 first, because it is list edits only and removes 121 of the 163 lines (after it, `m_drug_regulatory` is at `max: 6` and `z_closing` at `max: 36`). Then C2, C3, C4 and C5 in parallel, as one BioData batch and one core batch. Then Z-1. Z-2 runs once the four BioData halves are on BioData main. Z-3 runs last, after Z-1 and after the lander re-pins core to the BioData commit Z-2 tags.
- **Collisions.** Each of C2 to C5 owns its own code files (listed under "Touches"). The files they share are the two pending lists and the `PENDING` numbers in `crates/biomcp/tests/ratchets/content_types.rs:57,59`. Every ticket deletes only its own lines, but each lowers the same `max:` line and the same `z_closing` number, so those single lines conflict when the branches merge. The lander sets both to the number of lines left, which is 0 once all four have merged. `wrappers.txt` is sorted with one item per line, so the lines C1, C4 and C5 add merge line by line (ratchet comment, `content_types.rs:384`).
- **Ticket style.** Each ticket below follows the 14xx format (Outcome, Why, Starts from, Keeps, Proof). Where the "family pair" pattern applies, each says "the BioData half is the paired BioData ticket, built by the same developer first" (1462's wording), the branch pins the BioData pair's commit while it is developed, and the lander re-pins once.
- **Common Why, quoted from the family tickets:** Ian, 2026-12-03: "the whole project was based on the idea of we're building everything on biodata." Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem." Ticket 1468: "the 1.0 release needs zero allow-list entries."
- **Common Keeps:** every JSON field name and value in replies except where a ticket names a change; every existing case expectation; no check, limit or allow list loosened; a publisher value BioMCP does not recognise is kept as text, never refused or dropped; a `wrappers.txt` line only with a reason of its own (never `seeded`).
- **Common Proof:** `cargo test --locked -p biomcp --test ratchets content_types` with the ticket's lines gone and `max` lowered; `make schema-generate` leaves no diff after commit; the cases of each touched family; the fast check through `relay ticket check` (the lander runs the landing gate). For a BioData half, `make gate` and one round-trip test per new record.

### C1 (core). BioMCP's own fields in the closing lists carry reasons in the wrapper list. Size S. No BioData half.

- **Outcome:** the 120 entries classed (a) below, plus the mis-flagged `ArticleResolution.Resolved.card`, leave the pending lists and appear in `wrappers.txt` as `Type.field | REASON` lines. Each reason says what BioMCP adds: a request echo, paging, a count it computes, a position or offset, its own declaration or help text, a read state, or an envelope or problem field. `m_drug_regulatory` falls to `max: 6` and `z_closing` to `max: 36`, with `PENDING` lowered to match.
- **Why:** the guard's own instruction for a field that BioMCP adds (`content_types.rs:485-486`): "if BioMCP adds it, add the line `{exception} | REASON` to wrappers.txt". Families A, C, D, F, G, J, K, L and M did exactly this for their own lines (1443, 1445, 1446, 1448, 1449, 1459, 1460, 1461, 1462).
- **Starts from:** the (a) lines below with their reasons; the existing reasons in `wrappers.txt` for the same kind of field, for example `DrugApprovals.order` ("the order BioMCP presents submissions in"), `Signals.unpublished`, `DrugSafetySignalPage.unread_quarters` and `fda_510k/counts.rs::ProductCodes.limit_reached`.
- **Keeps:** no code change and no reply change. A line moves only when the field holds only what BioMCP adds.
- **Proof:** the content-type ratchet; `scripts/check-paths.json` already sends a list-only change to the ratchets stage (1483).
- **Disagrees with 1462 on four lines:** `Signals.unread` and `DrugSafetySignalPage.unread_quarter_ids` are quarters BioMCP failed to read, in BioMCP's own spelling `Q{n} {year}` (`fda_signals/archive.rs:126`). The two eEML `hidden` flags are computed by BioMCP from the page (`who_eml/search.rs:33`) and never appear in reply JSON. The ticket says so in its report.
- **Touches:** `crates/biomcp/tests/ratchets/content_types/wrappers.txt`, both pending lists, `content_types.rs` `PENDING`.

### C2 (core + BioData). Drug replies hold BioData for their last publisher fields. Size M (BioData half S).

- **Outcome:** `DrugFdaCandidate`, `DrugFdaSupplementPurpose::Unavailable`, `DrugSafetySignalPage`, `DrugLabelExcerpt` and `DrugLabelPart` hold BioData values in place of the 7 fields below, with reply JSON unchanged:
  - `DrugLabelPart` flattens the `biodata::DrugLabelOutline` it now takes apart (`drug/sections.rs:216-226`).
  - The candidate flattens a BioData Drugs@FDA application summary.
  - The unavailable letter flattens a BioData letter reference.
  - The signals page holds a BioData record of FDA's caveat.
  - The excerpt flattens a BioData table context.
- **BioData half:**
  - In `drug::regulatory::fda`: `DrugFdaApplication` (the brand shared by all products, beside the existing product, latest-submission and original-approval records) and a letter reference `{ document_id, url }`, which `DrugFdaLetterPurpose` may flatten.
  - In `drug::regulatory::notices`: a record of FDA's quarterly-report caveat (for example `DrugSafetySignalReport { caution }`).
  - In `drug::label`: `DrugLabelTableContext { table_caption, table_header }`.
  - All of these only add, so the half lands with a notice.
- **Why:** family M's follow-up named in 1462 ("the ten that hold a publisher's value stay on `pending/m_drug_regulatory.txt` ... for the follow-up"), plus the two drug-label fields left on the closing list.
- **Starts from:** 1462's report; 1487's `fda_signals::to_signals` conversion (it should fill the caveat); 1452's `DrugLabelPassage` precedent for context above a match; BioData `drug/regulatory/fda.rs`, `notices.rs` and `drug/label.rs`.
- **Keeps:** the common keeps; `biomcp.drug-*` reply schema IDs (a major version rises only where `make schema-release-check` says so). Field order inside `DrugLabelPart` may move.
- **Proof:** the common proof; the drug cases (`tests/cases/drug*`); `cargo run -p biodata-convert-example -- fda-safety-signals ...` shows the caveat.
- **Touches:** `crates/biomcp-types/src/drug/{fda.rs,safety_signal.rs,label_find.rs,sections.rs}`, `crates/biomcp-adapters/src/drugsfda/map.rs`, `crates/biomcp-query/src/drug/signals.rs` and the label-find builder.
- **Lines:** 3 in `m_drug_regulatory`, 4 in `z_closing`.

### C3 (core + BioData). Publisher release dates, registry versions, source timestamps and source record IDs are BioData values. Size M (BioData half S).

- **Outcome:**
  - `SyncResult.data_date`, `SourceNotice::RequestGuidance.data_date`, `SourceNotice::RegistryRelease.data_date` and the three Purple Book `release_month` fields hold one BioData release-date value that keeps the publisher's text as written.
  - `RegistryVersion` is a BioData release-version value.
  - The two checked timestamp value types (`SourceTimestampValue`, `SourceLocalTimestampValue`) are BioData values, re-exported under their present names, as `PartialDate` and `TrialUploadTime` already live in BioData.
  - `SourceRecord` flattens the existing `biodata::Identifier<Text>` beside its `url`.
  - Reply JSON is unchanged.
- **BioData half:**
  - Beside `source_release.rs`: a release-date and a release-version value, text kept as stated (so an unknown format is kept, not refused).
  - The two timestamp values move in with their present checks.
  - Nothing is needed for `Identifier`.
  - **PM decision to record in the ticket:** whether to use these values, which keep JSON, or `SourceRelease` itself. `SourceRelease` changes keys (`data_date` becomes `updated`) and turns `registry_version` into an object. I recommend the values: Ian ruled out any backwards-compatibility duty before 1.0, but re-recording sync receipts and every guidance notice buys nothing.
- **Why:** these are what a publisher states about its own release. BioData already models that (`SourceRelease`: "A publisher's database release number and date, apart from record data and retrieval time"). 1462 judged the Purple Book month a publisher value.
- **Starts from:** BioData `source_release.rs` and `trial_upload_time.rs`; core `response/source.rs`, `response/gene.rs` (`SyncResult` only), `response/section.rs`, `response/source_timestamp/`, `drug/purple_book.rs`, `drug/purple_book_product.rs`; adapters `purple_book/read.rs`, `bundle_mapping.rs:63` and the six other `SyncResult` builders (`gencc.rs`, `cbioportal/studies/mod.rs`, `clingen/mod.rs`, `fda_signals/sync.rs`, `gtr/bundle.rs`, `hgnc/mod.rs`); the `data_date: Some(..)` sites (about 17; the roughly 80 `data_date: None` sites need no edit).
- **Keeps:** the common keeps; the timestamp checks exactly as today.
- **Proof:** the common proof; the sync and drug Purple Book cases; one case with a dataset date in a form BioMCP does not parse, showing it kept as text.
- **Lines:** 3 in `m_drug_regulatory`, 7 in `z_closing`.

### C4 (core + BioData). Count keys and trial documents hold BioData values. Size M (BioData half S).

- **Outcome:**
  - `DiagnosticProductCodeCount` holds a BioData product-code count, as `FaersReactionCount` did for FAERS reactions (family A).
  - `TrialSiteCount` flattens the existing `biodata::TrialLocation` beside BioMCP's `trials` count.
  - `PgxPhenotypeRows.phenotype` and the CPIC adapter's `PhenotypeList.phenotypes` hold a BioData PGx phenotype value.
  - `TrialDocumentText.version` comes from BioData's `TrialDocument` (a new optional cover version).
  - `TrialDocumentSaveQuery`, a pure echo of what the caller typed, moves out of `response/` to a request place and is listed as `request`.
  - Reply JSON is unchanged. Each count type stays an `aggregate` wrapper; only its publisher-valued key changes type.
- **BioData half:**
  - In `diagnostic`: `DeviceProductCodeCount { product_code, count }`.
  - In `pgx`: a `PgxPhenotype` text value, optionally used by `CpicRecommendation.phenotypes`. Changing that existing field is ordered by BioData's PM; using the value only in a new count record is additive.
  - In `trial_publications`: `TrialDocument` gains an optional cover version, which is additive.
- **Why:** each key is a publisher's wording (FDA product code, CPIC phenotype, registry facility, city and country, the protocol's printed version). Plan section 1 kept these types as aggregates, which still holds: the wrapper keeps BioMCP's counts and holds the BioData value.
- **Starts from:** `response/diagnostic_counts.rs`, `fda_510k/counts.rs`, `response/trial.rs` (`TrialSiteCount` only), the site-count builder in `biomcp-query/src/trial/`, `pgx/response.rs`, `cpic/phenotypes.rs`, `response/trial_document.rs`, `content_types.rs:29-35` (`REQUEST_PLACES`); BioData `trial_sites.rs`, `trial_publications.rs`, `pgx/cpic.rs`, `adverse_event` for `FaersReactionCount`.
- **Keeps:** the common keeps. The site-count schema offers only facility, city and country, not every `TrialLocation` field: 1468 narrowed row schemas when a flattened record advertised fields the reply never fills.
- **Proof:** the common proof; the diagnostic, trial and pgx cases.
- **Lines:** 10 in `z_closing`.

### C5 (core + BioData). Variant normalization, author lists, supplement sheets and adapter helpers leave the closing list. Size M (BioData half S).

- **Outcome:**
  - The adapters' `sheet::Sheet` and `sheet::Row` carry BioData's existing `SupplementSheet` and `SupplementSheetRow`, which the article reply already holds (1468).
  - `AuthorPublication.authors` flattens a BioData author-list record (key stays `authors`).
  - `VariantGetQuery` moves out of `response/` to a request place and is listed as `request`.
  - `CurationLookup::Expanded.root` holds the BioData disease identifier type.
  - `NativeText` is `pub(crate)`. Its module is private (`biomcp-adapters/src/lib.rs:27`), so it becomes an exempt row; if the compiler refuses because an exported type names it, one `wrappers.txt` line says it is BioData `Text`.
  - The 7 normalization fields are settled by the PM decision below.
  - `EvidenceParagraph.markdown` holds a BioData value for a slice of an article paragraph's text, flattened so the key stays `markdown` (added in C1's review).
- **PM decision to record before starting (the (d) question):** is a normalizer's answer content or a trace? The answer is the normalized and corrected HGVS, the mapping rows and VariantValidator's transcript fits. Content would mean a BioData `variant` record. A trace of how BioMCP resolved the caller's notation is what plan section 1 says ("`NormalizationResult`, `NormalizationField`, `NormalizationMessage`, `TranscriptFit` ...: name-resolution traces").
  - I recommend content: the values are the service's statements about a variant, and the fields are already BioData `SourceText`. That needs a new BioData record such as `variant::HgvsNormalization` (normalized, corrected, the resolved description, mapping and version rows, transcript fits), flattened so JSON is unchanged.
  - If the PM keeps plan section 1's ruling, the 7 lines go to `wrappers.txt` as `name-resolution` with that reason, and C5 shrinks.
  - The message category and code, and the two totals, are (a) either way and leave in C1.
- **BioData half:** the author-list record in `article` or `author` (names as `Text`, the same type BioData's own `Article.authors` uses by default); `variant::HgvsNormalization` if the PM decides for content; a paragraph-text value beside BioData's `ArticleParagraph` for `EvidenceParagraph.markdown`.
- **Starts from:** `adapters/sheet/mod.rs`, `pmc_oa/supplement.rs`, `biomcp-query/src/article/supplement/page.rs` and `page/fragments.rs`; `author/response.rs`, `pubmed/map.rs:130`; `response/variant_normalize.rs`, `mutalyzer/mod.rs`, `variantvalidator/`; `response/variant_query.rs`; `adapters/curation.rs`; `adapters/native_text.rs`; `response/article/evidence.rs` and `biomcp-query/src/article/evidence/text.rs`.
- **Keeps:** the common keeps; supplement page and fragment output byte for byte.
- **Proof:** the common proof; the article supplement, author and `variant normalize` cases.
- **Lines:** 16 in `z_closing` (15 here plus `EvidenceParagraph.markdown`, moved from C1).

### Z-1 (core). Close the guard and correct the records. Size S, unchanged from the plan.

- **Outcome:** as the plan says. `crates/biomcp/tests/ratchets/content_types/pending/` does not exist, the ratchet no longer reads it, and the repo's own records say what is true.
- **Code to delete:**
  - `PENDING` and the `pending` argument of `check_with`.
  - `Lists::pending` and `Lists.pending`, and the pending arms of `listing()`.
  - The exception-file attribution that names a pending list.
  - The proof `pending_lists_only_shrink` (`content_types/proof.rs:141`) and its `FAMILY` constant, and its registration (`tests/ratchets.rs:133-134`).
  - The assertion that names `pending/a_adverse_events.txt` (`scripts/test_check_paths.py:336`).
  - The module comment "every type is a listed wrapper or content waiting to move".
- **Records:** 1393, 1394 and 1396 get one line each naming the completing ticket; neither has one yet. Also `sdlc/plan.md:58` (the October 30 "Record shapes ... live in BioMCP" sentence), `sdlc/planning/architecture.md` section 4, and `ROADMAP.md`.
- **Starts from, Keeps and Proof:** as the plan says. Proof is `make ratchets`, the `git grep -cE '^\s*pub (struct|enum) '` drop, and `make docs-check`.
- **Depends on:** C1 to C5. With every `PENDING` number at 0, the ratchet already passes when the folder is missing (`text()` returns empty), so the deletion is safe in either order.

### Z-2 (BioData). Close the move list. Size S, as in the plan.

- **Outcome:** `sdlc/designs/2026-11-01-neutral-types-left-in-biomcp.md` has no row left in core. Idea `0016-move-the-80-content-types-...` is closed. The README's list of records matches the modules. The workspace version (still `1.0.0` in `Cargo.toml:6`) is set to 1.1.0, and the pinned commit is tagged (decision 7; tags are routine, a crates.io release waits for Ian).
- **Proof:** `make gate`.
- **Depends on:** the BioData halves of C2 to C5 being on BioData main.

### Z-3 (core). Reset the schema baseline at the tag. Size S, as in the plan.

- **Outcome:** `release/schema-baseline.json` (now `source_commit` `454fa3e26`) names the tagged commit and the full schema count, `release/schema-reviews.json` (now 5 keys) is empty, and `release/qualification.md` has the step.
- **Starts from:** `scripts/schema_release.py`, `release/qualification.md:52`, the release ticket, and the lander's pin bump of core to Z-2's tag (`Cargo.toml:41`, which today says `=1.0.0`, plus `Cargo.lock` and `deny.toml`).
- **Proof:** `make schema-release-check` passes on the tag with zero reviews.
- **Depends on:** Z-1 and that pin. Do it last.

## Does moving the (a) entries into `wrappers.txt` match the plan?

Yes. `wrappers.txt` is where the plan puts field exceptions for values BioMCP adds; "zero allow-list entries" means the pending lists. What the plan did not foresee is that judging these lines would fall to the closing tickets.

1. **The plan's rule 4 names the place.** Section 2, rule 4: each wrapper field "must be a BioData type, another listed wrapper, or a plain value ... whose field name is in a short closed list of consumer words ..., or is named as `Type.field | reason` in `wrappers.txt`."
2. **The plan's final state keeps that list.** "How the list shrinks": "The closing ticket deletes the `pending` directory and the code that reads it. The final state is one list, `wrappers.txt`, and rules 1, 2 and 4 for good."
3. **The guard's own failure text says the same** (`content_types.rs:485-486`): "if a publisher states this value, declare it in BioData and hold the BioData type here; if BioMCP adds it, add the line `{exception} | REASON` to wrappers.txt."
4. **"Zero allow-list entries" means the pending lists, not `wrappers.txt`.** Ticket 1468's Outcome: "Family N's pending list is empty ... and `wrappers.txt` holds only fields BioMCP computes."
5. **The plan expected the starting exceptions in `wrappers.txt`, not in a closing list.** Section 2, "Unknown until built": "If it is more than about 150 `Type.field` exceptions, the guard ticket should record them as the starting exceptions and let the family tickets remove their own." The PM's 1437 decision: "record them as starting exceptions in the wrapper list with the reason 'seeded' and let each family ticket remove its own." The ratchet as built refuses a `seeded` field reason ("never `seeded`", `content_types.rs:317-323`). So the guard parked the ones no family owned in `pending/z_closing.txt` instead, "for the closing ticket" (`content_types.rs:42`).
6. **So the plan's Z-1 is too small for this work.** Z-1 is sized S and covers deleting the folder and correcting records; it does not cover judging these 153 lines. C1 to C5 are that work.

The ratchet will accept every (a) line. A field line needs a type already listed as a wrapper (all of these are), a reason that is not empty and does not start with `seeded`, and a field the scan actually flags. If the field is not flagged, the line fails as "no longer needed". The line must also come off the pending list in the same change, or it fails as "listed twice" (`content_types.rs:368-378`). The ratchet puts no limit on which wrapper kinds may carry a field line.

## What the ratchet flags, and what an entry means

- **What it scans.** It reads every struct, enum, alias and naming-macro enum in `crates/biomcp-types/src`, and every `pub` struct and enum in `crates/biomcp-adapters/src`. Non-`pub` adapter types count as wire rows and are exempt (`content_types.rs:21-23`). Every scanned type must be listed once, in `wrappers.txt` (with a kind and a reason) or in one pending list.
- **The field rule.** For each listed wrapper, every field's type is broken into the paths it names, with `Option`, `Box`, `Vec`, `Section`, `Capped`, `Mapped`, `BTreeMap`, `BTreeSet` and `PhantomData` looked through. Each path must be one of:
  - BioData, or one of the transport crates (anything under `biodata::`, `biomcp_fetch::` or `biomcp_decode::`, or a name imported from them);
  - a listed type;
  - a non-`pub` adapter row;
  - one of the wrapper's own generic parameters;
  - a plain value (`bool`, integers, `String`, `str`, `Text`, `Markdown`, `SourceText`, `FiniteNumber`) whose field name is in `CONSUMER_WORDS` (`content_types.rs:68-69`), or any plain field of a `request` or `local` type in its allowed places.
- **What an entry means.** A pending field line names one `Type.field` that breaks this rule and has not yet been judged. In `wrappers.txt`, the same line plus a reason means BioMCP adds the value.
- **Two quirks that explain several entries:**
  - `Text` and `SourceText` count as plain even though they are BioData types (`PLAIN`, `content_types.rs:65-66`). A field holding `biodata::SourceText` is therefore judged by its name, which is why the normalization fields are flagged.
  - Generic arguments are scanned too. That is why `ArticleResolution.Resolved.card` (`Box<Article<Capped<Text>>>`) is flagged, although `Text` there is BioData's own author type.

## Other things the closing should know

- **708 wrapper type lines still give a `seeded: ...` reason.** The ratchet refuses `seeded` only on field lines, so these pass. The plan seeded type lines from the classification with group reasons, so this does not block anything. If "zero allow-list entries" is meant to cover them too, that is a separate decision for the PM; I recommend leaving them.
- **Precedents disagree on count keys.** `PathwayNamespaceCount.namespace` (family F) sits in `wrappers.txt` as an aggregate key, while family A moved the FAERS reaction-count key into BioData (`FaersReactionCount`). C4 follows family A. Whether to revisit the pathway line is a PM choice outside the 163.
- **Plan section 1 conflicts with C4 and C5.** It filed `TrialSiteCount`, `DiagnosticProductCodeCount(s)` and the normalization types as wrappers. C4 keeps the count types as wrappers and moves only their publisher-valued keys. C5 asks the PM to confirm or reverse the normalization ruling.

## Every entry

Each line gives the entry (crate shortened to `types/` or `adapters/`, path under `src/`), its class, the ticket that clears it, and the reason.

### `pending/m_drug_regulatory.txt` (10)

- `adapters/fda_signals/read.rs::Signals.unread` — **(a)** C1 — FDA quarters BioMCP failed to read, spelled by BioMCP as `Q{n} {year}` (`fda_signals/archive.rs:126`): read status, like `Signals.unpublished` already in wrappers.txt. 1462 filed it as a publisher value; the failure and the spelling are BioMCP's.
- `adapters/purple_book/read.rs::SnapshotSearch.release_month` — **(b)** C3 — FDA's Purple Book release month (`purple_book/decode.rs:33` labels the release's month): what the publisher states about its release. Same BioData release-date value as `SyncResult.data_date` (see C3); JSON unchanged.
- `adapters/who_eml/read.rs::Listings.hidden` — **(a)** C1 — BioMCP's read state: the eEML page counted matches but rendered none (`who_eml/search.rs:33`); only triggers scope guidance (`biomcp-query/src/drug/who_eml.rs:22`), never in reply JSON. 1462 filed it as publisher value.
- `adapters/who_eml/search.rs::SearchResults.hidden` — **(a)** C1 — Same flag as `Listings.hidden`, computed by BioMCP from the page.
- `types/drug/fda.rs::DrugFdaCandidate.name` — **(b)** C2 — FDA brand wording shared by all products (`drugsfda/map.rs:49-60`): a summary of publisher values, like BioData's `PurpleBookProduct`. New BioData `DrugFdaApplication` summary (name, with the existing latest/original submission records) in `drug::regulatory::fda`, flattened.
- `types/drug/fda.rs::DrugFdaSupplementPurpose.Unavailable.document_id` — **(b)** C2 — Drugs@FDA's own document identifier for the linked letter. Existing BioData `DrugFdaDocument` (id, url) flattened into `Unavailable`; JSON key `document_id` becomes `id` unless BioData adds a letter-reference record keeping the name.
- `types/drug/purple_book.rs::DrugPurpleBookPage.release_month` — **(b)** C3 — Same release month as `SnapshotSearch`; same BioData release-date value.
- `types/drug/purple_book_product.rs::DrugPurpleBookProducts.release_month` — **(b)** C3 — Same release month as `SnapshotSearch`; same BioData release-date value.
- `types/drug/safety_signal.rs::DrugSafetySignalPage.caution` — **(b)** C2 — FDA's own caveat, copied verbatim into a constant (`biomcp-query/src/drug/signals.rs:9`). New BioData record in `drug::regulatory::notices` (for example `DrugSafetySignalReport { caution }`), built by the signals conversion.
- `types/drug/safety_signal.rs::DrugSafetySignalPage.unread_quarter_ids` — **(a)** C1 — Same as `Signals.unread`: quarters BioMCP failed to read, BioMCP's spelling; sits beside `unread_quarters`, already in wrappers.txt.

### `pending/z_closing.txt` (153)

- `adapters/allele_registry/mod.rs::Resolution.Rejected.0` — **(a)** C1 — The registry's refusal of the caller's notation: a name-resolution outcome, never stored as a fact about a variant.
- `adapters/cpic/phenotypes.rs::PhenotypeList.phenotypes` — **(b)** C4 — CPIC's phenotype wording per recommendation row (BioData already holds it as `Box<str>` inside `CpicRecommendation.phenotypes`). New BioData `pgx` value `PgxPhenotype` (text), used by the CPIC records and this list.
- `adapters/cpic/phenotypes.rs::PhenotypeList.rows` — **(a)** C1 — Rows BioMCP counted (aggregate).
- `adapters/cpic/read.rs::Page.consumed` — **(a)** C1 — Native rows BioMCP consumed before refusals: paging.
- `adapters/curation.rs::CurationLookup.Expanded.descendants` — **(a)** C1 — The lowercase CURIE set BioMCP built to match against: a request plan, never in JSON.
- `adapters/curation.rs::CurationLookup.Expanded.root` — **(c)** C5 — A MONDO identifier held as `&str` beside `exact: &DiseaseId`; hold the BioData identifier type and the flag goes. Adapter-internal, no JSON.
- `adapters/curation.rs::CurationLookup.TitlePrefix.0` — **(a)** C1 — The caller's title prefix: request.
- `adapters/decl.rs::Guidance.deadline` — **(a)** C1 — BioMCP's reviewed deadline text for a source: BioMCP's declaration.
- `adapters/decl.rs::Guidance.quota` — **(a)** C1 — BioMCP's admission text: declaration.
- `adapters/decl.rs::KeyDecl.order` — **(a)** C1 — BioMCP's discovery order.
- `adapters/decl.rs::KeyDecl.suffix` — **(a)** C1 — BioMCP's key-command help text.
- `adapters/decl.rs::KeyDecl.word` — **(a)** C1 — BioMCP's command word.
- `adapters/decl.rs::SourceDecl.discovery_aliases` — **(a)** C1 — Names BioMCP uses in its command descriptions: source identity.
- `adapters/decl.rs::SourceDecl.display` — **(a)** C1 — Source display name BioMCP declares: source identity.
- `adapters/decl.rs::SourceDecl.registry_order` — **(a)** C1 — BioMCP's order.
- `adapters/decl/bundle.rs::BundleDecl.help` — **(a)** C1 — BioMCP's command help.
- `adapters/decl/bundle.rs::BundleDecl.name` — **(a)** C1 — BioMCP's command word.
- `adapters/decl/bundle.rs::BundleDecl.order` — **(a)** C1 — BioMCP's order.
- `adapters/decl/bundle.rs::BundleReply.Standard.1` — **(a)** C1 — Whether BioMCP's local catalog is stale: status.
- `adapters/decl/probe.rs::Probe.Get.0` — **(a)** C1 — BioMCP's health-probe endpoint.
- `adapters/decl/probe.rs::Probe.Get.1` — **(a)** C1 — BioMCP's fixed probe parameters.
- `adapters/decl/probe.rs::Probe.GraphQl.0` — **(a)** C1 — BioMCP's probe query.
- `adapters/mutalyzer/mod.rs::Resolution.Rejected.0` — **(a)** C1 — Mutalyzer's validation codes for the caller's input: name-resolution outcome.
- `adapters/native_positions.rs::NativePositions.indexes` — **(a)** C1 — Positions BioMCP records when it drops a member.
- `adapters/native_text.rs::NativeText.0` — **(c)** C5 — Mis-flag: a newtype over BioData `Text` (BioMCP's line-joining on admit), in a private module (`mod native_text;`, `lib.rs:27`) and used only inside the adapters. Make it `pub(crate)` (then it is an exempt row) if the compiler allows; otherwise one wrappers.txt line saying it is BioData `Text`.
- `adapters/native_window.rs::NativeWindow.received` — **(a)** C1 — Rows received: paging.
- `adapters/openfda.rs::NamePageError.Gap.0` — **(a)** C1 — BioMCP's fixed guidance text.
- `adapters/pdf/embedded.rs::Embedded.page_starts` — **(a)** C1 — Byte offsets BioMCP computes: text window.
- `adapters/pdf/embedded.rs::Embedded.pages` — **(a)** C1 — Page count of a PDF BioMCP read: text window.
- `adapters/pdf/embedded.rs::Embedded.private_symbol` — **(a)** C1 — BioMCP's reader state.
- `adapters/pdf/text.rs::DownloadedText.can_save` — **(a)** C1 — BioMCP's download-limit state.
- `adapters/quota_policy.rs::SourcePolicy.citation` — **(a)** C1 — BioMCP's policy citation: declaration.
- `adapters/registry/component.rs::Component.name` — **(a)** C1 — Component name BioMCP declares: source identity.
- `adapters/registry/records.rs::RecordDeclaration.display_name` — **(a)** C1 — Display name BioMCP declares for a record kind: source identity.
- `adapters/registry/records.rs::RecordDeclaration.template` — **(a)** C1 — BioMCP's verified URL template: declaration.
- `adapters/sheet/mod.rs::Row.cells` — **(b)** C5 — Cells of a publisher's supplementary spreadsheet. Existing BioData `SupplementSheetRow` (`article/files.rs:91`, `cells: Box<[SourceText]>`), which the article reply already ends up holding (1468).
- `adapters/sheet/mod.rs::Row.number` — **(b)** C5 — The file's own row number: `SupplementSheetRow.row`.
- `adapters/sheet/mod.rs::Sheet.name` — **(b)** C5 — The sheet's own name: existing `SupplementSheet.name`.
- `adapters/variantvalidator/fit.rs::FitQuery.transcripts` — **(a)** C1 — The transcripts BioMCP chose to try: request.
- `adapters/variantvalidator/mod.rs::Resolution.rejected` — **(a)** C1 — The service's warning flag that refuses the caller's input: status.
- `types/author/response.rs::AuthorLiterature.identity_resolution` — **(a)** C1 — A fixed BioMCP statement (`biomcp-query/src/author/literature.rs:152`).
- `types/author/response.rs::AuthorPage.matching_records` — **(a)** C1 — Provider's match total for the query: paging.
- `types/author/response.rs::AuthorPublication.authors` — **(b)** C5 — Author names the citation source states. BioData record for a paper's author list (new in `article` or `author`, names as `Text`, as BioData's own `Article.authors` default is `Box<[Text]>`), flattened so the key stays `authors`.
- `types/author/response.rs::AuthorPublication.authors_omitted` — **(a)** C1 — Names BioMCP left out: cap count.
- `types/author/response.rs::OrcidWorks.observed_groups` — **(a)** C1 — Groups BioMCP counted in the reply.
- `types/drug/label_find.rs::DrugLabelExcerpt.table_caption` — **(b)** C2 — The label table's own caption. BioData `drug::label` gains it (beside `DrugLabelPassage.heading`, the 1452 precedent for context above a match).
- `types/drug/label_find.rs::DrugLabelExcerpt.table_header` — **(b)** C2 — The label table's own column headings; same BioData record as the caption.
- `types/drug/label_find.rs::DrugLabelMatches.matched` — **(a)** C1 — BioMCP's match result.
- `types/drug/label_find.rs::DrugLabelMatches.total_matches` — **(a)** C1 — Occurrences BioMCP counted.
- `types/drug/sections.rs::DrugApprovalsPart.order` — **(a)** C1 — Same field as `DrugApprovals.order`, already in wrappers.txt ("the order BioMCP presents submissions in").
- `types/drug/sections.rs::DrugLabelPart.label_section` — **(a)** C1 — Echo of the requested heading.
- `types/drug/sections.rs::DrugLabelPart.recent_major_changes` — **(c)** C2 — Copied out of BioData's `DrugLabelOutline` (`drug/sections.rs:216-226`). Hold `#[serde(flatten)] outline: biodata::DrugLabelOutline`; keys unchanged (order within the part may move).
- `types/drug/sections.rs::DrugLabelPart.sections` — **(c)** C2 — Same copy of `DrugLabelOutline.sections`.
- `types/pgx/response.rs::PgxPhenotypeRows.phenotype` — **(b)** C4 — CPIC phenotype wording as the facet key: the BioData `PgxPhenotype` value above (or a `PgxPhenotypeCount` record, as `FaersReactionCount`).
- `types/pgx/response.rs::PgxPhenotypeRows.rows` — **(a)** C1 — Rows BioMCP counted.
- `types/pgx/response.rs::PgxSearchHeader.drug` — **(a)** C1 — Echo of the selected drug name.
- `types/response/article/evidence.rs::ArticleRecommendations.scope` — **(a)** C1 — A fixed BioMCP statement (`biomcp-query/src/article/recommend.rs:45`).
- `types/response/article/evidence.rs::CitationContexts.source_cursor` — **(a)** C1 — Paging cursor.
- `types/response/article/evidence.rs::EvidenceContext.character_offset` — **(a)** C1 — Offset BioMCP computes: text window.
- `types/response/article/evidence.rs::EvidenceContext.position` — **(a)** C1 — Position BioMCP computes: text window.
- `types/response/article/evidence.rs::EvidenceParagraph.character_offset` — **(a)** C1 — Offset: text window.
- `types/response/article/evidence.rs::EvidenceParagraph.markdown` — **(b)** C5 — A verbatim slice of the paragraph's Markdown as the article states it: the publisher's text, though BioMCP picks the slice. Hold a BioData value for paragraph text (BioData's `ArticleParagraph` already holds the whole paragraph's `markdown`), flattened so the key stays `markdown`. Classed (a) at first; reclassed in C1's review.
- `types/response/article/evidence.rs::EvidenceParagraph.part` — **(a)** C1 — Outline position: text window.
- `types/response/article/evidence.rs::EvidenceParagraph.position` — **(a)** C1 — Position: text window.
- `types/response/article_cards.rs::ArticleResolution.Resolved.card` — **(c)** C1 — Mis-flag: the scan reads the `Text` in `Article<Capped<Text>>`, which is BioData's own author type (`biodata::Article<A = Box<[Text]>>`) under BioMCP's cap. One wrappers.txt line saying so; no code.
- `types/response/diagnostic_counts.rs::DiagnosticProductCodeCount.product_code` — **(b)** C4 — FDA's product code as openFDA's count-facet key. New BioData `DeviceProductCodeCount` in `diagnostic` (as `FaersReactionCount` for FAERS reactions, family A), or a product-code value type.
- `types/response/diagnostic_counts.rs::DiagnosticProductCodeCounts.limit_reached` — **(a)** C1 — Paging state of BioMCP's count request (the adapter's twin is already in wrappers.txt).
- `types/response/diagnostic_counts.rs::DiagnosticProductCodeCounts.sum` — **(a)** C1 — BioMCP's sum.
- `types/response/diagnostic_counts.rs::DiagnosticProductCodeCounts.sum_matches_total` — **(a)** C1 — BioMCP's check.
- `types/response/diagnostic_counts.rs::DiagnosticProductCodeCounts.without_product_code` — **(a)** C1 — Aggregate (adapter twin already in wrappers.txt).
- `types/response/envelope.rs::Envelope.absent` — **(a)** C1 — IDs the caller asked for that were not found: envelope.
- `types/response/envelope.rs::Envelope.fields` — **(a)** C1 — Echo of `--fields`: envelope.
- `types/response/envelope.rs::Envelope.schema` — **(a)** C1 — BioMCP's schema ID: envelope.
- `types/response/error/envelope.rs::ErrorDetail.option` — **(a)** C1 — Rejected option name: error envelope.
- `types/response/error/envelope.rs::ErrorDetail.unplaced` — **(a)** C1 — Caller's unplaced `--fields` names: error envelope.
- `types/response/error/envelope.rs::ErrorDetail.valid_values` — **(a)** C1 — BioMCP's accepted values: error envelope.
- `types/response/error/envelope.rs::ErrorDetail.valid_values_by_source` — **(a)** C1 — BioMCP's accepted labels per source: error envelope.
- `types/response/error/envelope.rs::ErrorDetail.value` — **(a)** C1 — Echo of the rejected value: error envelope.
- `types/response/error/envelope.rs::ErrorEnvelope.cache_path` — **(a)** C1 — Local cache file path: local.
- `types/response/error/wire_message.rs::NamedOption.0` — **(a)** C1 — An option name in BioMCP's error text.
- `types/response/gene.rs::GenePage.clingen_regions_matched` — **(a)** C1 — Count BioMCP reports for its search.
- `types/response/gene.rs::GenePage.regions_total` — **(a)** C1 — Total before BioMCP's cap of 50.
- `types/response/gene.rs::SyncResult.data_date` — **(b)** C3 — The publisher's dataset date, kept as written. A BioData release-date value beside the existing `SourceRelease` (`source_release.rs`), holding the text as stated so JSON is unchanged; or `SourceRelease` itself if the key may change.
- `types/response/gene.rs::SyncResult.downloaded_bytes` — **(a)** C1 — Bytes BioMCP downloaded.
- `types/response/gene.rs::SyncResult.duplicate_identities` — **(a)** C1 — Count BioMCP computes.
- `types/response/gene.rs::SyncResult.etag` — **(a)** C1 — HTTP validator BioMCP keeps to re-check its copy: snapshot identity.
- `types/response/gene.rs::SyncResult.last_modified` — **(a)** C1 — HTTP validator: snapshot identity.
- `types/response/gene.rs::SyncResult.native_rows` — **(a)** C1 — Rows BioMCP examined.
- `types/response/gene.rs::SyncResult.rows` — **(a)** C1 — Rows BioMCP imported.
- `types/response/packet.rs::ReplyData.PoolError.mismatch` — **(a)** C1 — BioMCP's snapshot check.
- `types/response/page.rs::PoolInfo.created` — **(a)** C1 — Snapshot time: paging.
- `types/response/page.rs::PoolInfo.expires` — **(a)** C1 — Snapshot expiry: paging.
- `types/response/page.rs::PoolInfo.id` — **(a)** C1 — Snapshot ID: paging.
- `types/response/page.rs::PoolInfo.size` — **(a)** C1 — Snapshot size: paging.
- `types/response/pdf.rs::PdfText.pages` — **(a)** C1 — Page count of a PDF BioMCP read: text window.
- `types/response/pdf.rs::PdfText.private_symbol` — **(a)** C1 — BioMCP's reader state, `#[serde(skip)]`.
- `types/response/pdf.rs::PdfTextHit.fragment` — **(a)** C1 — Fragment index: text window.
- `types/response/problem.rs::Problem.field` — **(a)** C1 — BioData field name in a problem: envelope.
- `types/response/problem.rs::Problem.record` — **(a)** C1 — Record key in a problem: envelope.
- `types/response/section.rs::SourceRecord.id` — **(b)** C3 — A publisher identifier with its namespace. Existing BioData `Identifier<Text>` (`source_identifier.rs`, namespace and id) flattened beside `url`; keys unchanged.
- `types/response/source.rs::CopyReceipt.revision` — **(a)** C1 — Content revision of BioMCP's retained copy: snapshot identity.
- `types/response/source.rs::RegistryVersion.0` — **(b)** C3 — The registry's stated version (an alias of `Text`). A BioData release-version value (or `SourceRelease.version`, which turns the JSON string into an object).
- `types/response/source.rs::SourceNotice.ConditionWordMismatch.message` — **(a)** C1 — BioMCP's notice text.
- `types/response/source.rs::SourceNotice.DrugNameSearch.message` — **(a)** C1 — BioMCP's notice text.
- `types/response/source.rs::SourceNotice.DrugNameSearch.names` — **(a)** C1 — Names BioMCP searched: name-resolution trace.
- `types/response/source.rs::SourceNotice.GraphTruncated.fallback` — **(a)** C1 — A BioMCP command.
- `types/response/source.rs::SourceNotice.LitvarRsidHint.message` — **(a)** C1 — BioMCP's guidance.
- `types/response/source.rs::SourceNotice.NotFoundWords.words` — **(a)** C1 — The caller's words PubMed did not index: status of the request.
- `types/response/source.rs::SourceNotice.PubmedWarning.name` — **(a)** C1 — PubMed's warning about the caller's query: request status, not a fact about a biomedical thing.
- `types/response/source.rs::SourceNotice.PubmedWarning.phrases` — **(a)** C1 — The query phrases the warning names: request status.
- `types/response/source.rs::SourceNotice.RegistryRelease.data_date` — **(b)** C3 — The registry's stated release date: the same BioData release-date value.
- `types/response/source.rs::SourceNotice.RegistryRelease.message` — **(a)** C1 — BioMCP's description.
- `types/response/source.rs::SourceNotice.RequestGuidance.data_date` — **(b)** C3 — The publisher's dataset date: the same BioData release-date value.
- `types/response/source.rs::SourceNotice.RequestGuidance.message` — **(a)** C1 — BioMCP's reviewed guidance.
- `types/response/source.rs::SourceNotice.RequestGuidance.retry_after_seconds` — **(a)** C1 — BioMCP's admission timing.
- `types/response/source.rs::SourceNotice.VariantSearch.codon` — **(a)** C1 — Spellings BioMCP generated: name-resolution trace.
- `types/response/source.rs::SourceNotice.VariantSearch.message` — **(a)** C1 — BioMCP's notice text.
- `types/response/source.rs::SourceNotice.VariantSearch.spellings` — **(a)** C1 — Spellings BioMCP searched: name-resolution trace.
- `types/response/source.rs::SourceOutcome.retrieved_count` — **(a)** C1 — Count BioMCP retrieved.
- `types/response/source.rs::SourceOutcome.term` — **(a)** C1 — The search term BioMCP sent: request.
- `types/response/source_timestamp/local.rs::SourceLocalTimestampValue.0` — **(b)** C3 — A checked timestamp notation as the publisher wrote it. Move the value type to BioData (as `PartialDate` and `TrialUploadTime` live there), with `SourceTimestamp`, `SourceDateTime` and `SourceUpdated`.
- `types/response/source_timestamp/value.rs::SourceTimestampValue.0` — **(b)** C3 — Same: an RFC 3339 notation kept as the publisher wrote it; BioData value type.
- `types/response/status.rs::Incomplete.at` — **(a)** C1 — JSON pointer into the reply: status.
- `types/response/step.rs::Step.args` — **(a)** C1 — Next-step arguments: envelope.
- `types/response/step.rs::Step.options` — **(a)** C1 — Next-step options: envelope.
- `types/response/trial.rs::TrialPage.attribution` — **(a)** C1 — Credit line BioMCP writes (`biomcp-query/src/trial/get.rs:381,390`); family K filed the same "fixed attribution" in wrappers.txt (1460).
- `types/response/trial.rs::TrialParameter.name` — **(a)** C1 — A parameter BioMCP sent: request.
- `types/response/trial.rs::TrialParameter.value` — **(a)** C1 — A parameter value BioMCP sent: request.
- `types/response/trial.rs::TrialSiteCount.city` — **(b)** C4 — Registry city. Existing BioData `TrialLocation` (`trial_sites.rs`: facility, city, country) flattened beside BioMCP's `trials` count.
- `types/response/trial.rs::TrialSiteCount.country` — **(b)** C4 — Registry country: same `TrialLocation`.
- `types/response/trial.rs::TrialSiteCount.facility` — **(b)** C4 — Registry facility name: same `TrialLocation` (its `facility` is optional; the count keeps only rows that name one).
- `types/response/trial.rs::TrialSiteCount.trials` — **(a)** C1 — Trials BioMCP counted.
- `types/response/trial.rs::TrialSiteCounts.facilities_total` — **(a)** C1 — Aggregate.
- `types/response/trial.rs::TrialSiteCounts.trials_matched` — **(a)** C1 — Registry match total: paging.
- `types/response/trial.rs::TrialSiteCounts.trials_read` — **(a)** C1 — Trials BioMCP read.
- `types/response/trial_document.rs::TrialDocumentSaveQuery.file` — **(c)** C4 — Misfiled request echo: the `request` kind is refused under `/response` (`content_types.rs:29-35`). Move the type to a request place (for example `query/trial.rs`) and list it as `request`; no JSON change.
- `types/response/trial_document.rs::TrialDocumentSaveQuery.replace` — **(c)** C4 — Same move.
- `types/response/trial_document.rs::TrialDocumentSaveQuery.save` — **(c)** C4 — Same move.
- `types/response/trial_document.rs::TrialDocumentText.version` — **(b)** C4 — The version the protocol PDF prints on its cover. Existing BioData `TrialDocument` (`trial_publications.rs`) gains an optional cover version, or a small record beside it.
- `types/response/variant_normalize.rs::NormalizationField.field` — **(d)** C5 — Provider field name or assembly label of a mapping or version row.
- `types/response/variant_normalize.rs::NormalizationField.value` — **(d)** C5 — Provider's text for that row: often an HGVS description.
- `types/response/variant_normalize.rs::NormalizationMessage.category` — **(a)** C1 — The service's message category about the caller's input: status, like the adapters' rejection codes.
- `types/response/variant_normalize.rs::NormalizationMessage.code` — **(a)** C1 — The service's message code about the caller's input.
- `types/response/variant_normalize.rs::NormalizationResult.corrected` — **(d)** C5 — Service's corrected HGVS description.
- `types/response/variant_normalize.rs::NormalizationResult.hgvs` — **(d)** C5 — Service's transcript description this row resolves.
- `types/response/variant_normalize.rs::NormalizationResult.normalized` — **(d)** C5 — Service's normalized HGVS description.
- `types/response/variant_normalize.rs::NormalizationResult.total_mappings` — **(a)** C1 — Count before BioMCP's paging.
- `types/response/variant_normalize.rs::NormalizationResult.total_messages` — **(a)** C1 — Count before BioMCP's paging.
- `types/response/variant_normalize.rs::TranscriptFit.genomic` — **(d)** C5 — VariantValidator's genomic description.
- `types/response/variant_normalize.rs::TranscriptFit.hgvs` — **(d)** C5 — VariantValidator's transcript description.
- `types/response/variant_query.rs::VariantGetQuery.build_defaulted` — **(c)** C5 — Misfiled request echo under `/response`; move to a request place, list as `request`.
- `types/response/variant_query.rs::VariantGetQuery.dataset` — **(c)** C5 — Same move.
- `types/response_page.rs::page!.distinct_id_total` — **(a)** C1 — Distinct IDs BioMCP counted.

