# 1516 — Each source's time limit is configurable and Europe PMC and Reactome get measured defaults

Status: COMPLETE.
Landed: f451054d9b506ecc5cb779d92b2c61ebcff15f78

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

## Measurements (2026-12-13)

From the nightly live check's own attempt records (`live-check-attempt` rows, elapsed milliseconds per command, about 38 nightly runs each):

| Command | Runs | Median | 90th percentile | Slowest | Deadline outcomes |
| --- | --- | --- | --- | --- | --- |
| `search pathway 'Signaling by EGFR'` (Reactome) | 38 | 254 ms | 369 ms | 8,072 ms | 1, Reactome at its 8 s limit |
| `get pathway R-HSA-5673001 summary` (Reactome) | 38 | 617 ms | 723 ms | 8,067 ms | 1, Reactome at its 8 s limit |
| `search article AKT1 E17K` (Europe PMC among others) | 39 | 1,833 ms | 4,165 ms | 7,266 ms | 2 for Europe PMC, both ending near 3.4-4.2 s, under its 15 s limit |
| `article citations 17611497` | 37 | 2,032 ms | 5,798 ms | 10,240 ms | none |

Every successful Reactome reply arrived within 1.5 s; each Reactome failure ran the full 8 s, so it was a stalled request, not a slow answer a longer limit would have caught. No recorded Europe PMC request ran out of its 15 s limit, and the nightly records hold no run of `get article PPR1295425 fulltext`. The nightly evidence alone supports no raise. Per the PM decision of 2026-12-13 (the public reply to issue 297 promises a longer default), Europe PMC rises from 15 s to 20 s, the default command budget, which is the most a default command allows without giving Europe PMC its own command budget. Reactome stays at 8 s. `source_timeout_seconds` lets a user who sees the 7-30 s answers in issue 297 wait longer.
