# 1453 — Checks run only what a ticket's paths can break

Status: COMPLETE.
Landed: 5abbb90467f956aa8373af962ace1b69e654c13b

## Outcome

A ticket's developer check and its landing gate run only the checks that cover the paths it changed. A change only under `sdlc/` or docs runs no build; a change in one adapter runs that adapter's cases, the shared guards and the lints, not the whole suite. The full suite still runs in the backstop run on landed main.

## Why

Ian, 2026-12-10, through Jarvis (`skills/project-manager.md`, "Throughput across all teams"): test what the change can break, and be a good neighbour on shared machines. Today every core fast check runs about an hour on the build machine whatever the ticket touched, and a landing gate longer.

## Starts from

- Starts from: the `handoff-check` and `landing-gate` Make targets and what they run; ThinkThen's `scripts/gate-paths.json` and how its gate reads it; the crate and case layout under `crates/` and `tests/cases/`.

## Keeps

- Keeps: every check that runs today still runs for some path; anything not mapped runs everything; the docs check and public-name check always run.

## Proof

- Proof: the map file and its reader with tests; a timed fast check on a docs-only change, an adapter-only change and a shared-type change, before and after; a deliberately broken adapter change still fails its mapped check; the fast check.

## Added 2026-12-11

Any change under `site/`, or to text the site generates pages from (source cautions, help, reply schemas), runs `make site-build` in the fast check. Landing gate m5:584 failed because 1465 edited `site/src/data/source-cautions.md`, its fast check never ran site-build, and the generated openFDA page went stale; the 1470 backstop failure was the same class.

## Report

What changed:

- `scripts/check-paths.json` maps paths to checks; `scripts/check_paths.py` reads it. The change is HEAD against its merge base with `origin/main` (`CHECK_PATHS_BASE` overrides). A path no rule matches, a rule naming `all`, a missing base, or HEAD on its base runs everything. Rules: `sdlc/**` runs nothing except the feature list, gate settings and data (all) and planning pages (ratchets, site build); public docs run the docs check, and at landing the first-read check; embedded docs run all; `site/**` and the docs the site generates pages from run `make site-build`; one adapter folder `crates/biomcp-adapters/src/{adapter}/**` runs the Rust lints and guards, its crate's tests, the site build and the case folders whose cases or replay folders name its source (every case when none do); shared adapter modules run all; one case folder runs its cases and the Rust checks.
- `scripts/landing_gate.py` runs only the selected stages at handoff and landing. The handoff check now runs `make docs-text-check` (the docs and public-name check, about 12 seconds) for every change, `make docs-tests` (the docs check on copies of the real docs, release doc tests and the path rule's tests) when docs paths or anything unmapped change, and `make site-build` when selected. At landing, rights, audit and secrets always run, and the docs stages run on their own when `pre-job`, which holds them, does not. `--full` (the backstop) is unchanged.
- Makefile: `cases` takes `CASE_FILTERS` (one cargo run per case folder, every folder runs before it fails); new `docs-text-check` and `docs-tests`; `first-read-check` now builds the binary it reads, since a docs-only landing runs it without `pre-job`; `script-tests` runs `scripts/test_check_paths.py`.

Choices to review:

- Docs at landing still run `first-read-check`, which builds the binary: documented example calls are checked against the program, so a docs edit can break it. The fast check for docs runs no build, as the Outcome asks.
- An adapter change runs the site build, since the site's source pages come from each adapter's declared facts.
- Adapter case selection is by case folder, not single case, and does not run Rust protocol trials in `crates/biomcp/tests/runner`; those run whenever biomcp's crates change and in the backstop.
- `tests/replies/**` and `tests/fixtures/**` are left unmapped (run everything): runner code reads many reply folders by path, so a folder-to-case map would drift.

Measured (handoff check, `make handoff-check`):

| Change | Before | After |
| --- | --- | --- |
| docs only (`docs/development.md`) | about 3,100 s | 259 s on the M5 (job m5:597); 424 s on the overflow host (its job 212), of which docs-tests 321 s |
| sdlc only | about 3,100 s | docs check and secrets only, about 90 s (secrets 70 s, docs check 12 s) |
| adapter only (`hpa/map.rs`) | about 3,100 s | 1,139 s on the M5 (m5:597), cases 46 s for `/gene/` and `/view-empty/`; that run included the docs tests (243 s), which an adapter change no longer runs |
| shared type (`biomcp-types`) | about 3,100 s | everything, as before, plus the site build and docs stages; the final fast check on this branch, which changes `scripts/` and so runs everything, measures it |

Before is path-independent: every fast check ran the same stages. The median of 14 passing fast checks on the M5 builds queue on 2026-12-10 and 11 was about 3,100 s (range 1,706 to 3,570 s; cases alone 1,350 to 1,920 s).

A deliberately broken adapter change (HPA main and additional subcellular lists swapped) failed in its mapped cases stage in 440 s: `gene-expression/gene/sections/expression-container-refused.yaml`, `expression-optional-members.yaml` and `expression-refused-members.yaml` (m5:597). The proof jobs set `CHECK_PATHS_BASE`, `LIBRARY_TESTS_BASE` and `TOOL_PROOFS_BASE` to the branch tip so each throwaway commit was the whole change.

Most current family tickets still change `Cargo.toml` (the BioData pin) or `crates/biomcp-types/`, so they still run everything; the gain is for docs, site, plan, single-adapter and case-only tickets.

Review fixes:

- A narrowed case run also runs every Rust protocol trial in the case runner (`--skip=.yaml`): 577 of the 1,898 trials are protocol trials named for their feature, such as `clinpgx-annotations/...` or `trial-get/...`, so no case folder filter selected them, and an adapter change skipped its own trials.
- `cases-using:ADAPTER` also names the sources of adapter folders that call the adapter's code (myvariant calls clinvar, openfda_label drugsfda, reactome hgnc, maude faers, purple_book fda_cdx, europepmc pubmed), found by reading the adapter folders; shared modules are left out.
- A change under `tests/cases/` runs every case and the site build: the program embeds case calls as help examples, which other folders' cases, the protocol trials and the site's reference pages read.
- A branch that differs from its base in no path runs everything, as a wrong base would.