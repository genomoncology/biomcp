# 1433 — combination-names-without-commas

Status: COMPLETE.
Landed: 8c21ae97dec96a234b940e8a9bff9547e8d44b6a

Milestone: 10

## Outcome

`get drug "Exforge HCT"` is `partial` naming amlodipine, valsartan and hydrochlorothiazide, not `complete` on hydrochlorothiazide. A source ingredient list written as "A B and C" with no commas splits into its parts only when every part is a drug record's own name (the 1426 split rule), so a multi-word drug name is never broken up. Other three- and four-ingredient brands are probed the same way.

## Why

The 1431 review found it (predates 1431): MyChem's rows read "amlodipine valsartan and hydrochlorothiazide", the combination split fails and the reply says complete on one ingredient. Complete for the wrong thing is a proxy bug (Ian, 2026-12-08).

## Proof

- Proof: a saved-reply case for Exforge HCT failing on main; a live probe of 20+ multi-ingredient brands with none `complete` on one ingredient; `make landing-gate`.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/resolve/combination.rs` and the 1431 section of `sdlc/records/1420/resolver-design.md`.

## Proof record

- Case `tests/cases/drug/combination-rows-without-commas.yaml`: passes on the branch and fails with main's resolver (pm job j59923).
- Probe of 71 brands on main and the branch: `sdlc/records/1420/1433-combination-probe.md` (pm jobs j59912 and j59879).
- What changed and why: `sdlc/records/1420/resolver-design.md`, "1433".