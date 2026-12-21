# Root cause analysis: names resolve to the wrong record, or to "partial", across commands (2026-12-08)

Read-only. Code read at origin/main 6c875b51a (which includes 1407) and on the ticket branches for 1409 (d40e8b8c4), 1410 (adc8df6ae), 1412 (727e7ac13) and 1413 (26ecb08f3). Live probes ran on one build of 6c875b51a on 2026-12-07, from a clean home folder; see "Live check on main".

## Short answer

- **What keeps happening.** A name that a person would read as one thing (hydrocortisone, Plavix, HER2, aspirin) is turned into a source record or a name list in a different way by each command, so the same question gets a different record, a different count, or a false zero. Each ticket so far fixed one command for the name that exposed it.
- **Root cause.** There is no single step that answers "what does this name mean" before a command reaches a source. Commands take the typed name as free text and each `search.rs` calls one of several helpers, at a point of its own choosing, with its own rule for ambiguity, failure and how many names to keep. Nothing in the types stops a command from sending an unresolved name to a source.
- **Why the gates miss it.** Every check that runs in a gate replays saved replies for the names that were already known to fail, and each 1405 case exercises exactly the path that was patched. The only tool that can see this class, asking the same thing several ways live on many names, prints replies and asserts nothing, and no gate runs it.
- **The one change that prevents the class.** First make the live same-question sweep assert and run nightly and at qualification (ticket A below): it is cheap and it would have caught every case listed here. Then replace the per-command drug and gene name handling with one resolver each (tickets B and C), so a fix made once holds everywhere.

## 1. The cases

Counted from the tickets, the 2026-12-08 adversarial review and the code. Nine tickets and three review findings.

| Case | Command | What went wrong | Where the name is handled |
| --- | --- | --- | --- |
| 1403 | drug label history | Same question in two wordings, different answers | label history find |
| 1404 | trial, article, FAERS, label searches | Widening trusted short codes and junk synonyms | `drug/name_fit.rs` |
| 1405 | every command | Umbrella: same question, same answer | patched in 26 files across 8 commands (00269b1c4) |
| 1407 | get drug | Score tie: dilevalol opened the hydrochloride | `drug/name_pages/mychem.rs` ranking |
| 1409 | get drug | Higher-scored salt beats the own-name record (hydrocortisone, prednisolone, calcium, zinc) | same ranking |
| 1410 | get drug | Antibodies partial, MyChem failed | MyChem record read by key (`mychem/mod.rs`) |
| 1412 / review B2 | search pgx | Plavix, Coumadin, paracetamol: complete 0 or absent | `pgx/search.rs` |
| 1413 / review B3 | search variant | HER2, MLL2, TAZ, p16: complete 0 | `variant/search.rs` |
| 1417 / review S2-S5 | phenotype, protein, variant, article, gene | Alternate IDs, accession-shaped symbols, merged rsIDs, other ID forms | each command's own parser |
| Review B1 | search article | A ChEMBL synonym with "#" broke the PubMed term: complete 0 | `pubmed/query.rs:13-14` |
| Review B5 | get drug and every widened search | Enhertu, Humira, noradrenaline, Adriamycin open other records; aspirin, paracetamol, T-DXd give other totals | get-drug ranking vs search widening |
| Review S5 | diagnostic, get gene | PD-L1 / PDL1 / CD274 disagree; TTF1 vs TTF-1 | each command's own matching |

## 2. Sorted by cause

All twelve are real product bugs that the checks failed to find, not test or environment waste. They fall into four groups.

**Group A: get drug picks a record by MyChem's text score (1407, 1409, review B5 record choices).** `get drug` asks MyChem a free-text query (`crates/biomcp-adapters/src/mychem/name_hits.rs:8-48`, through `crates/biomcp-query/src/drug/name_pages/mychem.rs:46-47`) and ranks the hits by score, then brand before generic, then own name (`name_pages/mychem.rs:194-212`; the ranking text at `:181-186`). MyChem's score measures text match, not which record a person means, so each wrong pick has needed a new tie-breaker: 1407 added "own name on a tie" (`name_hits.rs:83-86, 173-179`), 1409 makes own name beat score unless the name is itself a salt (branch commit 319a623aa, 380-name record `sdlc/records/2026-12-07-drug-own-name-comparison.md` on the branch). Each rule fixes its names and moves others: the 1409 record shows the first version moved 64 salt names and three brands the wrong way before it was narrowed, and the review found `noradrenaline` opening a sparse record by the new rule on the branch, where main opens Norepinephrine (live check below). `noradrenaline` is not among the 1409 branch's 380 comparison names (`sdlc/records/1409/drug-names.txt`), so its own comparison could not see it.

