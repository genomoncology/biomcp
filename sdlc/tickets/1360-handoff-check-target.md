# 1360 — handoff-check-target

Status: COMPLETE.
Landed: e9bc9159bec2a1ed99a76c43289639b7e701c1c2

Milestone: 10

## Outcome

`make handoff-check` runs the gate's own stages that a lane can run alone: fmt, ratchets, clippy on the test targets, `changed-library-tests`, `changed-tool-proofs`, `cases` and `secrets`. It prints the commit it checked and the counts of cases run and filtered out. `scripts/landing_gate.py` reads the same stage list, so the two can't drift. The plan's handoff rule then names this one target.

## Why

In 16 of 36 gate runs since 2026-12-01, the gate failed on something the lane's own checks had missed; 13 of those were real errors the lane could have caught ([record](../records/2026-12-02-rca-focused-checks-miss-gate.md)).

## Proof

- Proof: on a revision that reproduces one of the recorded failures, for example 1358 at 468e28bc2 or 1357 at 73f72fd2a, `make handoff-check` fails in the same stage as the gate did.
- Proof: on main, it passes and prints the commit and the counts.

## Starts from

- Starts from: `Makefile` (`landing-gate`, `ratchets`, `changed-library-tests`, `changed-tool-proofs`, `cases`, `secrets`) and `scripts/landing_gate.py`.

## Keeps

- Keeps: the landing gate's stages and the time it takes.

## Defers

- Defers: the release, script and interop stages, which stay gate-only.

## Changes

- Changes: `Makefile`, `scripts/landing_gate.py`, and the handoff bullet in `sdlc/plan.md`.
