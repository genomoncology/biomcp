# 1262 — all-not-found-is-absent

Status: COMPLETE.
Landed: 65d5af71711b7e8bed6c362275910bf5be0fdaf6

Milestone: 10

## Outcome

When every source BioMCP asks answers "not found", the reply's status is `absent` and the command exits 1 ("no matching record"), not `failed` with exit 4 ("source request failed"); `failed` and exit 4 stay for replies where some source could not be read.

## Why

`failed` tells an agent that BioMCP could not look, so it retries or gives up, when the truth is that no source holds the record; the documented exit codes (`crates/biomcp/src/exit.rs`, `biomcp help` exit-code list) already reserve exit 1 for this.

## Evidence

- Found in the review of ticket 1259 (census jobs j49858 and j49871, main 573957d7e): `biomcp get drug NELARABINE` exits 4 with `status: failed`, and all eight sources in its reply (mychem, drugbank-open, chembl, drugcentral, gtopdb, unii, ndc, openfda-xref) say `not-found`.
- Reproduce on current main before building; check whether other entities' get commands share the status rule.

## Proof

- Proof: an outside-in case on recorded replies: a drug get whose sources all answer not found returns `status: absent` and exit 1; one where any source failed for another reason still returns `failed` and exit 4.

## Starts from

- Starts from: the code that sets a get reply's status from its source rows (`biomcp_types::Status`, and the drug get in `crates/biomcp-query/src/drug/`), and `crates/biomcp/src/exit.rs`.

## Keeps

- Keeps: exit codes and their meanings as documented; `partial` for replies with some data; the census's handling in `scripts/reach_census_common.py` stays correct for both exits.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-query/src/drug/`, `crates/biomcp-types/src/`, drug cases.
