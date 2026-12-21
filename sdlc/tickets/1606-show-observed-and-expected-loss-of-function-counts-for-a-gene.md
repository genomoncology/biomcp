# 1606 — Show observed and expected loss-of-function counts for a gene

Status: COMPLETE.
Landed: 8c72353be9bd46b9ddf90ecffae387da99707974

## Outcome

A gene's gnomAD constraint section gives the observed and expected loss-of-function counts next to LOEUF, from the live read and from the stored release tables.

## Why

An agent asked how many loss-of-function variants gnomAD saw against how many it expected can't answer from BioMCP today. It gets the ratio and has to go to the web for the counts. Ticket 1588 left them out because BioData had no field for them. BioData now has `obs_lof` and `exp_lof` on `Constraint` (`biodata-public/0074`, commit `f7ca318d8d2ccfdbbef1d6c78b979a0c9eb3ac75`).

## Build

- Start after 1591 and 1595 land, so the BioData pin already holds both fields. If it does not, pin `537a0cf4086045ff7fbd2a81a5c72e356e56d6ff`.
- Live read: ask gnomAD for `obs_lof` and `exp_lof` in `crates/biomcp-adapters/src/gnomad/mod.rs`, then carry them through `raw.rs` and `map.rs`.
- Stored tables: read `lof.obs` and `lof.exp` in `release.rs`. Check the matching column names in each supported release.
- Keep a stated 0 as 0. Leave out a count the publisher does not give.

## Proof

- Case tests for the live read and for each supported release table, through the CLI and compact MCP.
- A live check on RAD51. On 2026-12-19 the live API gave 14 observed and 41.467 expected, and the v4.1 table gave 12 and 41.621.

## Defers

- Missense and synonymous counts.
