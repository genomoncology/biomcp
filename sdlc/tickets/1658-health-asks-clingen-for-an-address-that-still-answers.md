# 1658 — Health asks ClinGen for an address that still answers

Status: OPEN.

Status: OPEN.
Kind: bug.
Worth: C, because health calls a working source failed on every run.
Reported by: ticket 1631, which checked it.
Found in: 1.0.0.
Files: crates/biomcp-adapters/src/clingen/mod.rs

## Outcome

`biomcp health` reports `clingen` as `ok` when ClinGen answers.

## Evidence

In three live runs on 2026-12-22, `clingen` was `failed`, `rejected`, after about 1.1 seconds. It also failed in the three runs of 1.0.0 listed in ticket 1631.

Health asks for `https://search.clinicalgenome.org/kb` (`HEALTH_PATH` in `crates/biomcp-adapters/src/clingen/mod.rs`). That address now answers HTTP 302 and points to `/kb/genes/curations`. BioMCP follows no redirects and reports a 302 as `rejected`.

## Proof

- One live health run reports `clingen` as `ok`.
