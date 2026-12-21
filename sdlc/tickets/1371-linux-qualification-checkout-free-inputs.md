# 1371 — linux-qualification-checkout-free-inputs

Status: COMPLETE.
Landed: 7975482b658f018d17e95b7fbb7d798c91034a2d

Milestone: 10

## Outcome

The installed case runner passes Linux qualification with only the release artifacts and its prepared test folder present. The Purple Book CSV and the skill use-case directory reach it through the prepared inputs or are embedded in the runner, never through the absolute checkout path compiled into it. Normal and cold qualification both pass that way.

## Why

Finding 6 of the [adversarial review](../records/2026-12-02-adversarial-review-1-0.md), high, and a mandatory stop for Linux publication. The release workflow removes the build checkout and mounts only prepared proof and artifacts, so the installed suite fails there, while a batch gate run from a checkout hides the difference. This is a test-apparatus stop, not an end-user install failure.

## Proof

- Proof: regression witness on 56f25ca7e: job j52797, where the staging function copied neither input and the installed runner's Purple Book case exited 101 (0 passed, 1 failed) with the compiled source path unavailable. The skills case fails the same way when its directory is absent.
- Proof: the installed runner, staged by the real preparation step, runs the Purple Book and skill cases with the source checkout unreadable, and both pass. `release/linux.sh`'s checkout-free install step runs both cases.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from: `crates/biomcp/tests/runner/launch.rs:179–181`, `crates/biomcp/tests/runner/purple_book.rs:22–38`, `crates/biomcp/tests/runner/mcp_skills.rs:229,263,282`, `release/gate.py:113–117,135–145`, `release/linux.sh:54–70` and `release/smoke.py:170`. The two inputs total about 325 kB.

## Keeps

- Keeps: the checkout-free Linux qualification; the case expectations.

## Defers

- Defers: nothing.

## Changes

- Changes: the test-input staging in `release/gate.py`, the two runner modules, and `release/linux.sh` if its mount list changes.
