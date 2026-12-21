# 1401 — source-conversions-other-programs-can-call

Status: COMPLETE.
Landed: 64160c966fc076a270b5c1d15fdcff9f4a9de014

Milestone: 10

## Outcome

For each family moved onto BioData in 1.0 (trials from ClinicalTrials.gov and NCI; FAERS and MAUDE reports; diseases from MyDisease, OLS and Orphadata; articles from PubMed), a program that isn't BioMCP can turn a saved source reply into the BioData record by calling one public function, with no network, no BioMCP reply types and no BioMCP settings: for example `ctgov::to_trial(json) -> Result<biodata::TrialProtocol, _>`. BioMCP's own adapters call the same functions and wrap the result. A small example crate outside the BioMCP binary calls each function on a recorded reply, as the proof that another program can.

## Why

Ian's goal for BioData includes transforms other programs can reuse (`sdlc/decisions/2026-12-03-biomcp-builds-on-biodata-in-1-0.md`). The whole-project review (finding 4) asked for it, and the reviews of 1393, 1394 and 1396 found every conversion still private inside BioMCP's adapters, reachable only through a fetching `get` (for example `crates/biomcp-adapters/src/mydisease/map.rs:98`, `pubmed/efetch.rs:160`, `ctgov`, `nci`).

## Proof

- Proof: the example crate builds and turns one recorded reply per source into a BioData record, without depending on the `biomcp` binary crate or the fetch crate.
- Proof: BioMCP's replies are unchanged (the full case suite passes with no expectation edits).
- Proof: `make handoff-check` through `pm job`.

## Changes

- Changes: public conversion functions in the adapters crate (or a small crate split from it if the adapters crate can't be used without fetch), the example crate, and the adapters' calls. Starts after 1393, 1394 and 1396 land in the core batch.
