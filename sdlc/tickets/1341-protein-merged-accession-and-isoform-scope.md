# 1341 — protein-merged-accession-and-isoform-scope

Status: COMPLETE.
Landed: 3e85d55c849287468362ed386fdb5f169520532a

Milestone: 10

## Outcome

The protein features, structures, isoforms and sequence routes follow a UniProt accession that has been merged into another the way `get protein` does, instead of reading as a bad reply; and an out-of-scope isoform (for example a non-human isoform such as P02340-2) gets the same refusal shape as its canonical accession.

## Why

Found in the 1284 review (2026-12-01). After 1284, the exact lookup on the features, structures and isoforms routes does not follow UniProt's merge of an old secondary accession, so it reads as a bad reply; main behaved the same. And `protein sequence` on a non-human isoform gives a skipped source with a scope notice, while the canonical accession gives a usage refusal: both name the scope, but the shapes differ, and no case covers the isoform form.

## Proof

- Proof: a case with a merged secondary accession on each of those routes shows the merged record, matching `get protein`, and fails on the old code; a case with a non-human isoform shows the same refusal shape as the canonical accession, on the CLI and typed MCP. Recordings are live UniProt captures.

## Starts from

- Starts from: 1284's `lookup_exact` in `crates/biomcp-adapters/src/uniprot/`, `get protein`'s merge handling (ticket 1228), `uniprot/sequence.rs`.

## Keeps

- Keeps: the reviewed-human scope taken from UniProt's own fields; 1284's cases.

## Depends on

- Depends on: 1284.
