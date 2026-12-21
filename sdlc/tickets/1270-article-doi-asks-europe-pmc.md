# 1270 — article-doi-asks-europe-pmc

Status: COMPLETE.
Landed: 84b7bc16224cfd9ef7134104f71ef59f6a6ec4d3

Milestone: 10

## Outcome

`get article <DOI>` asks Europe PMC by DOI before answering `absent` when PubMed has no match, so any paper BioMCP can show (including Europe PMC preprints and the `get article <DOI>` steps `author papers` offers) is reachable by its DOI.

## Why

Finding F7 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): a paper BioMCP can show reads as absent by its own DOI.

## Evidence

- `biomcp get article PPR1191464` returns a card with DOI `10.22541/au.173561968.84978762/v1`; `get article 10.22541/au.173561968.84978762/v1` is `absent`, exit 1, only a PubMed row (j50379).
- `author papers` replies for ORCID and Semantic Scholar authors offer `get article <DOI>` steps that end the same way.
- Cause: `crates/biomcp-query/src/article/get.rs` resolves identifiers through PubMed only; Europe PMC is read only for `PPR` inputs. Europe PMC is already a source, so this is no text heuristic.

## Proof

- Proof: Outside-in cases on recorded replies: the preprint DOI above returns its Europe PMC card; a DOI PubMed holds is unchanged; a DOI neither holds stays `absent` with both source rows listed.

## Starts from

- Starts from: `crates/biomcp-query/src/article/get.rs`, the Europe PMC adapter.

## Keeps

- Keeps: PMID, PMCID and PPR routes.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-query/src/article/`, `crates/biomcp-adapters/src/europepmc/`, article cases.
