# 1592 — List the drugs ChEMBL says act on a protein

Status: COMPLETE.
Landed: bf2466d08511185a9db6937404dd1fd691e70b3c

## Outcome

An agent can ask which drugs act on a protein, or on a set of proteins, and get ChEMBL's curated mechanisms in one call. ChEMBL target replies say which kind of target they count.

## Why

Found in the 48-question run on 576182672 (Round 3, records `r48v1-*-r3`) and reproduced live on that build on 2026-12-19.
- Case `heme-bitopertin`: the MCP-only agent left three of five choices blank. BioMCP returned ChEMBL targets for all 14 proteins in one call, but the reply does not say it is limited to human single-protein targets, so the agent would not count them. No route lists mechanisms by target: `search drug --target CHEMBL2337` says the filter is not yet supported.
- ChEMBL answers a whole set in one request: `mechanism.json?target_chembl_id__in=CHEMBL2337` returns three mechanisms, including bitopertin.

## Starts from

- `crates/biomcp-adapters/src/chembl/target.rs` and the protein `chembl` section.

## Decisions

- PM decision 2026-12-19: add mechanisms to the protein `chembl` section: the count, then rows with the drug, its ChEMBL ID, action type, mechanism text and highest phase where ChEMBL gives it. Page the rows.
- State the target type and organism filter in the reply.
- A protein with a target and no mechanism says zero, which is different from a failed read.
- `search drug --target` stays unsupported, but its refusal names this route.

## Proof

- Cases for one protein with mechanisms, one with none, one with no ChEMBL target, and 14 proteins in one call, over the command line and MCP.

## Defers

- Drug search by target, assay and potency data.
