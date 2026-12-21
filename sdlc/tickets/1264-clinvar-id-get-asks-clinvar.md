# 1264 — clinvar-id-get-asks-clinvar

Status: COMPLETE.
Landed: 4f31e528217937553445f9d5620255f0b1d95aab

Milestone: 10

## Outcome

`get variant` on a ClinVar ID (`clinvar:N`, unversioned `VCV…`) that identity resolution cannot map reads the record from ClinVar and returns it as the unresolved candidate the section route already builds, with allele-keyed sections marked `no-join-id`; it never answers `absent`, or `failed` with every source `ok`, for a record ClinVar holds.

## Why

Finding F1 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): a ClinVar record reads as absent.

## Evidence

- `biomcp get variant clinvar:217107` and `VCV000217107`: `absent`, exit 1, rows `myvariant ok`, `car ok`; `get variant clinvar:217107 clinvar` returns three ClinVar rows. `clinvar:686612` (copy-number gain) and `clinvar:96966` (protein only) behave the same; `clinvar:1527616` returns `failed`, exit 4, every row `ok` (j50371).
- 20 IDs drawn by variation type: 6 `absent`, 3 `failed` all-`ok`, 3 `partial`, 2 timeouts, 6 `complete`; all 14 not complete return ClinVar rows when the `clinvar` section is named.
- Cause: `crates/biomcp-query/src/variant/mod.rs` sends only RCV, SCV and versioned VCV inputs to ClinVar; other ClinVar IDs go to MyVariant.info then the Allele Registry (`variant/identity.rs`).
- `variant assertions clinvar:217107 --source erepo` suggests `get variant clinvar:217107`, which then misses.
- The review's weigher notes the ClinVar adapter files are at their 300-line limit: split a file first; never raise the limit.

## Proof

- Proof: Outside-in cases on recorded replies: `get variant clinvar:217107`, `VCV000217107`, a copy-number record and a protein-only record each return the ClinVar candidate (not `absent`/`failed`); a ClinVar ID ClinVar does not hold stays `absent`.

## Starts from

- Starts from: `crates/biomcp-query/src/variant/mod.rs`, `crates/biomcp-query/src/variant/identity.rs`, the ClinVar section route's unresolved-candidate builder.

## Keeps

- Keeps: RCV, SCV and versioned VCV routing; inputs identity does resolve.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-query/src/variant/`, `crates/biomcp-adapters/src/clinvar/`, variant cases.
