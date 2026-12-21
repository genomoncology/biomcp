# 1415 — gates-run-interop-and-live-same-question

Status: COMPLETE.
Landed: 9b0daeb0eca99b39e58915aa5cfe24c279be766a

Milestone: 10

## Outcome

`make landing-gate` already runs `mcp-interop`; now the full suite (`scripts/landing_gate.py`) and `.github/workflows/release.yml` run it too. `scripts/same_question_sweep.py` asserts: each group fails when its ways disagree on record ID or total without a stated reason. It gains the ordinary-name groups from `sdlc/records/2026-12-08-adversarial-review-probe/`, runs live nightly beside the nightly live check, and reports disagreements by group. `release/qualification.md` lists one interop run, one stress run and one live same-question sweep on the release commit, and its stage list matches the suite. The two "changed" stages do not pass as `none` on the release commit, and `scripts/changed_tool_proofs.py` covers `crates/biomcp-decode/`.

## Why

Finding B8 of `sdlc/records/2026-12-08-adversarial-review-1-0.md`: every gate was green while five reproduced wrong answers stood.

## Proof

- Proof: the sweep run live on main fails today on the known disagreements (list them in the branch record as the starting debt, each tied to its ticket), and passes on a group that agrees; the release workflow change is shown by diff since Actions run only for releases.

## Starts from

- Starts from: `Makefile:47-55`, `scripts/landing_gate.py:15-30`, `.github/workflows/release.yml:134`, `release/qualification.md`, `scripts/same_question_sweep.py`, `tests/same-question-sweep.json`, `scripts/nightly_live_check.py`.

## Keeps

- Keeps: the offline same-question cases in handoff-check, and gate run time (the live sweep is nightly and at qualification, not on every landing).

## Defers

- Defers: fixing the disagreements themselves; each has its own ticket.

## Changes

- Changes: the scripts, Makefile, release workflow and qualification doc named above.

## Added by the name resolution RCA

From `sdlc/records/2026-12-08-rca-name-resolution.md`: each sweep group says what must agree (record ID, total or both). Add the 1409 comparison names (`sdlc/records/1409/drug-names.txt`), colliding gene aliases and the 1417 ID forms beside the review's probe groups. Move the drug name comparison script to `scripts/` on main. Known disagreements live in an allow list, each tied to its open ticket, and drop out when that ticket lands. Proof adds: a deliberately broken alias makes the sweep fail.