**Group B: searches widen a name without ever choosing a record (1404, 1412, review B1 and B5 totals).** Searches do not use the get-drug choice at all. `crates/biomcp-query/src/drug/search_names.rs:76-146` walks MyChem's phrase query (`mychem::name_records`, `crates/biomcp-adapters/src/mychem/mod.rs:128-171`), then MyChem's ChEMBL copy (`search_names.rs:303`), then one openFDA label (`:324`), and takes the names of whichever answers first for the typed text. So the typed name decides which record supplies the names, which is exactly what the review saw ("the names stated by chembl record CHEMBL112" for acetaminophen, "mychem record ..." for paracetamol). Then each caller uses that result differently:

| Caller | Helper | Salt-to-molecule step (1405) | Names used | Lookup failure |
| --- | --- | --- | --- | --- |
| FAERS (`adverse_event/names.rs:126-142`) | `gather` | yes (`name_gather.rs:46-51`) | all that fit | `unfinished` flag kept |
| drug label, recall, Drugs@FDA, EMA, DSC (`drug/widen.rs:102`, callers `recall.rs:25`, `drugsfda/applications.rs:82`, `ema.rs:59`, `dsc.rs:34`, `openfda_label/names.rs:17`) | `gather` | yes | all that fit | partial (`widen.rs:376-378`) |
| trial (`trial/drug_names.rs:33`) | `resolve` | **no** | all that fit | `failed` kept |
| article (`search_names.rs:491-509`) | `resolve` | **no** | all that fit | caller decides |
| pgx CPIC (`pgx/search.rs:49-62`) | `resolve` | **no** | **first 4 others, list order** (`:30`, `:62`) | **ignored**: `resolved.failed` is never read |
| pgx ClinPGx (`pgx/search.rs:156-175`) | none | no | **typed name only** | n/a |
| get drug (`drug/resolve/named.rs:20-80`) | `name_pages` ranking | own rule | one record | own rule |

Plavix is the clearest case: MyChem states four salt spellings first, `pgx/search.rs:58-62` tries only those four, and the salt-stripping that would yield "clopidogrel" lives only in `gather` (`name_gather.rs:127-161`), which pgx does not call. There are also two salt word lists: `name_gather.rs:85-115` (29 words, 1409 adds two more) and `DrugNameMatch::SALT_OR_ESTER_WORDS` in `crates/biomcp-types/src/drug/name_match.rs:39-57` (17 words), plus a third salt rank for labels (`crates/biomcp-adapters/src/drugsfda/map.rs:80`). Review B1 is the same group: the widened names go into a query as they come from the source (`crates/biomcp-adapters/src/pubmed/query.rs:13-14`), with no cleaning step that every provider shares.

**Group C: gene names share a resolver but not a policy (1413, review S3, S5).** `crates/biomcp-query/src/gene/resolve.rs:216-249` (`named_genes`) is the shared HGNC resolver, and its own comment says every command should answer for the same genes. But each caller chooses when to call it and what to do with the answer:

| Caller | When | Ambiguous alias |
| --- | --- | --- |
| trial (`trial.rs:372-400`) | before searching | partial, candidates |
| article (`article/term.rs:44-70`) | before searching | per its own match |
| search variant (`variant/search.rs:24-56`) | **only after a zero, and only with `--protein`** (`:30`) | **answer as typed, no notice** (`:48`) |
| variant recurrence (`variant/recurrence.rs:202-215`) | before | **exact symbol only** |
| get protein (`crates/biomcp-types/src/protein/query.rs:42-47`) | accession shape tried first | symbol never tried |

HER2 without `--protein` never reaches HGNC, so ClinVar's zero is returned as complete.

**Group D: ID forms read by each command's own parser (1410, 1417).** 1410's cause, per its branch, is that all-digit MyChem record keys were read as PubChem compound numbers (branch commits 8361ded8d, 132cb174c, new `mychem/by_key.rs`); 1417 lists alternate HPO IDs, merged rsIDs, `NCBIGene:`, `_HUMAN` and PMC-only IDs. These are separate adapter and parser bugs, not ranking, but they share group A-C's symptom and escaped the same way (section 4).

## 3. Why, until a cause the team can change

