# 1481 — Landing gate runs only the families and scripts a batch changes

Status: COMPLETE.
Landed: c615ac6b5ae7c354f086b5a7fb8d679ac899bfc1

## Outcome

A landing whose change stays inside one or a few families runs only those families' cases and library tests, and runs the Python script tests and release tests only when the change touches what they check. A typical single-family landing gate takes under 20 minutes instead of about 41. The backstop and the final release still run everything.

## Why

Jarvis asked for the gate's cost by stage (question 1338). Gate m5:720 (ticket 1475, 8 changed paths, all FAERS) took 2453 s:

- cases: 713 s, for 1,793 cases
- script tests: 538 s
- other pre-job work (lint, ratchets, tools): about 390 s
- changed library tests: 317 s
- release tests: 120 s
- secrets: 96 s
- site build: 52 s

All other stages were under 40 s each.

It ran every case (`check-paths ... checks=all cases=all`) because the path map (1453) knows adapter folders but not the per-family modules in `crates/biomcp-query/src/`, `crates/biomcp-types/src/` and `crates/biomcp/tests/runner/`. So `adverse_event.rs`, `adverse_event/oversize.rs`, `biomcp-types/src/adverse_event/query.rs` and `tests/runner/faers_search*.rs` each select everything. Separately, the landing gate runs the script tests (538 s) and the release tests (120 s) on every landing, whatever changed. The build-efficiency skill (repos/agents/skills/build-efficiency.md) says a landing runs a short gate and the backstop runs the full suite.

## Starts from

`scripts/check-paths.json` and `scripts/check_paths.py` (1453), `scripts/landing_gate.py` and the `pre-job` target in the Makefile.

1. Map each family's query, types and runner modules to that family's case folders and library tests, as the adapter folders are mapped. Keep genuinely shared modules on `all`.
2. Make `script-tests` a path-selected stage: `scripts/**`, the Makefile and `sdlc/relay.json`.
3. Make `release-tests` a path-selected stage: release, packaging and schema-release inputs.
4. Keep the cross-adapter-caller and protocol-trial rules 1453 added.

## Keeps

- Secrets, rights, audit and the docs and public-name check still run at every landing.
- An unmapped path still runs everything.
- The backstop (`make full-suite`) is unchanged.
- No case is skipped when its family changed.

## Proof

- `scripts/test_check_paths.py` cases for the new rules, including 1475's eight paths, which must select only adverse-event cases plus docs and site.
- One gate on a real single-family batch: per-stage times before and after, stated in the ticket.

## Developer notes

- Families: `scripts/check-paths.json` gains `families`, each query and types module a family owns mapped to its command (19 commands, read from the command table in `crates/biomcp-types/src/query/commands.rs`, plus `adverse_event_maude` for MAUDE reports). `{family}` in a rule matches only those modules, so `run.rs`, `context.rs`, `nci_search.rs`, `store/`, `types/src/query/` and `types/src/response/` still match no rule and run everything, as does any new module.
- A family module runs the Rust group, the site build and the new `cases-for:FAMILY`: the case folders of the family's command and of every family or adapter whose code uses the family's code, followed transitively. "Uses" is read from the code: a module path (`crate::drug::...`, grouped `use crate::{gene::...}`) or an item a crate root re-exports from the family (the types crate keeps family modules private and re-exports their items, so other code writes `biomcp_types::AdverseEventSearch`). A command's folders are `tests/cases/COMMAND` and every folder with a case that names the command as a list item or value (`[search, adverse-event, x]`, `"name": "adverse_event"`), not inside prose or a path. Adapters that use the family's types add their `cases-using` folders. Protocol trials still all run; the cross-adapter rule is unchanged.
- 1475's eight paths select the Rust group, the site build, the docs tests and the case folders adverse-event, diagnostic, grammar, help, local, mcp, reach, same-question, saved and search (452 of 1,334 YAML cases), with every protocol trial, and no script or release tests. Diagnostic is there because `crates/biomcp-query/src/diagnostic/recall.rs` builds an `AdverseEventSearch`, which 1475 changed; the other folders hold cases that run adverse-event or diagnostic commands (help listings, refusals, typed MCP calls, reach cases). Hub families select nearly every folder: gene, drug, variant and article are used by most other families.
- Runner modules named for a family (`{family}_*.rs` and the FAERS, MAUDE, Purple Book, label, HGNC, Orphadata, WikiPathways, NCI and recurrence modules) run the Rust group, that family's cases and the docs tests. A test traces the modules the YAML case code uses (from the runner's `mod.rs` outside its trial lists) and fails if it reaches one of them; it reaches `pathway_budgets` (execution), `trial_get` and `vaers` (research) and `diagnostic_retirements` (configuration), so those run everything. The docs tests run on these changes so the trace runs when it can break.
- `script-tests` and `release-tests` are landing stages of their own, out of `pre-job`. They run when every check runs: `scripts/**`, the Makefile, `sdlc/relay.json`, `release/**`, Cargo files and every other unmapped path. The one narrowly mapped release input, `sdlc/planning/slices/gene.md` (the release gate copies it as provenance), selects `release-tests`. The script tests run with `BIOMCP_LANDING_GATE=` as they did inside pre-job. When pre-job runs but the script and release tests do not, the docs tests run on their own. `make full-suite` is unchanged: its docs-check runs both.
- Expected effect on a 1475-like gate (job 720, 2,453 s): script tests (538 s) and release tests (120 s) no longer run. Cases save less than the case counts suggest: in the narrowed handoff check job 631, the protocol trials alone (574 trials, which every narrowed run keeps) took 572 s, while 35 grammar and 12 pgx YAML cases took 14 s and 4 s. So the gate should land around 25 to 30 minutes, not under 20. What remains is mostly the protocol trials, check-cheap inside pre-job (about 490 s) and the library tests (317 s).
- Not done: library tests stay crate-level (`changed_library_tests.py`); a types change still selects every dependent crate. Narrowing them, or the protocol trials, by family is the next saving and a separate decision.