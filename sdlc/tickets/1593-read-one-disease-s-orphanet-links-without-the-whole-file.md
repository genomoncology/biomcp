# 1593 — Read one disease's Orphanet links without the whole file

Status: COMPLETE.
Landed: 29f90f9e328ffd9bc48a7e97994d7132c45b6786

## Outcome

Reading one disease's Orphanet cross-references answers on the first call, with no 74 MB download.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- Case `lgmd-hpo-diff`: `get disease ORPHA:119 xrefs --source orphadata` fails with `too-large`, three times in one MCP-only run. BioMCP fetches the whole 74 MB file and then offers a `sync` that an MCP client did not run.
- `https://api.orphadata.com/rd-cross-referencing/orphacodes/119` returns that one record, under CC BY 4.0.
- Related: `search disease OMIM:604286` says no term has that ID, though `get disease OMIM:604286` answers.

## Starts from

- `crates/biomcp-adapters/src/orphadata/mappings.rs`.

## Decisions

- PM decision 2026-12-19: when the file is not stored, read single codes from Orphadata's API. Keep the mapping relation (such as exact) and the release date. A stored file still answers first.
- Check Orphadata's API terms and published rate before using it, and pace it accordingly. Update the source's entry.
- A disease search for an ID from another vocabulary points to `get disease` with that ID.

## Proof

- Cases for an exact mapping, a code with several OMIM links, an unknown code, API failure, and a stored file, over the command line, MCP and hosted mode.

## Defers

- Other Orphadata products by API.
