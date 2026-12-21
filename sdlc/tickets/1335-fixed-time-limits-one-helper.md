# 1335 — fixed-time-limits-one-helper

Status: COMPLETE.
Landed: 773c6de429546f71c20d67ffc7e1008f44cfae90

Milestone: 10

## Outcome

Every fixed time limit in the test code (Rust tests and `#[cfg(test)]` modules, the case runner and its cases, and the Python scripts under `release/`, `scripts/` and `tests/`) is classified as either measuring product behaviour or only waiting on the machine. Machine waits go through one shared helper per language, scaled to load in one documented way. Product limits stay fixed and run under load in the stress catalog (`make stress`). A busy build machine can no longer fail a batch gate through a machine wait.

## Why

Root cause analysis (coordinator, 2026-11-30, per `skills/rca.md`). Six tests with a fixed time limit failed under load in one week, each fixed one at a time: 1246 (native child cancel, `runner.wait(timeout=15)`), 1250 (article search budget), 1257 (gene resolution budget), 1279 (drug-name slow lookup and HTTP framing deadlines), 1329 (hosted surface case, EAGAIN under load) and 1334 (`release/test_mutations.py` helper `call`, `timeout=15`, pm job j51150 in the 1282 review). The 1290 review (2026-12-01) found a seventh: `store::privacy_tests::public_stores_remain_shared_and_legacy_licensed_rows_require_ownership` (`crates/biomcp-query/src/store/privacy_tests.rs:164`) failed with `Error: Busy` in pm job j51097, because the `store()` helper opens each store with a fixed 20-second wall-clock deadline (`privacy_tests.rs:30`) that must cover six further store openings. 0669 and its record `records/2026-11-05-timing-tests-under-load.md` fixed four more earlier.

Why it repeats: each fix changed one test, so the cause stayed. The test code has no single way to say "wait for the machine", so every author picks a number; the guidance in `docs/development.md:7` sets its own fixed floor (15 seconds), and that floor is the limit that failed in 1246 and 1334; and nothing stops a new bare limit from being added. A rough count on main finds about 500 duration literals in Rust test files and about 90 timeouts or sleeps in the Python scripts; most are simulated-clock delays, which the audit records and leaves alone.

## Proof

- Proof: an audit table (in the ticket's review) that lists every real-time limit with its file and line, and says product limit or machine wait, with the reason. Each machine wait calls the shared helper. The helper's scaling is one named, configurable default, documented once in `docs/development.md`, replacing the fixed 15-second floor there. Each product limit has a `make stress` entry and passes it at the catalog's load. A cheap check in `make ratchets` fails when test code adds a bare real-time limit outside the helper or the stress-listed product limits, and it fails on a planted bare limit. Run the mutation test that failed in 1334 repeatedly under load. A full docs-check must invoke the same test through the same helper and pass.

## Starts from

- Starts from: `docs/development.md:7-9`, `scripts/cache_process_load.py` (the stress catalog), `release/test_mutations.py:159-161` and `:216`, `crates/biomcp/tests/ratchets/`, and the fixes in 0669, 1246, 1250, 1257 and 1279.

## Keeps

- Keeps: every assertion. Product limits keep their values. Never skip, retry or loosen a test to pass, and never raise a size ceiling or limit in the ratchets.

## Defers

- Defers: 1329's product question (whether the hosted server mishandles a temporary resource error); 1329 stays its own ticket, and this ticket only moves its test's machine waits to the helper.

## Changes

- Changes: test code, the runner, the Python scripts' test helpers, the ratchets, the stress catalog and `docs/development.md`. No product behaviour changes. The work may land in two parts (helper, check and docs first; conversions second) if it grows past one review.

## Order

- Order: lands soon after 1282, ahead of other unstarted tickets, because every flaky machine wait can fail a batch. Supersedes 1334.
