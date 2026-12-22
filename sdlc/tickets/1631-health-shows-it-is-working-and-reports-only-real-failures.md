# 1631 — Health shows it is working and reports only real failures

Status: COMPLETE.
Landed: ef6ae6d0192ac747817f53265ed0a60b79972009
Kind: bug.
Milestone: 1.0.1.
Worth: B, because the newcomer waited 16 seconds with no sign of progress, and sources that were never asked are reported as failed.
Reported by: [the newcomer test of the released 1.0.0](../records/2026-12-21-newcomer-test-of-1-0-0.md), concern 7. The false failures were seen in three runs of 1.0.0 that checked it.
Found in: 1.0.0.
Files: crates/biomcp-query/src/health.rs, crates/biomcp-query/tests/health.rs, crates/biomcp/src/command/maintenance.rs, crates/biomcp/src/output.rs, crates/biomcp/tests/runner/configuration.rs, release/notes.md

## Outcome

On a terminal, `biomcp health` says at once that it is checking and how long that can take. It says a source failed only when it asked that source and got no good answer.

## Evidence

Released 1.0.0, 2026-12-21, no keys: in each of three listed runs, `fda-safety-signals` and `fda-withdrawn-approvals` came back `failed`, `deadline-exceeded`, with `latency_ms: 0`. A run on a terminal took 20 seconds and printed nothing until the end.

A first gene lookup on a terminal does print "First-time download of hgnc." (`crates/biomcp/src/output.rs`), so that part of the newcomer test did not hold there.

## Likely cause, to confirm

`run` in `crates/biomcp-query/src/health.rs` gives all sources one shared deadline, 20 seconds by default. Sources that wait their turn, for instance behind another request to the same publisher, reach it before they are asked.

## Decisions

- PM decision 2026-12-21: find what those two wait for first. If each can be asked in time, do that.
- Print the progress line to standard error, only on a terminal, the way the first-time download line does.
- A source still not asked when time runs out is reported as not checked, never as failed, with a hint to raise the limit. **Use the existing `skipped` state. Add no new status.**

## Keeps

A source asked and too slow still reports `deadline-exceeded` with its real time (`health_budget` in `crates/biomcp/tests/runner/configuration.rs`).

`clingen` also failed in every run, as `rejected` after about 4 seconds. That is a real answer, so it is outside this ticket. Check it, and file it separately if BioMCP sends a bad request.

## Proof

- A replay where one publisher's queue uses the whole limit reports the waiting source as `skipped`. It reports `failed` today.
- On a terminal, the line appears within a second. With output captured, standard error stays empty.
- Three live runs with no keys show no `failed` source with `latency_ms: 0`.

## Report

Built December 22, 2026. The fix is in 8ef5d422e.

### Cause

Confirmed in the code, with one correction. `fda-dsc`, `fda-safety-signals` and `fda-withdrawn-approvals` are pages on www.fda.gov, and FDA's robots.txt asks for 30 seconds between requests. They share one queue in `crates/biomcp-adapters/src/quotas.rs`. The first is asked. The other two would need turns at 30 and 60 seconds, past the 20-second limit, so the queue gives up on them at once. That is why they showed 0 ms. They can't all be asked in 20 seconds without breaking FDA's request, so they are skipped.

### What a person sees

| Time | Screen |
| --- | --- |
| 0.0 to 0.1 s | `biomcp: Checking every source. This can take up to 20 seconds.` |
| up to 20 s | Nothing more |
| 20.1 s | The reply |

The line goes to standard error, only when standard error is a terminal, so captured output stays clean even if a person typed the command. The first-time download line tests standard input instead. `--offline` and MCP calls print no line. The number is `command_timeout_seconds`.

A source that was never asked now reads `skipped` with no `latency_ms`. If time ran out, its notice says:

> BioMCP did not check FDA Potential Safety Signals: time ran out before its turn. To wait longer, raise command_timeout_seconds and source_timeout_seconds.fda-safety-signals in config.json.

A second notice gives FDA's 30-second interval. With both limits at 90 seconds, a replay asks all three.

### Proof

