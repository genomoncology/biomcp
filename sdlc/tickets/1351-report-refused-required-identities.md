# 1351 — report-refused-required-identities

Status: COMPLETE.
Landed: fc63c4e89cdf39910eaa1183eab197ed5fdae06f

Milestone: 10

## Outcome

When the Allele Registry or ChEMBL reply has an unusable required identifier and the operation cannot use any record, the source row explains that the read failed. Keep the original diagnostic so the caller knows why.

## Why

Job `j52360` exposed two replies that said the command failed while its source had checked, current data. An HTTP success can carry an invalid native record. The `ok` contract describes checked data in [the response type](../../crates/biomcp-types/src/response/source.rs).

## Proof

- Proof: replay a malformed required Allele Registry `@id` and a ChEMBL name result with a refused required molecule identifier. Verify the old source row says `ok` and the corrected row records the source failure and cause. Exercise a successful read, a genuine no-match, and valid data with an optional refusal to preserve their respective statuses.

## Starts from

- Starts from: `variant/normalize.rs` handles rejected native normalization but misses the unavailable result after a required identity is refused. `drug/name_pages/native.rs` refuses the discovery result while carrying the earlier transport-success row. Compare the existing state handling in `variant/identity.rs`, `drug/name_evidence.rs` and `drug/drugsfda/lookup.rs`.

## Keeps

- Keeps: the upstream identifiers, authority and cache admission checks, valid empty responses, useful partial records, and original refusal details.

## Defers

- Defers: changing how successful reads are classified for unrelated commands.

## Changes

- Changes: the two affected source outcomes and their existing regression cases. The [census and status ticket](1278-census-floors-and-status-check.md) owns the general runner check.
