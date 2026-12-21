# 1455 — Backstop run of the full suite on GitHub, never waited on

Status: COMPLETE.
Landed: ea81bf7ac81783383db1a03919929b0170183384

## Outcome

A backstop run, the full suite on landed main, runs on GitHub Actions for core and BioData when the PM (later Relay) starts it, and nobody waits on it. A failure reaches the PM with the failing tests and the commit range.

## Why

Ian, 2026-12-10 (`repos/agents/instructions/decisions/2026-12-10-backstop-runs.md`): after every 10 landed tickets or 24 hours with a landing, run the full suite on landed main; public repos run it on GitHub, capped at a few runs per repo per day. A release needs a green backstop at its commit.

## Starts from

- Starts from: Relay's backstop support (relay/0101, `repos/relay/docs/agents.md`): an optional `backstop` entry in `sdlc/relay.json` with target `github:<workflow>` for public repos, `everyLandings` 10, `everyHours` 24, `maxPerDay` a few; Relay triggers it after landings and asks the PM on failure.

- Starts from: the existing workflows in `.github/workflows/`; the full-suite Make target; BioData's `make gate`; the 2026-10-17 GitHub decision it amends (658 runs in a day once rate-limited the API).

## Keeps

- Keeps: no workflow runs on push or pull request or on a schedule; only a manual dispatch; secrets none; a concurrency limit of one run per repo.

## Proof

- Proof: the workflow in core and in BioData; one dispatched run on each landed main, green or with its failures ticketed; the docs check.

## Notes

- Core's backstop runs `make full-suite` in `.github/workflows/backstop.yml`: manual dispatch on main only (a first step fails on any other ref), an optional `revision` input for an older main commit, `contents: read`, no secrets, one run at a time. Relay dispatches it on main and finds the run by commit.
- The full suite already ran every landing stage in full (audit, full-history secrets, pre-job, docs-check with rights and the first-read check, library tests, schema comparison, every tool proof, and cases under coverage) but skipped two: the pinned CIViC reach check and the site build. It now runs `reach-check` (about 13 seconds) and `site-build` (about 45 seconds) before coverage, so a backstop covers everything a landing checks; the release checklist names the new stages.
- `cargo-llvm-cov` 0.9.1 and `actionlint` 1.7.12 (the build machine's versions) join the tool manifest, since the coverage and workflow-lint stages need them and nothing pinned them.
- `sdlc/relay.json` sets `"public": true` and the backstop: every 10 landings or 24 hours, at most 3 runs a day.
- Not done here: the first dispatched run on each landed main, which is the PM's call. Its time sets the workflow's 300-minute timeout.