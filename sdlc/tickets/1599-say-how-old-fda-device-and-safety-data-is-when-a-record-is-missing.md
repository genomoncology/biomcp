# 1599 — Say how old FDA device and safety data is when a record is missing

Status: COMPLETE.
Landed: 7c7bea5497ae61eaa88f1b7807d71a666890643a

## Outcome

When FDA device or safety data is older than the decision asked about, the reply says how old it is. A request over a size limit gets the corrected command.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- `get diagnostic P240010 regulatory --supplement S006 --source fda-pma` says "FDA PMA has no supplement S006 for P240010". A reviewer found S006 on FDA's own page, decided 2026-12-11; openFDA's copy is dated 2026-12-07. Every setup failed case `alk-nsclc-line` on this supplement. Ticket 1581 fixed searches, not this path.
- FDA safety signal rows omit the "as of" date that FDA prints in the status column's heading. Case `fda-aems-eu-signals` needed it.
- `--limit 100` is refused (the maximum is 50) and `next` offers only help. Agents in two cases hit this three times.

## Starts from

- `crates/biomcp-query/src/diagnostic/pma.rs`, `crates/biomcp-adapters/src/fda_signals/table.rs`, and tickets 1576, 1577 and 1581.

## Decisions

- PM decision 2026-12-19: a missing PMA or supplement reads "not in openFDA's copy dated X; a later decision may not be there yet", with the link to that record on FDA's site. Never say FDA has no such supplement.
- Show the signal status date as FDA states it.
- When a limit is over the maximum, `next` gives the same command with the maximum.

## Proof

- Cases for a missing supplement, a missing PMA, a present one, a signal row with a status date, and an over-limit request over the command line and MCP.

## Defers

- Reading FDA's PMA pages directly. Sharing one read between simultaneous safety signal calls (ticket 1537, set for 1.0.1).

## Report

### Reproduced causes

All three causes in `## Why` reproduced on `origin/main` (`2ff7488ee`, job `m5:2671`):

- `get diagnostic P240010 regulatory --supplement S006 --source fda-pma` returned `absent` with `"FDA PMA has no supplement S006 for P240010..."`, no openFDA dataset date (HTTP 404 in `fda_pma::detail::get` did not call `openfda::date::ensure_empty`), and no link to FDA's PMA page. A missing PMA (`get diagnostic P240099 --source fda-pma`) emitted no copy-date notice or FDA link at all.
- `fda_html::rows` discarded the matched table header row before returning body cells, so `fda_signals::table::decode` omitted the `"as of ..."` date FDA prints in the `Additional Information` column heading on all 74 quarterly reports in `seed.json` and on live FDA pages.
- `grammar::errors::parser_correction` returned `None` on `ErrorKind::ValueValidation`, so over-limit calls like `--limit 100` (max 50) fell through to `next: [help ...]` on both the CLI and MCP.

### What changed

- **FDA PMA missing-record notice & link** (`crates/biomcp-adapters/src/fda_pma/detail.rs`, `map.rs`, `mod.rs`, `crates/biomcp-query/src/diagnostic/pma.rs`): On an empty openFDA PMA detail lookup, `detail::get` now calls `openfda::date::ensure_empty` to reuse a fresh cached dataset date, run one small `limit=1` probe, or disclose an unknown dataset date. `pma::missing_record` formats missing PMA and supplement notices as `"not in openFDA's copy dated X; a later decision may not be there yet"` (or `(dataset date unknown)` when unlearnable) with FDA's official `pma.cfm?ID=...` link via shared `fda_pma::record_url`, while keeping the `supplements` next step for missing supplements and never saying FDA has no such supplement. Updated `tests/cases/diagnostic/pma-declined-records.yaml` step 2 accordingly.
- **FDA safety-signal status date** (`crates/biomcp-adapters/src/fda_html.rs`, `crates/biomcp-adapters/src/fda_signals/table.rs`): Added `fda_html::table` returning the matched header row alongside body rows. `fda_signals::table::decode` extracts FDA's `"as of ..."` heading date (preserving FDA's wording, normalizing `&nbsp;` via `visible()`, and leaving headings without `as of` unchanged) and appends it to each row's `additional_information` (or fills an empty status cell with it), keeping `biodata::DrugSafetySignal` and the 1.0 schema baseline unchanged.
- **Over-limit `next` recovery** (`crates/biomcp/src/grammar/errors.rs`, `crates/biomcp/src/grammar/recovery.rs`): Added `over_limit_correction` + `clamp_limit_arg` for `ValueValidation` failures on `limit`, `section_limit`, and `candidate_limit` strictly above the schema maximum. Re-parses the clamped arguments through the full grammar and `prepare()` (preserving `--fields`, handling tighter section-specific limits like `DrugSectionLimitFifty`, and leaving values below minimum such as `--limit 0` on help). Because typed MCP and single-tool MCP share the grammar and project CLI `next` steps via `followups::project`, all three interfaces emit the corrected maximum-limit call.
- **Proof & release notes** (`crates/biomcp/tests/runner/source_age/fda_record_age.rs`, `crates/biomcp/tests/runner/source_age.rs`, `crates/biodata-convert-example/tests/drug_replies.rs`, `release/notes.md`): Added outside-in proof trials covering present PMA/supplement, missing supplement, missing PMA, unknown-date miss, shipped and live FDA safety-signal status dates, and over-limit CLI / typed MCP / single-tool MCP recovery, plus `to_signals` coverage and a one-line `release/notes.md` entry.

### Deferred

- Reading FDA's PMA pages directly and sharing one read between simultaneous safety signal calls (per ticket `## Defers`).
- A dedicated structured `status_date` field on `biodata::DrugSafetySignal` (kept in `additional_information` to avoid changing the pinned `biodata` crate or recutting the 1.0 schema baseline).
