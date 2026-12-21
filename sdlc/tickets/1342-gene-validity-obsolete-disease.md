# 1342 — gene-validity-obsolete-disease

Status: COMPLETE.
Landed: ce42c3baf377c9f0a4363d43d3b0e9722a9ef546

Milestone: 10

## Outcome

The ClinGen and GenCC gene-validity route follows the shared obsolete rule (`crates/biomcp-query/src/obsolete.rs`, from 1337): a disease given as an obsolete MONDO ID, or as an Orphanet or OMIM ID that maps to one, reads `partial` with the MONDO notice and a step to the replacement the source states, or no step when it states none. It never answers `complete` for an obsolete record.

## Why

Found in the 1337 review (2026-12-01). Given an Orphanet or OMIM ID that maps to an obsolete MONDO record, the gene-validity route only adds the notice and stays `complete`; given a MONDO ID directly, it never reads MyDisease's obsolete flag at all. That breaks 1271 and 1337's rule that no route answers complete for an obsolete record. Fixing it adds a MyDisease read to that route, outside 1337's disease-card and Monarch scope.

## Proof

- Proof: cases for a direct obsolete MONDO ID and an Orphanet or OMIM alias of one, with and without a stated replacement, on the CLI and typed MCP, each failing on the old code.

## Starts from

- Starts from: the shared module `crates/biomcp-query/src/obsolete.rs`, `disease/mydisease.rs`, the gene-validity route (1293's `disease/validity.rs`).

## Keeps

- Keeps: replacements only from source fields (MyDisease `replaced_by`, OLS `term_replaced_by`); `consider` links are never replacements; 1293's classification rules.

## Depends on

- Depends on: 1337.
