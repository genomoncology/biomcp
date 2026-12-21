# 1331 — clingen-fixture-and-missing-gene-id-cases

Status: COMPLETE.
Landed: 727dac14b135b2314af4d05d8f122db277e73b8e

Milestone: 10

Depends on: 1299

## Outcome

The ClinGen replay fixtures match what ClinGen publishes for every gene a case reads, and a case covers a gene with no NCBI Gene ID, whose dosage evidence reads `skipped` and whose reply reads `partial`.

## Why

The 1299 review (2026-11-30) found the `gene/clingen` fixture's gene curation list holds only SCN2A, so replays for MLH1 to PMS2 show a "no dosage evidence block" notice that live ClinGen would not (those genes have rows); and no case covers the new skipped dosage evidence for a gene without an NCBI Gene ID.

## Proof

- Proof: the fixture's curation list is re-recorded through BioMCP (or trimmed to the genes the cases read, with the README saying so), and replays for MLH1 to PMS2 carry no false notice; a new case step for a gene with no NCBI Gene ID asserts `skipped` dosage evidence and `partial`.

## Starts from

- Starts from: `tests/replies/gene/clingen/`, `tests/cases/gene/sections/clingen*.yaml`, `crates/biomcp-query/src/gene/sections/clingen.rs`.

## Keeps

- Keeps: every existing assertion; recordings stay honest about how they were made.

## Defers

- Defers: nothing.

## Changes

- Changes: ClinGen fixtures and cases.
