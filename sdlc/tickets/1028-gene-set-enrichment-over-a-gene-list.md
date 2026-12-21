# 1028 — Gene-set enrichment over a gene list

Status: WITHDRAWN.

Reason: Ian dropped g:Profiler on October 25, 2026; the finished build is noted in sdlc/ideas/later.md
Kind: feature.
Milestone: later.
Files: crates/biomcp-adapters/src/decl.rs, crates/biomcp-adapters/src/gprofiler/decl.rs, crates/biomcp-adapters/src/gprofiler/mod.rs, crates/biomcp-adapters/src/gprofiler/profile.rs, crates/biomcp-adapters/src/lib.rs, crates/biomcp-adapters/src/quotas.rs, crates/biomcp-query/src/gene/enrichment.rs, crates/biomcp-query/src/gene/mod.rs, crates/biomcp-query/src/run.rs, crates/biomcp-types/src/lib.rs, crates/biomcp-types/src/source.rs, crates/biomcp-types/src/query/commands.rs, crates/biomcp-types/src/query/gene_enrichment.rs, crates/biomcp-types/src/query/mod.rs, crates/biomcp-types/src/response/gene_enrichment.rs, crates/biomcp-types/src/response/mod.rs, crates/biomcp-types/src/response/registry.rs, crates/biomcp/src/grammar/metadata.rs, crates/biomcp/src/retired.rs, crates/biomcp/src/retired/pathway.rs, docs/reference/commands.md, release/notes.md, sdlc/features.md, tests/cases/gene/enrichment.yaml

**Held for a ruling.** Ian dropped g:Profiler on October 25, 2026, because [an agent can call it itself](../decisions/what-does-biomcp-leave-out.md). This was then filed in November to close gaps that persona runs found. A finished build passed its checks on November 17 on branch `ticket/1028-gene-set-enrichment` and never landed.

## Outcome

One command takes a gene list and returns over-represented pathways and terms from a public enrichment service, with the service's own statistics, correction method and background stated, and the service named as the source.

## Why

One computational biology question needed it, and BioMCP has no command that takes a gene list.

## Keeps

Every existing command form.

## Proof

- A replayed case for that question's five genes checks the top Reactome terms and the stated correction.
- A live check confirms the same terms.
