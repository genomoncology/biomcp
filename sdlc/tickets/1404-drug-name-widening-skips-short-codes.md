# 1404 — drug-name-widening-skips-short-codes

Status: COMPLETE. Landed in batch 8107ccc3e; gate j54868 passed (handoff, schema-release, no-default-features)

Milestone: 10

## Outcome

Drug-name widening never adds a short or ambiguous synonym that matches unrelated records (such as the two-character code "J1" for melphalan flufenamide). A widened search whose added name would flood the source is not `complete` with unrelated rows: the name is left out and the source notice names it with the reason.

## Why

Found in the final-core persona recheck (BioMCP-Eval `sdlc/records/2026-12-04-final-core-recheck.md` (final-core persona recheck, build 1.0.0-04818cdf3794)): `biomcp search drug "melphalan flufenamide" --source openfda-label` adds the synonyms "J1" and "J-1" and replies `complete` with 400 unrelated labels such as nasal allergy sprays.

## Proof

- Proof: that command as a case (recorded replies), CLI JSON and typed MCP: "J1" and "J-1" are left out and named in the notice; the reply holds only melphalan flufenamide labels.
- Proof: existing widening cases still pass.
- Proof: `make handoff-check` through `pm job`.

## Changes

- Changes: the name-widening filter shared by the widening sources, and cases.
