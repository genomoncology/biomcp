# 1658 — Health asks ClinGen for an address that still answers

Status: COMPLETE.
Kind: bug.
Milestone: 1.0.1.
Worth: C, because health calls a working source failed on every run.
Reported by: ticket 1631, which checked it.
Found in: 1.0.0.
Files: crates/biomcp-adapters/src/clingen/mod.rs

## Outcome

`biomcp health` reports `clingen` as `ok` when ClinGen answers.

## Evidence

In three live runs on 2026-12-22, `clingen` was `failed`, `rejected`, after about 1.1 seconds. It also failed in the three runs of 1.0.0 listed in ticket 1631.

Health asks for `https://search.clinicalgenome.org/kb` (`HEALTH_PATH` in `crates/biomcp-adapters/src/clingen/mod.rs`). That address now answers HTTP 302 and points to `/kb/genes/curations`. BioMCP follows no redirects and reports a 302 as `rejected`.

## Proof

- One live health run reports `clingen` as `ok`.

## Report

Built December 22, 2026. The fix is in baa227e31.

Health now asks for `/kb/gene-dosage/download`, the file `biomcp get gene` reads for ClinGen dosage. `HEALTH_PATH` takes the address from that read, so the two cannot drift apart.

### Why this address

Each answered 200 without a redirect in three to four requests on December 22, 2026.

| Address BioMCP already reads | Size | Time |
| --- | --- | --- |
| `search.clinicalgenome.org/kb/gene-dosage/download` (chosen) | 328 KB | 1.4 to 2.0 s |
| `search.clinicalgenome.org/kb/gene-validity/download` | 1,151 KB | 2.1 to 3.1 s |
| `actionability.clinicalgenome.org` summaries, adult and pediatric | 101 to 119 KB | 6.8 to 7.2 s |
| `ftp.clinicalgenome.org` region list | 100 KB | 0.2 to 0.3 s |

The region list is lighter, but it is on ClinGen's file server. Health asks the main ClinGen site, so using it would mean changing how the check is declared, not one address. It would also miss an outage of the site that serves validity and dosage.

### Proof

- New test `clingen_health_asks_for_a_file_gene_reads_use` in `crates/biomcp-adapters/tests/source_declarations.rs`. Its stand-in for ClinGen answers 200 only for the validity and dosage files and 302 for anything else. With the code of fa72be5b0 it fails with `reason: Rejected, status: Some(302)` after `GET /kb`. It passes on baa227e31.
- One live health run each, with an empty home folder and no keys:

| Build | `clingen` |
| --- | --- |
| Released 1.0.0 | `failed`, `rejected`, 1.1 s |
| baa227e31 | `ok`, 3.7 s |

- Also passing on baa227e31: all `biomcp-adapters` tests, its lint, formatting and the ratchets. No full check was run, as instructed.

In the live run on baa227e31, four other sources failed, as they did on 1.0.0: `cellosaurus`, `fda-safety-signals` and `fda-withdrawn-approvals` (`deadline-exceeded`) and `semantic-scholar` (`rate-limited`). They are outside this ticket.

No command, option, listed value, JSON field, schema number or cache version changes.
