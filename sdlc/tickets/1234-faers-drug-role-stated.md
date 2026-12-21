# 1234 — faers-drug-role-stated

Status: COMPLETE.
Landed: 17bcd7ce740d3a7c0444bf050776a2f768133a80

Milestone: 10

## Outcome

`search adverse-event <drug>` states in help and in the reply that FAERS counts include reports where the drug is listed in any role, and offers a configurable drug-role option, defaulting to any role, with a suspect-only choice.

## Why

A FAERS count is read as "reports about this drug"; today it includes reports where the drug was only concomitant, and nothing says so.

## Evidence

Checked 2026-11-27 against the live source and the 1.0.0 build at 4efd1dcb2426. Full tables: [source reach census](../records/2026-11-27-source-reach-census.md).

- Failing case: `biomcp search adverse-event pembrolizumab` returns 109,152 reports with no statement of drug role; report 27325180 in that set lists 68 drugs.
- There is no filter for role, country, reporter or outcome. The suspect-only count could not be measured, because the census reads FDA sources through the product only.

## Proof

- Proof: outside-in cases on recorded FAERS replies: the reply's `query` echoes the role counted; a suspect-only filter returns a smaller total; help states the default.

## Starts from

- Starts from: `crates/biomcp-types/src/adverse_event/faers.rs`, `crates/biomcp-adapters/src/faers/`.

## Keeps

- Keeps: the default counts reports where the drug has any role (PM ruling 2026-11-27). The role is a configurable option with that default, and the reply's `query` and help state which role was counted.

## Defers

- Defers: MAUDE product problem codes and patient outcome on `get`.

## Changes

- Changes: `crates/biomcp-adapters/src/faers/`, `crates/biomcp-types/src/adverse_event/`, help text, cases.
