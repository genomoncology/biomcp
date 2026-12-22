# 1628 — First gene lookup has time to download the gene list

Status: WITHDRAWN.

Reason: Set aside in [ideas](../ideas.md), December 22, 2026: not reproduced on the released 1.0.0; back if anyone reports it.
Kind: bug.
Milestone: 1.0.1.
Found in: a local 1.0.0 build. Not reproduced on the released 1.0.0.
Files: crates/biomcp-adapters/src/hgnc/mod.rs, crates/biomcp-query/src/gene/get.rs, crates/biomcp-query/src/gene/search.rs, crates/biomcp-query/src/gene/name_rule.rs, crates/biomcp/tests/runner/hgnc_sync.rs, tests/cases/gene/hgnc-first-read-deadline.yaml, release/notes.md

## Outcome

On a fresh install with an ordinary slow connection, the first `biomcp get gene BRAF` answers instead of timing out.

## Evidence

- A review on 2026-12-21 (local 1.0.0 build) saw one of four first lookups time out while reading the gene-name list. The others took 7 to 8 seconds.
- **Not reproduced on the release.** Fourteen fresh runs of released 1.0.0 that day all worked: nine `get gene BRAF` in 4.7 to 6.6 seconds and five `get gene TP53` in 5.0 to 5.3. So this is about slower connections, and ranks below the other 1.0.1 bugs.
- With `command_timeout_seconds` set to 4, the first lookup exits 4 every time and suggests `biomcp sync hgnc`; the next lookup, at the default limit, works.

## Likely cause, to confirm

The whole command gets 20 seconds (`BUDGET` in `crates/biomcp/src/config.rs`). HGNC allows its download 120 seconds but sets `command_budget: None` (`crates/biomcp-adapters/src/hgnc/mod.rs`), so the shorter limit wins. The gene commands in `crates/biomcp-query/src/gene/` also start from the plain command budget. As the VAERS and withdrawal reads do, they must ask for the source's own budget, and only when the list has to be downloaded.

## Decision

PM decision 2026-12-21: a first read that must download HGNC gets a 60-second command budget, through the existing `command_budget`. Once the list is stored, lookups keep the 20-second limit. A limit the user set still applies.

## Keeps

The `gene/hgnc-first-read-deadline` case: a real timeout still says so and suggests the sync.

## Proof

- A replay case whose HGNC download takes 30 seconds completes at default settings. It fails today with `deadline-exceeded`.
- With the list stored, a slow source still stops at 20 seconds.
- Ten live first lookups in fresh folders all succeed; record the times.