1. Why does the same name give different answers? Because `get drug`, each widened search and each gene-taking command turn the name into a record or a name list by different code (tables above).
2. Why is there different code? Because there is no single "what does this name mean" step that commands must go through. Search queries carry the name as free text (`PgxSearch::drug() -> Option<&Text>`, `crates/biomcp-types/src/pgx/query.rs:106`; trial interventions and article drugs likewise), so a command can reach a source with the typed text, and each `search.rs` decides whether, when and how to resolve it.
3. Why did fixes not converge? Because each ticket was scoped and proved per command and per name. 1405 patched eight commands in place (00269b1c4: `pgx/search.rs` +58, `variant/search.rs` +42, `article/term.rs`, `protein/get.rs`, `study/get.rs`, `drug/resolve/named.rs`, `name_gather.rs` ...), each patch shaped to the case that proved it. 1407 and 1409 each added a ranking rule to one function. 1412 and 1413, as written, would add a fifth and sixth local patch (`1412`: "Changes: `crates/biomcp-query/src/pgx/`"; `1413`: "Changes: `crates/biomcp-query/src/variant/`").
4. Why did the checks pass? Section 4. In short, the cases are written after a bug is found and replay saved replies for that name, so they prove the patch, not the class.

The cause the team can change: **name resolution is a per-command habit with no shared entry point, and the only check that compares commands is not a check.** Neither is a model or agent failure; the code and the gates allow it.

## 4. Why the tests and gates did not catch it

- **The same-question cases prove the patched path only.** `tests/cases/same-question/pgx-drug-names.yaml` asks fluorouracil, 5-FU and Adrucil, whose other names happen to put "fluorouracil" in the first four; Plavix, whose first four are salts, was never asked. `tests/cases/same-question/variant-gene-alias.yaml` asks HER2 only with `--protein S310F`, the one path `variant/search.rs:30` resolves; `--gene HER2` alone was never asked. Both cases pass on main while B2 and B3 fail.
- **Saved replies freeze the source.** MyChem's scores and hit order decide group A, and they are recorded for the dozen names in the cases. A ranking rule that is wrong for hydrocortisone cannot show up in a replay of dilevalol. Every ticket's proof clause asks for "a case from saved replies that fails before the change", which by construction is written after the bug is known.
- **The live sweep asserts nothing and is in no gate.** `scripts/same_question_sweep.py:1-12` says it prints each reply; it has no comparison or exit on disagreement. `tests/same-question-sweep.json` holds 126 groups, mostly flagship names (BRAF, ERBB2, TP53, imatinib). No Makefile target, `scripts/landing_gate.py` or release workflow line runs it (`git grep same_question origin/main -- Makefile scripts/landing_gate.py .github release` finds nothing).
- **The nightly live check checks shape, not agreement.** `scripts/nightly_live_check.py:21-48` runs 25 fixed flagship commands and checks each is complete and non-empty.
- **The comparison tool that found 1409 and 1410 lives only on ticket branches.** `scripts/drug_name_compare.py` (92 lines) is on both the 1409 and the 1410 branch as separate copies, and not on main or in any gate.
- **"Complete" does not require a settled name.** Widened searches stay complete with names left out (review B5, "Left out 79 of 109 names"), pgx stays complete when the name lookup failed (`pgx/search.rs` never reads `resolved.failed`), and search variant stays complete when HGNC was never asked.

## 5. Fixes, smallest first

| Fix | What it changes | Cost | Would have prevented |
| --- | --- | --- | --- |
| A. Asserting live sweep | Sweep groups declare what must agree; the script fails on disagreement; runs nightly and at qualification | Small: one script, a data file, two gate lines; live minutes per run | Detection of every case above before release (1409 and 1410 were in fact found by a live comparison) |
| B. One drug name resolver | `get drug` and every widened search resolve through one function to one record, then take names from that record | Medium: replaces `search_names::resolve`/`gather`/`article` and the pgx and ClinPGx handling; get drug keeps its record choice | 1404, 1407, 1409, 1412, B1, B5 |
| C. One gene name policy | Every gene-taking command resolves through `named_genes` before searching, with one rule for ambiguity and lookup failure | Small to medium: variant search, recurrence, protein get, diagnostic biomarker | 1413, S3, S5 |

Prefer removing the cause (B, C) over adding a check, but A comes first because it is cheaper than one more per-name ticket and is the only thing that finds the next member of the class. 1410 and 1417 (group D) are not prevented by B or C; A finds them.

## 6. Proposed tickets (at most three)

### A. same-question-sweep-asserts-live

- **Subject:** The live same-question sweep fails when answers disagree, and runs nightly and at qualification.
- **Scope:** Give each group in `tests/same-question-sweep.json` an `agree` rule (same record ID, same verdict, totals within a stated tolerance, or a named source difference the reply must state). Make `scripts/same_question_sweep.py` exit non-zero on a disagreement and print one line per failed group. Move `scripts/drug_name_compare.py` to main once, as part of the sweep. Add groups for ordinary names: the 380 names of the 1409 record as generic, brand, salt and code; the review's 132 probe groups; gene aliases that collide or are ambiguous (HER2, MLL2, TAZ, p16, TTF-1, PD1); ID forms from 1417. Run it in the nightly job and add a row to `release/qualification.md`. Known disagreements on day one are listed in an allow file with their ticket, so the gate is green only when nothing new disagrees.
- **Proof:** a run on 6c875b51a that fails on, at least, hydrocortisone, Plavix (CPIC and ClinPGx), HER2 (ClinVar), aspirin (FAERS) and paracetamol (trials), each named against its ticket; the same run with those in the allow file passes; a planted change that breaks `get gene HER2` fails the run.

