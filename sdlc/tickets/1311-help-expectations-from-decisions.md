# 1311 — help-expectations-from-decisions

Status: COMPLETE.
Landed: 36c16c1c1cc79a936c8bf9cb251b57cb80d70b95

Milestone: 10

Depends on: 1266
Depends on: 1268
Depends on: 1275

## Outcome

Help-size ceilings encode the 9,000-byte cap ticket 1121 chose, and `scripts/refresh_help_cases.py` no longer overwrites description expectations or sets ceilings from measured output.

From 1313: Ratchet allowances equal measured values and a stale entry fails the ratchet.

From 1314: Case steps that assert a fault as correct are corrected to the right expectation, and every case step that expects `complete` with an empty result also asserts the notice, hint or reason that explains the empty.

## Why

Finding F19 (expectations written from BioMCP's output) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

From 1313: Finding F19 (ratchet slack) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

From 1314: Finding F19 (tests that pin the limit) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- `scripts/refresh_help_cases.py` sets each help ceiling to the measured size plus 15% and overwrites description expectations with the output. The 9,000-byte cap ticket 1121 chose is encoded nowhere. Do not raise the cap; any help over it is shortened.
- (1313) The adapter audit allows `registry.rs` 454 lines where it has 107 and names one file that no longer exists; stale entries never fail. The missing-docs ceiling is 410 against 346 measured. Lower allowances to measured; never raise one.
- (1314) `protein/examples.yaml`: a synthetic reply says EGFR is in complex CPX-715; live it is not. Re-record.
- (1314) `variant/search-shorthand` steps 6 to 8 (`complete`, 0, no notice).
- (1314) `adverse-event/received-counts.yaml` step 13 (`complete`, 0 for a month the publisher has only partly released, while the aggregate is `partial`).
- (1314) Of 75 steps that expect `complete` with an empty result, 29 assert no notice, hint or reason. `drug/ddinter-pair.yaml`, `trial/wider-zero.yaml` and `pathway/wikipathways-missing.yaml` are fixed in 1268, 1266 and 1275.
- (1314) Where the correct expectation needs a product fix not yet ticketed, file it as a new ticket and report it to the PM.
- Merged from 1313, 1314 (coordinator, 2026-11-30): same files or pattern; each folded ticket's outcome, evidence and proof is carried here.

## Proof

- Proof: A test that fails when a help ceiling exceeds 9,000 bytes or when the refresh script rewrites an expectation; `make docs-check` passes.
- Proof: (1313) The ratchet test fails on a stale entry and on slack above measured; it passes at the tightened values.
- Proof: (1314) Each corrected step fails on the old expectation; a runner check fails on a `complete`-empty step with no notice, hint or reason assertion.

## Starts from

- Starts from: `scripts/refresh_help_cases.py` and the help cases.; (1313) the adapter audit config and the ratchet tests (`cargo test -p biomcp --test ratchets`).; (1314) the named case files and `crates/biomcp/tests/runner/`.

## Keeps

- Keeps: Help text content.; (1313) No allowance raised.; (1314) Correct expectations.

## Defers

- Defers: nothing.

## Changes

- Changes: `scripts/refresh_help_cases.py`, help cases.; (1313) ratchet configs and tests.; (1314) the named cases, runner.
