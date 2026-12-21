# 1526 — Keep BioData unpublicized in BioMCP documentation and metadata

Status: COMPLETE.
Landed: c216476661b4109b07314a97231963169da345d8

## Outcome

BioMCP's public website, release notes, roadmap, and public schema/field descriptions no longer advertise BioData as a standalone public dependency or instruct users to depend on BioData directly; `sdlc/decisions/` and `sdlc/plan.md` record the 2026-12-14 decision that BioMCP 1.0 ships with BioData pinned behind the scenes without waiting for a public BioData 1.0 tag.

## Why

Ian (2026-12-14) decided to keep BioData hidden for now as an unpublicized behind-the-scenes dependency while its future clinical architecture settles, rather than releasing and documenting BioData as a public product alongside BioMCP 1.0.

## Decisions

- Ian (2026-12-14): Keep BioData hidden as an unpublicized dependency, not officially part of BioMCP's public documentation. BioMCP 1.0 ships with BioData pinned at an exact commit and does not wait for a public BioData 1.0 tag.
- PM decision (2026-12-14): Remove the website's generated `/biodata/` documentation section and sidebar links (`site/scripts/gen-biodata.mjs`, the `predev`/`biodata` hooks and `npm run biodata` step in `site/package.json`, BioData entries in `site/product.config.mjs`, `site/scripts/check.mjs`, `site/src/components/PageTitle.astro`, `site/scripts/agent-files.mjs`, `site/public/biodata/filter.js`, `site/public/biodata/filter.css`, and the `site/.gitignore` entry).
- PM decision (2026-12-14): Reword `release/notes.md` so the contract-changes section describes BioMCP's own reply/contract improvements (checked record constructors, ISO report dates, `unlisted_sex`, BioMCP schema updates) without pitching BioData as a public product, and remove the `biodata.*` major-bump table. Reword BioData mentions in `ROADMAP.md`, checked-in site pages under `site/src/` (including `site/src/data/schema-notes.yaml`), and public doc comments in `crates/biomcp-types/src/` that name BioData (including `crates/biomcp-types/src/response/problem.rs`: `"The biodata field name."` -> `"The name of the rejected field."`).
- PM decision (2026-12-14): Regenerate checked-in schemas (`make schema-generate`) and re-cut the 1.0.0 schema baseline (`make schema-baseline-recut`) so updated schema descriptions pass the schema checks cleanly.
- PM decision (2026-12-14): Keep the git dependency in `Cargo.toml`/`Cargo.lock`/`deny.toml`, licence notices (`release/notices.py`), `crates/biodata-convert-example`, and the 85 `biodata.*` schema entries in `biomcp schema` unchanged in this ticket (do not alter schema IDs or `$defs` names here).
- PM decision (2026-12-14): Record the ruling in `sdlc/decisions/2026-12-14-biodata-stays-unpublicized-for-1-0.md` and update `sdlc/plan.md` (Promises and Order step 2a) to match. Keep all public files free of internal names (`scripts/check_docs.py` `internal_names`).

## Starts from

- `site/scripts/gen-biodata.mjs`
- `site/package.json`
- `site/product.config.mjs`
- `site/scripts/check.mjs`
- `site/src/components/PageTitle.astro`
- `site/scripts/agent-files.mjs`
- `site/public/biodata/filter.js` and `site/public/biodata/filter.css`
- `site/.gitignore`
- `release/notes.md`
- `ROADMAP.md`
- `site/src/data/schema-notes.yaml` and checked-in site pages under `site/src/`
- `crates/biomcp-types/src/response/problem.rs` and doc comments in `crates/biomcp-types/src/`
- `sdlc/plan.md`

## Keeps

All CLI and MCP commands, reply JSON shapes, `biomcp.*` and `biodata.*` schema IDs, `make docs-check`, the `site/` production build, and offline release packaging.

## Proof

1. The site builds cleanly (`npm run build` in `site/`) with no `/biodata/` output or broken links.
2. Searching `release/notes.md`, `ROADMAP.md`, `site/src/`, and `crates/biomcp-types/schemas/biomcp.*.json` shows zero user-facing "BioData" or "biodata field name" prose mentions.
3. `make docs-check`, `make schema-release-check`, and `scripts/check_docs.py` `internal_names` pass.
4. `relay ticket check` (`make handoff-check`) passes on the pushed branch.

## Defers

Re-pinning BioMCP to the renamed BioData commit and updating Rust imports (next ticket, once the BioData rename ticket lands).