### B. one-drug-name-resolver

- **Subject:** Every command that takes a drug name resolves it once, the same way, to one drug record.
- **Scope:** One function in `crates/biomcp-query/src/drug/` returns the drug a name means (record ID, ingredient record for a brand or product, base record for a salt, the record's names, and a verdict: resolved, several candidates, or lookup unfinished). `get drug` uses its record choice (the 1407 and 1409 rules move into it). Every widened search (trial, article, FAERS, label, recall, Drugs@FDA, EMA, DSC, pgx on both routes) takes its names from that record, not from whichever source answers the typed text, and maps "several candidates" and "unfinished" to `partial` in one place. One salt word list. Search query types carry the resolved drug, so no command can send an unresolved name. Names that contain a provider's query syntax are dropped in the shared step (B1). Absorbs 1412 and the open part of review B5; 1409 lands first and its rule moves here unchanged.
- **Proof:** ticket A's drug groups agree on this branch for every name the reviewer and 1409 listed, or the reply says why; `make handoff-check` passes; the 1409 380-name comparison shows no name moved to a worse record.

### C. one-gene-name-policy

- **Subject:** Every command that takes a gene resolves it through HGNC before searching, with one rule for aliases and ambiguity.
- **Scope:** One call in `crates/biomcp-query/src/gene/resolve.rs` used by search variant, variant recurrence, get protein (try a symbol when an accession-shaped input finds nothing), diagnostic biomarker filters and any other gene-taking command not already resolving first. One approved symbol: search it and say so. Several: `partial` with candidates. HGNC unreachable: `partial`, not complete. Absorbs 1413 and review S3; covers the gene part of S5.
- **Proof:** ticket A's gene groups agree (HER2 and ERBB2 in ClinVar; MLL2, TAZ and p16 partial with candidates; P2RY12 opens the protein), and existing gene cases pass.

## 7. Reach

The cause is in this repo's code and gates. One habit may be shared: ticket proofs that ask only for "a case from saved replies that fails before the change". If other product repos write proofs the same way, whoever owns the shared planning rules should hear of it, since the fix is a planning habit (pair each saved-reply proof with a live sweep group), not product code.

## Live check on main

One build of 6c875b51a, 2026-12-07, `--format json`, clean home folder. Each line is the command, the reply's status and the record or total.

| Command | Status | Record or total |
| --- | --- | --- |
| `get drug hydrocortisone` | complete | Hydrocortisone acetate (ALEXXDVDDISNDU-JZYPGELDSA-N) |
| `get drug Cortef` | complete | Hydrocortisone (JYGXADMDTFJGBT-VWUMJDOOSA-N) |
| `get drug prednisolone` | complete | Prednisolone phosphate |
| `get drug noradrenaline` / `norepinephrine` | complete | Norepinephrine, both (main; the 1409 branch differs per the review) |
| `get drug trastuzumab` | partial | ChEMBL record CHEMBL1201585 (MyChem failed; 1410) |
| `search pgx --drug Plavix --source cpic` | complete | 0 pairs; notice "Searched the names stated by chembl record CHEMBL1083385", 26 names stated, 4 tried |
| `search pgx --drug clopidogrel --source cpic` | complete | 2 pairs |
| `search pgx --drug Coumadin --source cpic` | complete | 0 pairs; names from "mychem record KYITYFHKDODNCQ-UHFFFAOYSA-M" (the sodium salt) |
| `search pgx --drug Plavix --source clinpgx` | absent, exit 1 | none |
| `search variant --gene HER2 --source clinvar` | complete | 0 |
| `search variant --gene ERBB2 --source clinvar` | complete | 850 |
| `search adverse-event aspirin` | complete | 888,306 |
| `search adverse-event "acetylsalicylic acid"` | complete | 988,615 |
| `search trial --intervention acetaminophen --count-only` | complete | 2,787; names from "chembl record CHEMBL112", 79 of 109 left out |
| `search trial --intervention paracetamol --count-only` | complete | 2,860; names from "mychem record RZVAJINKPMORJF-UHFFFAOYSA-N", 96 of 126 left out |

Every disagreement is marked `complete` except the ClinPGx absent and the antibody partial. The two trial notices show the group B cause directly: the typed name picked a different source record, so a different name list was searched.
