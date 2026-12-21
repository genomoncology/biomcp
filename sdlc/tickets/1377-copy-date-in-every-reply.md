# 1377 — copy-date-in-every-reply

Status: COMPLETE.
Landed: 56c2c3e771e67c4ef645ebba1027fe32d689191d

Milestone: 10

## Outcome

Each contributing copy carries its date into the reply: the original fetch time, the publisher's release or date when it gives one, and the origin (live, cache, bundled or archive), once per copy. Zero-row and fallback answers carry it too. Starting with:

1. The CBER crosswalk: `get drug Kymriah approvals` and the other routes that use the shipped CBER table say the table's capture date (November 28, 2026).
2. HTTP cache: `search pgx --drug warfarin --source cpic`, live or offline, gives the cached reply's acquisition date; the shared source outcome carries an acquisition time where the payload doesn't.
3. FDA safety communications: `get drug <communication-id> --source fda-dsc` that falls back to the shipped index says so and gives the seed date.
4. FDA safety signals: the shipped archive-quarter list carries a collection date, and replies that used it say so.
5. `get study <id>` for a missing cBioPortal study keeps `snapshot.acquired` and the digest of the catalog it searched.
6. An empty Orphadata epidemiology selection names the date of the local copy it searched.
7. Where a release comes from a separate request (ClinicalTrials.gov `/version`, Reactome, Cellosaurus, ChEMBL, Open Targets, OncoKB, ClinVar gene counts), the wording dates the registry check, not the record.

## Why

Mechanism 6 of the [answer-correctness deep analysis](../records/2026-12-02-answer-correctness-deep-analysis.md), ranked sixth. **The analysis says it does not independently block 1.0** for a missing age alone where current data hasn't been shown to differ; unverified negative claims are covered by 1372 and 1376. A live index, a static table, a stored query result and a cached body can all give the same outward source state, so a user can't tell how old an answer is. The analysis's evidence lines: `crates/biomcp-adapters/src/purple_book/cber.tsv:1`, `crates/biomcp-query/src/drug/cber.rs:70–89`, `crates/biomcp-adapters/src/fda_signals/read.rs:70–76,162–179` and `crates/biomcp-fetch/src/cache_request.rs:291–299`.

## Proof

- Proof: regression witnesses on 56f25ca7e. The analysis ran these on the f7ac21c53 candidate and traced the same code at 56f25ca7e; rerun each on 56f25ca7e:
  - `biomcp --replay tests/replies/drug/cber-coverage --disable-sources mychem,chembl,openfda-label get drug Kymriah approvals`: the Purple Book notice has no date.
  - `biomcp --replay tests/replies/pgx/cpic-drug-discovery --case-cache <dir> search pgx --drug warfarin --source cpic --limit 7`, then the same with `--offline`: seven rows, `complete`, no date, release or snapshot key anywhere in the reply, while the cache row's `fetched_at` is 2026-11-28.
- Proof: outside-in CLI and typed-MCP cases for a hit, an empty result, an old retained copy and a shipped fallback.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from: `crates/biomcp-adapters/src/purple_book/cber.rs:26–45`, `purple_book/read.rs:51–69`, `crates/biomcp-query/src/drug/cber.rs:19–45,70–89`, `crates/biomcp-query/src/drug/markets/read.rs:88–105`; `crates/biomcp-fetch/src/cache_request.rs:64–92,149–165,291–300`, `crates/biomcp-fetch/src/call.rs:113–116`, `crates/biomcp-types/src/response/source.rs:22–42`; `crates/biomcp-adapters/src/fda_dsc/read.rs:139–168,172–184`, `fda_dsc/read_map.rs:14–23,46–49`, `crates/biomcp-query/src/drug/dsc.rs:175–186`; `crates/biomcp-adapters/src/fda_signals/archive.rs:16–29`, `fda_signals/archive.json:2–9`; `crates/biomcp-adapters/src/cbioportal/studies/mod.rs:125–134,151–164`, `crates/biomcp-query/src/study/get.rs:125–148`; `crates/biomcp-adapters/src/orphadata/read.rs:85–98`, `orphadata/bundle.rs:43–60,81–85`. Full inventory: analysis section 4, A4.

## Keeps

- Keeps: the existing date types, data-age and retained-snapshot code, reused; routes that already date their seeds (FDA DSC search, withdrawals, Purple Book monthly, DDInter, EMA); explicit snapshot reads.

## Defers

- Defers: the other A4 rows (HGNC, ClinGen, GenCC, GTR, WHO IVD, FDA CDx, WHO PQ and WikiPathways local copies, and the routes that strip cache metadata). The PM files them once the receipt type lands, ordered by measured omissions.

## Changes

- Changes: one receipt type in the types crate, the transport and bundle producers in the fetch crate, the query and serialization owners for the routes above, and their cases.