- `source-controls/health-skips-sources-never-asked`: on the code of 902857256 it fails with `"source":"fda-dsc" ... "state":"failed","reason":"deadline-exceeded","latency_ms":20000`. It passes on 8ef5d422e.
- `source-controls/health-progress-on-a-terminal`: on 902857256 it fails with "the terminal showed nothing while a source was asked". It passes on 8ef5d422e. It holds the only source until the line appears, and checks that captured standard error is empty. It allows 2 seconds, twice the ticket's limit, for a busy machine; the live runs took 0.04 to 0.14 seconds.
- Also passing: the other health cases, including `health_budget`, the health test in `biomcp-query`, 13 pacing tests in `biomcp-fetch`, workspace lint and the ratchets. No full check was run, as instructed.

### Live runs

**These runs were not keyless, as the proof asks.** The shell had keys set for NCBI, NCI, Semantic Scholar and AlphaGenome, and I didn't clear them. All three runs are used, so I made no more. The three FDA sources use no key. No run shows a `failed` source with `latency_ms: 0`. The series started with an empty home folder, and the runs were 35 seconds apart.

| Source | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| `cellosaurus` | failed `deadline-exceeded`, 20.0 s | failed `deadline-exceeded`, 20.0 s | failed `deadline-exceeded`, 20.0 s |
| `cpic` | ok, 0.6 s | ok, 0.2 s | ok, 0.5 s |
| `clinpgx` | ok, 0.8 s | ok, 0.5 s | ok, 0.4 s |
| `gtr` | ok, 0.4 s | ok, 0.1 s | ok, 0.3 s |
| `who-ivd` | ok, 4.7 s | ok, 3.8 s | ok, 4.3 s |
| `who-pq` | ok, 5.4 s | ok, 4.5 s | ok, 5.0 s |
| `fda-cdx` | ok, 0.6 s | ok, 0.3 s | ok, 0.4 s |
| `fda-pma` | ok, 1.7 s | ok, 0.5 s | ok, 0.7 s |
| `fda-510k` | ok, 0.7 s | ok, 0.3 s | ok, 0.8 s |
| `fda-device-recall` | ok, 1.2 s | ok, 0.7 s | ok, 0.6 s |
| `gwas` | ok, 0.8 s | ok, 0.7 s | ok, 0.6 s |
| `myvariant` | ok, 1.3 s | ok, 0.3 s | ok, 1.3 s |
| `car` | ok, 0.6 s | ok, 0.3 s | ok, 0.4 s |
| `mutalyzer` | ok, 0.7 s | ok, 0.6 s | ok, 0.7 s |
| `variantvalidator` | ok, 0.9 s | ok, 0.6 s | ok, 0.8 s |
| `ctgov` | ok, 0.2 s | ok, 0.2 s | ok, 0.3 s |
| `hgnc` | ok, 1.0 s | ok, 0.7 s | ok, 0.9 s |
| `mygene` | ok, 0.7 s | ok, 1.3 s | ok, 0.5 s |
| `oncokb` | skipped `no-key` | skipped `no-key` | skipped `no-key` |
| `alphagenome` | skipped `rejected` | skipped `rejected` | skipped `rejected` |
| `gnomad` | ok, 0.5 s | ok, 0.1 s | ok, 0.3 s |
| `uniprot` | ok, 0.7 s | ok, 0.4 s | ok, 0.5 s |
| `interpro` | ok, 0.7 s | ok, 0.4 s | ok, 0.6 s |
| `complex-portal` | ok, 0.8 s | ok, 0.6 s | ok, 0.6 s |
| `reactome` | ok, 0.4 s | ok, 0.1 s | ok, 0.2 s |
| `wikipathways` | ok, 0.5 s | ok, 0.2 s | ok, 0.3 s |
| `civic` | ok, 0.5 s | ok, 0.2 s | ok, 0.4 s |
| `hotspots` | ok, 0.4 s | ok, 0.1 s | ok, 0.2 s |
| `clinvar` | ok, 0.3 s | ok, 0.2 s | ok, 0.3 s |
| `erepo` | ok, 0.3 s | ok, 0.1 s | ok, 0.2 s |
| `clingen` | failed `rejected`, 1.2 s | failed `rejected`, 1.1 s | failed `rejected`, 1.2 s |
| `gencc` | ok, 0.9 s | ok, 0.7 s | ok, 0.7 s |
| `hpa` | ok, 0.7 s | ok, 0.4 s | ok, 0.5 s |
| `pubmed` | ok, 0.3 s | ok, 0.3 s | ok, 0.4 s |
| `europepmc` | ok, 0.7 s | ok, 0.5 s | ok, 0.6 s |
| `litvar` | ok, 0.4 s | ok, 0.2 s | ok, 0.4 s |
| `litsense` | ok, 6.0 s | ok, 4.7 s | ok, 3.9 s |
| `pubtator` | ok, 0.3 s | ok, 0.2 s | ok, 0.3 s |
| `pmc-oa` | ok, 0.5 s | ok, 0.1 s | ok, 0.3 s |
| `icite` | ok, 0.4 s | ok, 0.1 s | ok, 0.2 s |
| `semantic-scholar` | ok, 1.0 s | ok, 0.8 s | ok, 0.9 s |
| `orcid` | ok, 0.4 s | ok, 0.1 s | ok, 0.2 s |
| `nci` | ok, 0.7 s | ok, 0.3 s | ok, 0.4 s |
| `cbioportal` | ok, 0.5 s | ok, 0.1 s | ok, 0.2 s |
| `mychem` | ok, 3.3 s | ok, 2.3 s | ok, 2.3 s |
| `chembl` | ok, 14.6 s | ok, 3.9 s | ok, 4.2 s |
| `opentargets` | ok, 0.5 s | ok, 0.2 s | ok, 0.3 s |
| `openfda-label` | ok, 1.4 s | ok, 0.9 s | ok, 1.5 s |
| `drugsfda` | ok, 0.7 s | ok, 1.2 s | ok, 0.9 s |
| `fda-drug-recall` | ok, 1.0 s | ok, 1.4 s | ok, 1.3 s |
| `ema` | ok, 0.9 s | ok, 0.1 s | ok, 0.2 s |
| `ddinter` | ok, 1.3 s | ok, 0.6 s | ok, 0.8 s |
| `ols` | ok, 0.8 s | ok, 0.5 s | ok, 0.6 s |
| `mydisease` | ok, 2.3 s | ok, 3.3 s | ok, 3.3 s |
| `monarch` | ok, 0.6 s | ok, 0.2 s | ok, 0.4 s |
| `hpo` | ok, 0.2 s | ok, 0.2 s | ok, 0.3 s |
| `seer` | ok, 0.3 s | ok, 0.2 s | ok, 0.3 s |
| `faers` | ok, 3.1 s | ok, 2.5 s | ok, 2.2 s |
| `maude` | ok, 2.7 s | ok, 2.3 s | ok, 2.6 s |
| `vaers` | ok, 1.1 s | ok, 0.8 s | ok, 0.7 s |
| `orphadata` | ok, 2.4 s | ok, 0.4 s | ok, 0.7 s |
| `who-eml` | ok, 0.6 s | ok, 0.4 s | ok, 8.3 s |
| `string-db` | ok, 0.7 s | ok, 0.2 s | ok, 0.3 s |
| `nih-reporter` | ok, 0.6 s | ok, 0.2 s | ok, 0.3 s |
| `fda-dsc` | ok, 0.6 s | ok, 0.4 s | ok, 0.4 s |
| `purple-book` | ok, 0.0 s | ok, 0.0 s | ok, 0.0 s |
| `fda-safety-signals` | skipped `deadline-exceeded` | skipped `deadline-exceeded` | skipped `deadline-exceeded` |
| `fda-withdrawn-approvals` | skipped `deadline-exceeded` | skipped `deadline-exceeded` | skipped `deadline-exceeded` |
| `dbsnp` | ok, 0.4 s | ok, 0.3 s | ok, 0.4 s |
| `fda-crl` | ok, 0.8 s | ok, 2.4 s | ok, 2.3 s |

`cellosaurus` was asked and didn't answer in 20 seconds. It alone made each run take the full 20.

### Choices and limits

- The rule covers every source that was never asked, not only the FDA ones. With a key set, `alphagenome` changes from `failed` to `skipped`, both `rejected`, because BioMCP has no health request for it.
- Which FDA source goes first is not fixed. It was `fda-dsc` in all three runs.
- `clingen` is now ticket 1658. Health asks for `https://search.clinicalgenome.org/kb`, which now redirects to `/kb/genes/curations` (HTTP 302, checked with curl). BioMCP follows no redirects and reports a 302 as `rejected`, so the stale address is ours. ClinGen itself answers.
