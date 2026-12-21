# 1485 — HGNC statuses BioMCP doesn't know are kept, not refused

Status: COMPLETE.
Landed: 8803ce9dde9497659aa666c436f87f8a7a327204

## Outcome

BioMCP keeps an HGNC status it doesn't know, on both a gene and a withdrawn-gene record, as HGNC spells it, instead of refusing the record. Core pins the BioData commit that opened both lists (biodata-public/0050).

## Why

BioData 0050 made `Gene.status` (gene schema /8) and `WithdrawnGene.hgnc_status` (withdrawn-gene /2) optional, with `unlisted_status` and `unlisted_hgnc_status` text fields for statuses outside HGNC's list. Core's HGNC mapping compares against HGNC's literal status text and must fill the new fields instead of refusing a record with an unknown status.

## Starts from

Core's HGNC gene and withdrawn-gene mapping, and the HGNC conversions added in 1452. Re-pin BioData to main after 0050 lands, in Cargo.toml, Cargo.lock and deny.toml. Bump the reply schema majors that embed these records; regenerate the schemas and site pages.

## Keeps

Known statuses read and print exactly as today. Errors stay distinct from unknown-but-kept values.

## Proof

A synthetic HGNC reply with an unlisted status for a gene and for a withdrawn gene: refused on main, kept as text on the branch. Existing HGNC cases pass.

## Report

- Pin: BioData 1249008 (BioData main with 0045, 0050 and 0051 landed) in Cargo.toml, Cargo.lock and deny.toml, after merging core main with 1462 and 1484.
- Gene mapping (`hgnc/map.rs`, `hgnc/fields.rs`): `Approved` reads as `approved` as before; `Entry Withdrawn`, the other status HGNC's REST documentation defines, now reads as BioData's listed `withdrawn` (main refused it; no saved complete-set row has it); any other status is kept in `unlisted_status` as HGNC spells it, with `status` empty and no problem. An empty status, or one that is not valid text, is still a field problem that refuses the record, so an error stays distinct from a kept unknown value.
- Withdrawn mapping (`hgnc/withdrawn.rs`), shared by the live read and `hgnc::to_withdrawn`: the file's two statuses read as before; any other is kept in `unlisted_hgnc_status`. Empty or invalid text still refuses the row with a problem.
- Core types: `GeneHeader` holds BioData's `GeneSearchRow` (biodata-public/0051) flattened beside BioMCP's match, so the search row's HGNC values, including `status` and `unlisted_status`, come from BioData instead of being copied from `Gene`. `GeneResolution::Withdrawn` now flattens BioData's `WithdrawnGene` instead of copying its fields, so it carries `unlisted_hgnc_status` with no new core field; its JSON is unchanged apart from the new key.
- Schema majors: `biomcp.gene-cards/15`, `biomcp.gene-page/10`, `biomcp.trial-page/20` (it embeds the gene resolution), and the parts `biomcp.gene-header/7`, `biomcp.gene-resolution/8`, `biodata.gene/8`; schemas and site reference pages regenerated.
- Proof: `tests/cases/gene/unlisted-status.yaml` on the synthetic replay `tests/replies/gene/unlisted-status`: a gene search row and a withdrawn `get gene` (CLI and MCP) keep the synthetic status as text, and a listed status beside each reads as before. It fails on main's code, which refuses both records.

## Rework after review (reject of 92f7d43)

- The reject found `GeneHeader.name` and `GeneHeader.unlisted_status` listed as wrapper field exceptions although both are HGNC values, and no test for `Entry Withdrawn` reading as `withdrawn`.
- BioData half: biodata-public/0051 adds `GeneSearchRow` (`biodata.gene-search-row/1`): `hgnc_id`, `symbol`, `locus_group`, `location`, `status`, `unlisted_status` and `name`, with `Gene`'s types and names, and `From<Gene>`/`From<&Gene>`. Review evidence first ran on a throwaway pin (0050 plus the 0051 record) while family M's core half was unlanded; after 1462 landed, core main was merged and the branch pins BioData main 1249008, where 0051 landed.
- Core: `GeneHeader` is `{ #[serde(flatten)] gene: GeneSearchRow, match }`. Every builder (HGNC band search, gene search, ambiguous resolution in `resolve` and `get`) converts the `Gene` it read with `into()`. Both field exceptions are gone from `wrappers.txt`; the `GeneHeader` line now says it holds `biodata::GeneSearchRow` flattened with BioMCP's match. No exception was added.
- Reply JSON is identical: same keys, same order, same values. The only schema text that moves is the `hgnc_id` description on the row, now BioData's ("Stable identifier assigned by HGNC in HGNC:number form."). No further schema major: gene-header /7, gene-resolution /8, gene-cards /15, gene-page /10 and trial-page /20 were already bumped on this branch for the optional status; schemas and site reference pages are regenerated for the description.
- Test: the replay's complete set gains a synthetic `Entry Withdrawn` record (HGNC:990014, ZZENTRYWDX); `tests/cases/gene/unlisted-status.yaml` searches it and expects `status: withdrawn` with no `unlisted_status`.
