# 1516 — Each source's time limit is configurable and Europe PMC and Reactome get measured defaults

Status: OPEN.

## Outcome

A user can set any source's request time limit in the configuration file, for one source or all, and a reply that runs out of time names the limit it used and the setting that changes it. Europe PMC and Reactome get defaults that their measured response times support.

## Why

Public issue 297 (genomoncology/biomcp, 0.9.3): Europe PMC often takes 7-30 s to answer, past the fixed limit, and asks for a configurable per-source limit. In 1.0 the per-source deadline is still fixed in each `SourceSpec` (Europe PMC 15 s, Reactome 8 s); only `command_timeout_seconds` is configurable. Release-mode nightly live checks on main fea1e18 failed on exactly these: `search pathway 'Signaling by EGFR'` and `get pathway R-HSA-5673001 summary` (Reactome, `deadline-exceeded`) and `get article PPR1295425 fulltext` (Europe PMC, `deadline-exceeded`).

## Starts from

`SourceSpec` `deadline` and `command_budget` in `crates/biomcp-fetch` and the adapters (`crates/biomcp-adapters/src/europepmc/mod.rs`, `crates/biomcp-adapters/src/reactome/mod.rs`), the configuration file reader in `crates/biomcp/src/config.rs`, `docs/configuration.md` ("Command deadlines").

## Decisions

- PM decision 2026-12-13: one setting, `source_timeout_seconds`, a table keyed by source name, with `all` as an optional default; each source's `SourceSpec` deadline stays the default when unset. A source's limit never exceeds the command budget unless the source already declares a larger `command_budget`; a configured source limit above the command budget raises that command's budget to match, the way `command_budget` does today.
- The `deadline-exceeded` source outcome states the limit in seconds and names `source_timeout_seconds`.
- Measure Europe PMC and Reactome response times from the nightly live check's own runs and raise their defaults as far as that evidence supports; record the numbers in the ticket's report. Europe PMC's default rises above today's 15 s: the public reply to issue 297 (2026-12-13) promises a longer default.
- The hosted service keeps its own deadline; a configured source limit does not extend a hosted call.

## Keeps

Every other source's default; the hosted deadline; cancellation and pacing behavior.

## Proof

A case with a replayed slow source that fails at its default and passes with `source_timeout_seconds` set; a case whose `deadline-exceeded` outcome names the limit and setting; `make docs-check`; the fast check; the nightly live check once after landing.

## Defers

Nothing.
