# 1509 — The release proves the tagged merge is the qualified candidate

Status: OPEN.

## Outcome

The release workflow and its records prove that the tagged release is the qualified candidate.
- On tag pushes, the candidate job refuses unless the merge commit's tree equals its second parent's tree (`git rev-parse HEAD^{tree}` equals `HEAD^2^{tree}`).
- 0294's operator checklist checks that `HEAD^2` is the recorded qualified commit.
- A release-session step runs, on the local merge before the tag, `make secrets-full` and `release/test_checks.py` with `BIOMCP_APPEND_HISTORY` set and zero skips.
- `release/qualification.md` gains rows for that step, the nightly live check (same-question sweep in release mode, zero accepted groups) and the six-case persona spot check.
- `scripts/check_release_note_examples.py` is called from the release checks, or deleted.
- `release/publication.py` refuses to re-point an existing version tag at a different digest.
- `docs/development.md:105` says truthfully how the qualified commit and the tagged merge relate.

## Why

The 1.0 adversarial review (2026-12-12): R2 (no tree check; public main has about 30 paths the candidate lacks), N1 (the merged-history secret scan and ledger tests first run at the tag), N4 (no qualification rows for the nightly check or the persona spot check; the release-note example script is never called) and N6 (`release/publication.py:39-53` can re-point `:1.0.0` on a rerun).

## Starts from

`.github/workflows/release.yml:46-87`, `release/workflow.py:58-68`, `release/test_checks.py:24-28,94-96`, `release/qualification.md`, `release/publication.py:39-53`, `docs/development.md:105`, ticket 0294.

## Keeps

Every existing release check; nothing publishes from this ticket.

## Proof

Unit tests for each new refusal (a merge whose tree differs, a rerun with a different digest); the release workflow lint; the docs check; the fast check.
