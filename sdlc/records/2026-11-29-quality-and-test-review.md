# Quality and test review, 2026-11-29

Ticket [1263](../tickets/1263-fable-high-quality-and-test-review.md). A read-only adversarial review of code quality and test trust, with [source and entity design](../planning/source-design.md) as its rubric.

## Snapshot and method

- **Snapshot:** main at `f03a232ab0825d56a86647bbe5b50a4161111f9b`, BioMCP 1.0.0, debug build. Nothing else was read. Every build, test and BioMCP command ran through `pm job` under this ticket, on the build machine and, for the load runs, on a slower four-core Linux machine.
- **Reviewers:** one lead (Fable, high effort), twelve fresh sub-reviewers and one fresh weigher. Seven sub-reviewers graded the rubric, one cluster of sources each; five took the ticket's other areas (next steps on every surface, test trust, reply honesty, code quality, docs against code). Each got the raw scope and no suspicions. The split was for coverage: 68 source rows by nine steps, three surfaces and about 2,700 test runs are more than one pass holds.
- **Evidence:** about 80 jobs. Probes ran live against the public sources with a private, empty configuration and cache. Records were sampled by class from each source, away from the records the fixtures lean on. Where an open source has its own API, the reviewers compared BioMCP's answer with a small direct read. FDA sites were never fetched directly, so every FDA total here is BioMCP's own.
- **Checked by the lead:** every finding marked "lead reproduced" below was run again by the lead (jobs j50289, j50360, j50371, j50372, j50375, j50379, j50388, j50394) and its cause read in the code. The others rest on one sub-reviewer's run and say so.
- **Keys:** the job environment carried keys for NCBI, Semantic Scholar, NCI and AlphaGenome. Reviewers unset them for the no-key probes; seven keyed AlphaGenome calls were made before that was noticed. No key value was printed.
- **Not judged:** clinical or biological correctness. Those questions are listed at the end for a clinical reviewer.

## Verdict

**Ready after the listed fixes.** The census fixes hold where they were aimed: the reviewers ran the witnesses of 33 of the tickets from 1202 to 1262 again, and each answers as its ticket says. Four fixes stop short of their stated outcome: 1208 for the ClinGen section (F6), 1256 for a first read that times out (F17), 1262 for its own witness (F4), and the fixes of 1219, 1224, 1228 and 1238, which each mended one route and left its siblings (F9, F18). Typed and compact next steps parse and run on every surface (0 refused of 802 followed). The landing gate can fail, and the three timing fixes of 1246, 1250 and 1257 hold under load.

But the two questions the ticket asks get the answer "not yet":

1. **Does the design process hold across all sources?** No. One source of 68 meets all nine steps (the Purple Book). The census's failure shape, "could not look" reported as "nothing there", is still present in new places: 15 sources fail step 3. A second shape is as common and was not in the census: the source answered "nothing" or "not this one" in its own words, and BioMCP reports a failure (15 sources fail step 4).
2. **Would the tests catch the pattern if it came back?** Mostly not. Every blocking finding below is a wrong result that the landing gate passes today, and several tests assert one of the faults as correct (F19). The general status check cannot see `absent`, `failed` with every source `ok`, a skipped row for a source the caller asked for, or a nested section status. A third of the weekly census classes are recorded at zero reach and pass at any measured reach.

**Twelve findings block 1.0.** Each is a wrong result on a path BioMCP teaches or offers, and each has a contained fix; the weigher put the whole set at six to eight developer days, mostly in parallel. The reviewer first marked sixteen. A fresh weigher checked each against the code and the recorded decisions, kept twelve (F5 and F13 only in part) and lowered four; [Weighing](#weighing) gives each ruling and the questions left for the owner. The table and the findings below show the weighed result and say where the two differed.

## What blocks, why, and the smallest fix

"Lead" means the lead reproduced it; "sub" means one sub-reviewer reproduced it and the lead read the code.

| # | What blocks | Why it is a wrong result | Smallest fix | Run by |
| --- | --- | --- | --- | --- |
| F1 | `get variant clinvar:N` or `VCV…` never asks ClinVar | A record ClinVar holds reads `absent`, or `failed` with every source `ok`; 14 of 20 records drawn by type did not come back `complete` | When identity finds nothing for a ClinVar ID, read the ClinVar record and return it as an unresolved candidate (about a day) | Lead |
| F2 | Stop-gain protein changes are never found | `search variant --gene FANCM --protein 'Q1701*'` is `complete` with 0 rows; the source spells it `p.Gln1701*`, which is not one of the four forms searched | Add the three-letter form ending in `*` (under an hour) | Lead, weigher |
| F3 | `--exact-condition` is case-sensitive, and BioMCP's own next step sends lower-case text into it | "breast cancer" finds 0 trials, "Breast Cancer" 13,680 | Offer the step only with a registered condition spelling from a returned row; say in help that the match is case-sensitive (two to four hours) | Lead |
| F4 | A drug name of ten capital letters or digits is read as an ID | `get drug NELARABINE` is `absent`; `nelarabine` is `complete` | Try an input that fits both the name and the ID grammar both ways (two to four hours) | Lead, weigher |
| F5 | DDInter says "no pair" when it could not resolve the partner | `--partner Coumadin` is `complete` with 0 pairs beside a notice that it cannot tell | `partial` with an entry for the unresolved name (an hour) | Lead, weigher |
| F6 | The ClinGen gene section is `complete` when ClinGen was not read | Disabled, or an actionability or dosage-evidence read failed: the reply still says `complete` | Roll the four part statuses into the section, its source row and `incomplete` (about 20 lines) | Lead, sub |
| F7 | `get article <DOI>` asks PubMed only | A DOI that Europe PMC holds reads `absent`; `author papers` steps lead there | Ask Europe PMC by DOI before `absent` (one to two days) | Lead |
| F9 | Obsolete IDs read as "nothing there" | `get phenotype HP:0000057 diseases` is `complete` with 0 (its replacement has 71); a trial search by an obsolete MONDO ID searches the words "obsolete …" and finds 0 | Apply the disease route's obsolete rule to these routes (about a day) | Lead, weigher |
| F10 | A `get` that the search itself offers returns `absent` | Device recall rows held only in the enforcement dataset | Read the enforcement record when the recall record is missing (half a day) | Lead |
| F11 | WHO Essential Medicines: `lopinavir/ritonavir` reads `absent` beside a failed lookup row | The list holds "lopinavir + ritonavir"; the docs say a failed lookup makes the reply `failed`, not `absent` | Let a failed lookup outrank "not found" (two hours) | Lead, weigher |
| F13 | A next step for a variant candidate carries no assembly | The step searches the hg19 index for a GRCh38 ID and finds 0 | Carry the reply's build in the step (an hour) | Lead |
| F16 | `sync gtr` runs out of time at the default limit and says `syncing` | It failed on every fresh store tried, with no notice and no next step; the docs' typed example needs it | Report a spent sync budget as `deadline-exceeded` so the existing notice fires; set GTR's default from a release-build timing (two hours and one measurement) | Two subs, weigher |

Marked blocking by the reviewer and lowered by the weigher: F8 (a documented choice, not a defect), F12 (a loud failure, fixed cheaply), the salt-name half of F5, two of the three steps in F13, F14 (first a question for a clinical reviewer) and F15. Each finding says why.

## Findings in rank order

Each finding gives its label, severity, whether it blocks 1.0 and why, the evidence, the smallest fix and what is uncertain. Commands are written as `biomcp …` and ran on the snapshot's binary.

### F1. Plain `get variant` on a ClinVar ID never asks ClinVar

Confirmed defect. High. **Blocks:** a ClinVar record reads as absent.

- `biomcp get variant clinvar:217107` and `biomcp get variant VCV000217107` return `absent`, exit 1, with source rows `myvariant ok` and `car ok`. `biomcp get variant clinvar:217107 clinvar` returns three ClinVar rows. `clinvar:686612` (a copy-number gain) and `clinvar:96966` (protein only) behave the same. `biomcp get variant clinvar:1527616` returns `failed`, exit 4, with every source row `ok` (j50371).
- A sub-reviewer drew 20 IDs by variation type from ClinVar's own index: 6 `absent`, 3 `failed` with every source `ok`, 3 `partial`, 2 timeouts, 6 `complete`. All 14 that were not `complete` return ClinVar rows when the `clinvar` section is named.
- Cause: `crates/biomcp-query/src/variant/mod.rs:45` sends only RCV, SCV and versioned VCV inputs to ClinVar. Other ClinVar IDs go to MyVariant.info and then the Allele Registry (`variant/identity.rs`), and ClinVar itself is not asked unless a section names it.
- No check sees it: the weekly census and the reach cases call `variant assertions clinvar:N`, which goes straight to ClinVar. One refusal even points into it: `variant assertions clinvar:217107 --source erepo` suggests `get variant clinvar:217107`.
- Fix: when the input is a ClinVar ID and identity finds nothing or drops its rows, read the record from ClinVar and return the unresolved candidate that the section route already builds, with allele-keyed sections marked `no-join-id`. About a day with cases from the sample.
- Uncertain: the share across ClinVar. The sample is by type, not weighted; copy-number gains and losses alone are about 50,000 records.

### F2. Stop-gain protein changes are never found

Confirmed defect. High. **Blocks:** a taught search returns nothing for a whole class of variants.

- `biomcp search variant --gene FANCM --protein 'Q1701*'` returns `complete`, total 0. Its `source_query` searches `"Q1701\*" OR "Gln1701Ter" OR "p.Q1701\*" OR "p.Gln1701Ter"`. `biomcp get variant 'FANCM Q1701*'` returns `absent`. `biomcp get variant rs147021911` resolves the record, and the missense control `--protein Q1701K` finds one row. `PALB2 Q775*` is also empty (j50375).
- MyVariant.info's SnpEff field spells it `p.Gln1701*`; a direct query for that spelling returns one hit in each assembly.
- Cause: `crates/biomcp-types/src/query/protein_change.rs`, `forms()`, pairs the one-letter form with `*` and the three-letter form with `Ter`.
- Fix: add the three-letter form ending in `*`, and one case for a stop-gain. Under an hour.
- Uncertain: nothing. Frameshifts are refused by the parser, not missed.

### F3. `--exact-condition` returns zero for lower-case text, and BioMCP sends callers there

Confirmed defect. High. **Blocks:** a next step BioMCP offers returns a false zero.

- `biomcp search trial --condition "breast cancer" --exact-condition --count-only` returns `complete`, total 0. With `"Breast Cancer"` the total is 13,680 (j50379). The registry's exact operator is case-sensitive.
- Every condition search that carries the word-mismatch notice offers the caller's text unchanged with `--exact-condition`: `biomcp search trial --condition "neuronal ceroid lipofuscinosis" --limit 1` offers `search trial --condition "neuronal ceroid lipofuscinosis" --exact-condition --limit 1`, which finds 0 where the registered spelling finds 29.
- `tests/cases/trial/wider-zero.yaml` asserts that step and never runs it.
- Fix: offer the step only with a registered condition spelling taken from a returned row, and state in help that the match is case-sensitive. Retrying with altered text would break the no-text-heuristics decision. Two to four hours and a case that runs the step.

### F4. A drug name of ten capital letters is read as an ID

Confirmed defect. High. **Blocks:** "no source holds it" for a drug every source holds.

- `biomcp get drug NELARABINE` returns `absent`, exit 1, all eight identity rows `not-found`. `nelarabine` and `Nelarabine` return `complete`. `AVOBENZONE` is `absent` while `biomcp search drug AVOBENZONE` lists it first (j50372).
- Cause, found by the weigher: `crates/biomcp-types/src/drug/source.rs`, `native_id`, treats any ten-character string of capitals and digits as a MyChem.info key, so the name is asked as an ID and never as a name. Both witnesses have ten letters. IMATINIB, OSIMERTINIB, METFORMIN, WARFARIN and TAMOXIFEN in capitals return `complete` (j50396). The reviewer's first reading, that capitals in general fail, was wrong.
- `PEMBROLIZUMAB` in capitals is also `absent` (j50396). It has 13 letters, so it has a second cause that nobody has found.
- ChEMBL and FDA write preferred names in capitals, so an agent that copies a name from another reply meets this.
- Ticket 1262 used NELARABINE as its witness and changed the word from `failed` to `absent` without finding why the match failed. The weekly MyChem floors of 7 in 8 in five classes record these misses as the bar.
- Fix: when an input fits both the name and the ID grammar, try it both ways; do not fold case. Find the PEMBROLIZUMAB cause. Two to four hours with upper-case reach cases.
- Uncertain: the second cause, and the share of names affected (the census saw about one in eight upper-case names).

### F5. DDInter says "no pair" when it could not resolve the partner

Confirmed defect. High. **Blocks:** an interaction lookup reads clean when the question was never put.

- After `biomcp sync ddinter`: `biomcp get drug osimertinib interactions --source ddinter --partner Coumadin` returns `complete`, total 0, with a notice "Could not resolve" and a hint that the reply "cannot say whether they list the pair". `--partner warfarin` returns the Moderate pair (j50379, j50396).
- `tests/cases/drug/ddinter-pair.yaml` expects `complete` for an unknown partner.
- Cause: `crates/biomcp-query/src/drug/ddinter.rs` sets the status from the anchor drug only.
- Fix: `partial` with an `incomplete` entry when the partner is unresolved. About an hour.
- **Does not block, lowered by the weigher:** `biomcp get drug "warfarin sodium" interactions --source ddinter` returns `absent`. Help says "Generic names accept one trailing salt or ester term". The weigher read that line as describing the match against a source name that carries a salt word (ticket 1210), not a promise to strip the caller's. The code does what was designed; the help line should say which side it means.

### F6. The ClinGen gene section is `complete` when ClinGen was not read

Confirmed defect. High. **Blocks:** an empty ClinGen answer under `complete`.

- `biomcp get gene FGF23 clingen --disable-sources clingen` returns `complete`; the source row is `skipped`, `disabled`, and the section is `data` with every part skipped. The same call with GenCC disabled is `partial` (j50371).
- With the actionability host unreachable, `biomcp get gene BRAF clingen --fresh` returns `complete` with the source row `ok`, while both actionability contexts inside the section say `failed`. A sub-reviewer saw this five times, on the command line, the typed tool, the stale path and the Markdown view; the lead saw `complete` and the `ok` row for `get gene PTEN clingen --fresh` with that host cut off (j50394).
- Cause: `crates/biomcp-query/src/gene/sections/clingen.rs` always builds a data section and takes the source error from validity and dosage only. `crates/biomcp/src/incomplete.rs` does not count a nested status row that carries `use`.
- This breaks the outcome of ticket 1208.
- Fix: roll the four part statuses into the section state, the source row and `incomplete`, and count a nested failed row in the envelope. About 20 lines and one case where the actionability read fails.

### F7. `get article <DOI>` asks PubMed only

Confirmed defect. High. **Blocks:** a paper BioMCP can show reads as absent by its own DOI.

- `biomcp get article PPR1191464` returns a card whose DOI is `10.22541/au.173561968.84978762/v1`. `biomcp get article 10.22541/au.173561968.84978762/v1` returns `absent`, exit 1, with only a PubMed row (j50379).
- `author papers` replies for ORCID and Semantic Scholar authors offer `get article <DOI>` steps that end the same way (sub-reviewer).
- Cause: `crates/biomcp-query/src/article/get.rs` resolves identifiers through PubMed only; Europe PMC is read only for `PPR` inputs.
- Fix: ask Europe PMC by DOI before `absent`. Europe PMC is already a source, so this is no text heuristic. One to two days.
- Uncertain: the share of DOIs PubMed lacks.

### F8. Adverse-event search stays `complete` when the drug-name lookup fails

A documented choice, not a defect. Medium. **Does not block.** The reviewer marked it blocking; the weigher showed the docs state it.

- With the two name sources unreachable, `biomcp search adverse-event imatinib --limit 1 --fresh` returns `complete`, total 45,876; live it returns 67,898, searching Gleevec and Glivec too. The name rows read `skipped`, and a notice says "name lookup unfinished; typed only" (sub-reviewer, two jobs; lead, j50394).
- `docs/cautions.md` says so: "A name lookup that does not finish is listed as skipped; the search then covers the typed names and stays complete." Ticket 0830 chose it. The reviewer had read ticket 0832's older line as the rule.
- What is left is a question for the owner, not a fix: a count a third short reads `complete`, and only the notice says why. A caller that reads the status and the total, and not the notices, is misled.
- A side item that is a defect, deferred: when a later name source answers, the earlier failed rows vanish from `sources` (nivolumab: 99,269 against 99,323).

### F9. Obsolete IDs read as "nothing there"

Confirmed defect. Medium to High. **Blocks:** held records under `complete` and empty.

- `biomcp get phenotype HP:0000057 diseases` returns `complete`, total 0. The replacement `HP:0008665` returns 71 diseases. `biomcp get phenotype HP:0000057` returns `failed`, `bad-reply`, and its `--fresh` step repeats the failure (j50379).
- `biomcp search trial --condition-id MONDO:0020668 --count-only` returns `complete`, 0, after searching the registry for the label "obsolete spastic paraplegia 5B". The replacement `MONDO:0010047` finds 2 trials.
- Ticket 1224 fixed the obsolete case on the disease route only. The ancestors route also handles it. Four routes give four answers for one obsolete phenotype ID.
- Fix: apply the disease route's rule (`partial`, a notice, a step to the replacement) to the phenotype sections and the trial condition lookup, and read the HPO redirect as a stated replacement. About a day.

### F10. A `get` the search itself offers returns `absent`

Confirmed defect. Medium to High. **Blocks:** a suggested call answers "nothing there".

- `biomcp search diagnostic --source fda-device-recall --classification "Class I" --limit 50` says 3 of 50 rows have no recall record, and its first next step is `get diagnostic Z-0409-2027 --source fda-device-recall`. That call returns `absent`, source `ok`, no notice (j50388). These are the newest Class I recalls.
- Cause: `crates/biomcp-adapters/src/fda_device_recall/mod.rs` reads only the recall dataset on `get`; the enforcement lookup runs only after a recall record is found.
- Fix: read the enforcement record when the recall record is missing and say so, or offer no `get` for those rows. Half a day.

### F11. WHO Essential Medicines: a slash-written combination reads `absent`

Confirmed defect. Medium to High. **Blocks:** "not on the list" for a listed medicine, beside a failed lookup row.

- `biomcp get drug lopinavir/ritonavir essential-medicines --source who-eml` returns `absent` with `mychem failed rejected`. `"lopinavir + ritonavir"` returns medicine 453 (j50372).
- `docs/cautions.md` says a get that finds nothing while a lookup that could have resolved the name failed is `failed`, not `absent`. The weigher traced it to `crates/biomcp-query/src/status.rs`, which ranks "not found" ahead of "a source failed".
- Fix: let the failed lookup outrank "not found". Do not rewrite the text; the no-text-heuristics decision stands. About two hours.

### F12. iCite: an uncited paper fails, and the card offers that call

Confirmed defect. Medium to High. **Does not block** after weighing: the failure is loud, like those in F18. The reviewer marked it blocking because the article card offers the failing call. Fix it with the blocking batch; it is cheap.

- `biomcp article citations 30010954` returns `failed`, `bad-reply`, exit 4, and a `--fresh` step. `biomcp get article 30010954 --section citations` returns `cited_by: 0`, `complete`, and offers `article citations 30010954` (j50379).
- iCite writes a null citing list for an uncited paper. In a sample of 180 PMIDs, 35 of the 175 it holds were uncited.
- Fix: read null as an empty list and a missing row as `absent`. Half a day and two cases.

### F13. Three next steps run but cannot deliver

Confirmed defects. Medium. **The first blocks;** the other two do not.

- **No assembly (blocks).** `biomcp get variant rs35054928` offers `search variant --query '_id:"chr10\:g.121580919del"' --source myvariant`. With no `--build`, MyVariant.info uses its hg19 index: the step returned 0 rows for the sub-reviewer and timed out for the lead. With `--build GRCh38` it finds the record (j50375). Cause: `VariantSearch::source_record` sets no build. Fix: carry the reply's build. An hour.
- **PubMed dropped (does not block: the reply is honestly `partial`).** `biomcp search article --gene EGFR --variant c.2235_2249del` returns PubMed's 6 papers and offers `--source pubmed,litvar`. That step returns `partial`, 0 items and three LitVar candidates, with no PubMed row (j50379). Fix: run the other requested sources beside the LitVar candidates. Hours.
- **EMA veterinary IDs (does not block: a loud failure on records outside the human-health scope).** `biomcp get drug Kexxtone regulatory --source ema` offers `get drug EMEA/V/C/000131 --source ema`. EMA IDs of that form return `failed` with a `--fresh` step that fails again (j50372). EMA's file holds 400 of them (14.5%). Fix: say on both routes that veterinary products are out of scope and offer no step, or accept the ID form; the owner chooses the scope.

### F14. An ingredient sold only in a combination reads as having no label

Partly confirmed. Medium. **Does not block** after weighing: the notices explain, and whether the ingredient should return the combination's label is a question for a clinical reviewer.

- `biomcp get drug sacubitril label --label-section boxed_warning` returns `absent`. Its notice suggests the name "Sacubitrilo", and that search returns 983 free-text hits led by an unrelated drug (sub-reviewer). `search drug sacubitril --source openfda-label` returns the combination's labels.
- Fix now: point the notice at `search drug sacubitril --source openfda-label`, which works. Returning the combination labels as candidates waits for the clinical answer.

### F15. ClinPGx matches letter case exactly

Confirmed inconsistency. Medium. **Does not block** after weighing: a loud failure with a working lower-case form.

- `biomcp search pgx --drug Warfarin --source clinpgx` returns `failed`, `not-found`, exit 4, with a `--fresh` step. `warfarin` returns 90 rows (j50375). `get pgx annotations --gene nudt15` is `absent`. CPIC accepts either case.
- Fix: resolve the gene through HGNC before asking, and report no match as `absent`, with no `--fresh` step. Hours.

### F16. `sync gtr` runs out of time at the default limit and says `syncing`

Confirmed defect. High. **Blocks,** unless a release build finishes inside the limit: the docs' typed `diagnostic` example needs GTR, the first read fails, and the only next step fails with no way out.

- On a fresh store `biomcp search diagnostic --gene BRCA1 --source gtr` fails with `deadline-exceeded` and offers `sync gtr`. `biomcp sync gtr` then returned `failed`, state `syncing`, reason `syncing`, no notice and no next step: 5 times of 5 for one sub-reviewer, on four stores and all three surfaces for another, and for the weigher at 132 seconds on an empty store (j50395). With `sync_timeout_seconds` raised it finished in about 160 seconds (245 MB).
- `docs/configuration.md` says a sync that runs out of time fails with `deadline-exceeded` and names the limit, and that only a sync really running reads `syncing`. It also warns that a slow link can need more than 120 seconds, so the slowness is a stated limit; the wrong reason and the missing notice are the defect.
- Cause: `crates/biomcp-fetch/src/bundle/download.rs` maps a spent budget to the reason `syncing`; `crates/biomcp/src/command/sync.rs` adds the time-limit notice only for `deadline-exceeded`; a finished download is thrown away when a later step fails.
- Fix: map a spent budget to `deadline-exceeded`, keep a finished download, and set GTR's default from a release-build timing. Two hours and one measurement.
- Uncertain: every run was a debug build on a loaded machine. Nobody timed a release build, and that decides whether the default itself is too short.

### F17. First reads and syncs report the wrong cause

Confirmed defects. Medium. Does not block: the status is honestly `partial` or `failed`.

- **`busy` and exit 5 on a timed-out first read.** `biomcp get disease MONDO:0016248 gene-validity --classification refuted` on a store with no GenCC copy returned `partial`, `local_error: busy`, exit 5, GenCC `deadline-exceeded` (lead, j50371). `get gene ODC1 gencc` did the same for a sub-reviewer, and a fresh `get gene BRAF` with a two-second budget exits 5 on the HGNC path. Ticket 1256 promised this never happens.
- **`syncing` for a failed download.** With the publisher unreachable, seven bundles read `state: syncing` beside a notice that says the fetch failed. GTR says `unavailable`, HGNC and ClinGen say the real reason. `tests/cases/pathway/wikipathways-missing.yaml` asserts `syncing` for a store with no copy.
- **Fresh installs.** Four documented examples fail or come back partial on an empty store, each with an honest sync step: the typed GTR example, the constraint example for release v4.0 in the skill, `get disease ORPHA:699029` and `get gene ODC1 gencc`. `biomcp sync ddinter` took 114 and 90 seconds against its 120-second limit.
- Fix: report the underlying cause; keep `syncing` for a sync that is running; note the first-read sync beside each example.

### F18. The source said "nothing" or "not this one", and BioMCP says it failed

Confirmed defects. Medium each. Does not block: the reply fails loudly. The docs should say it until fixed, and most offer a `--fresh` retry that cannot succeed.

| Source | Command | Reply | The source's own answer |
| --- | --- | --- | --- |
| ClinVar | `search variant --gene RNA5SP141 --source clinvar`; `get gene RNA5SP141 clinvar` | `failed`, `bad-reply`; `partial` with a `--fresh` step | Count 0 with "phrase not found" |
| UniProt | `protein features P02340`; `protein structures`, `protein isoforms` | `failed`, exit 4, source `ok` | Out of scope; 1228 fixed `get protein` only |
| InterPro | `protein domains P02340` | `failed`, `bad-reply` | A mouse protein, out of scope |
| STRING | `get protein Q05BU3 --section interactions` | `partial`, `failed not-found`, a `--fresh` step | HTTP 404, "not found" |
| Complex Portal | `protein complex-members P00533 --complex CPX-1056` | `failed`, `bad-reply` | A mouse complex |
| Allele Registry | `get variant NP_000029.2:p.Ile1307Lys` | `failed`, source `ok` | A protein allele; 1238 fixed `normalize` only |
| Reactome | `search pathway --gene NOTAGENEXYZ` | `failed`, exit 4 | The gene is unknown |
| GWAS Catalog | `search gwas --trait-id mondo_0004989` | `failed`, `bad-reply` | 2,094 rows under the upper-case ID; 1219 fixed `--trait` only |
| WHO Essential Medicines | `get drug osimertinib essential-medicines --source who-eml` | `failed`, `bad-reply` | "Rejected applications are not shown" |
| Semantic Scholar | `article references 10.1038/nature05933 --source semantic-scholar` | `failed`, `unavailable` | References elided by the publisher |
| SEER | `get disease 999 incidence --source seer --dataset 4 --period 5` | `failed`, `bad-reply` | No such site code |
| HPO | `get phenotype HP:0000057` | `failed`, `bad-reply` | The replacement term |
| FAERS | `search adverse-event tafasitamab --drug-role suspect` | `failed`, `too-large` | BioMCP's own cap of 100 |
| MyChem.info | `get drug DB09330` | `failed`, `bad-reply` on eight rows | A DrugBank ID, not accepted |

The lead reproduced the ClinVar, UniProt, STRING, Allele Registry, Reactome, GWAS, WHO, Semantic Scholar and HPO rows. A related shape: `failed` while every source row is `ok` (`get variant clinvar:1527616`, `variant assertions rs113488022 --source clinvar`).

Fix: map each source's "nothing" and "not this one" forms on purpose; apply a scope fix to every route to the source; offer no `--fresh` step for a reason that cannot change. One to four hours per source.

### F19. Checks that cannot fail, or that pin the fault as correct

Design gaps and confirmed gaps in gate trust. Medium. Does not block.

- **Weekly census floors.** 67 of 215 classes have a floor of zero reached, 2 of them `[0, 0]`; `compare()` in `scripts/weekly_reach_census.py` passes them at any measured reach, and fails them only if the class is not sampled at all (a `[0, 0]` class only if it is missing from the run). Most zeros are the human-only scope. Three FDA classes are zero though their fixes landed and their witnesses now answer (`search drug Zarxio --source purple-book`, `get drug Kymriah label --label-section boxed_warning`, `get diagnostic P890003 --source fda-pma`; lead, j50289). The two `[0, 0]` ClinVar classes use terms ClinVar does not know; the right term for one, "no classification for the single variant", has 715 records and is the class behind ticket 1205's second witness. Two gnomAD floors stand at 2 of 8 where reach today is 13 of 13. The InterPro `unintegrated` probe counts a protein with no such signature as reached. The ClinPGx gene-less classes probe by accession, a route that cannot miss, not by the variant and drug routes that 1218 added. The Reactome and WikiPathways probes accept any usage refusal.
- **CIViC reach floor.** `scripts/civic_reach.py` replays two fixtures and one profile probe, then counts every accepted item with an allele ID or a therapy as reached, and every item once the profile probe answers. It records field counts, not observed reach, so a route that drops records would not move it.
- **Status check.** `crates/biomcp/tests/runner/status_words.rs` checks `complete` and `partial`, and of other statuses only that they carry no `incomplete` entry. It passes `absent` beside a failed row (F11), `failed` with every source `ok` (F18), `complete` beside a skipped row for a source the caller asked for (F6), a nested failed status (F6), and a `partial` reply that names one gap while a requested source is missing from `sources` (F13).
- **Tests that pin the limit.** `drug/ddinter-pair.yaml` (F5), `trial/wider-zero.yaml` (F3), `pathway/wikipathways-missing.yaml` (F17), `protein/examples.yaml` (a synthetic reply says EGFR is in complex CPX-715; live it is not), `variant/search-shorthand` steps 6 to 8 (`complete`, 0, no notice), `adverse-event/received-counts.yaml` step 13 (`complete`, 0 for a month the publisher has only partly released, while the aggregate for the same month is `partial`). Of 75 case steps that expect `complete` with an empty result, 29 assert no notice, hint or reason.
- **Expectations written from BioMCP's output.** `scripts/refresh_help_cases.py` sets each help ceiling to the measured size plus 15% and overwrites description expectations with the output. The 9,000-byte cap that ticket 1121 chose is encoded nowhere.
- **Fixture concentration.** Of 1,037 cases: BRAF in 56, melanoma 54, EGFR 31, KRAS 29, imatinib 27, pembrolizumab 25. Of 91 reach cases, 44 are the Purple Book, 23 ClinVar, 10 CPIC. No article source, no disease source but ClinGen, GenCC and Orphadata, no adverse-event source, and no device source but FDA premarket approval (one weekly class, recorded at zero) has a reach case or a weekly class.
- **Gate coverage.** `make stress` omits the query-crate tests that actually flaked (1250, 1257) and 34 of 62 timing cases. The scripts' own tests run only in the full suite, so a change to the census or gate scripts lands without them.
- **Ratchet slack.** The adapter audit allows `registry.rs` 454 lines where it has 107, and names one file that no longer exists; stale entries never fail. The missing-docs ceiling is 410 against 346 measured.

### F20. Two timing tests fail under load

Confirmed (first) and likely (second) test defects. Medium. Does not block: the product's replies were honest.

| Test | Idle | Build machine, 1.5× load | Build machine, 2× load | Slower machine, loaded |
| --- | --- | --- | --- | --- |
| `drug-name-search/slow-lookup-stays-complete-at-once` | pass; **fails on the slower machine** | 0 of 15 | **11 of 80** | **5 of 6** |
| `mcp-http/framing-resource-deadlines-and-shutdown` | pass | 0 of 15 | not run | **1 of 6** |
| `article_search` budget test (1250) | pass | 0 of 15 | 0 of 80 | 0 of 6 |
| `gene_resolution` budget test (1257) | pass | 0 of 15 | 0 of 80 | 0 of 6 |
| native-child cancel test (1246) | pass | 0 of 15 | not run | not run |
| 55 other timing cases | pass | 0 of 15 each | 0 of 80 where run | 0 of 6 each |

Jobs j50303, j50376 and j50299. The first test starts 25 processes at once, each with a two-second budget; it runs in every landing gate. The second has now failed in four tickets' worth of history and wants a root cause analysis. Fix: scale the budget as 1250 did; open the held connection just before the probe. Hours each.

### F21. Two routes to one source disagree

Inconsistencies. Low to Medium. Does not block.

- CIViC: `--evidence-status accepted` filters assertions on the drug route and not on the variant route; the same unmapped statements make the drug route `partial` and the variant route `complete`.
- ClinGen and GenCC: `get disease MONDO:0016248 gene-validity --classification refuted` matches ClinGen's 3 rows and none of GenCC's; `"Refuted Evidence"` matches GenCC's 3 and none of ClinGen's. An unknown word returns `complete` with 0.
- MyVariant.info: `get variant` defaults to GRCh38 and `search variant` to the source's hg19 index, stated nowhere.
- FDA biologics: `get drug Kymriah approvals` is `partial` with a notice; `search drug Kymriah --source drugsfda` is `complete` with 0 and no notice.
- Monarch: disease sections include every descendant disease (3,622 phenotypes for one parent, 2 direct); the phenotype route reads direct links only.
- Gene card and pathway search: `get gene UBC pathways` shows 25 of 205 with no step to the rest.
- Regions: `search variant --region chrM:1000-2000` is refused and `chrMT:…` accepted, while `get variant chrM-8993-T-G` resolves. Chromosome naming is written by hand in 14 places.
- WikiPathways and Reactome: a mouse pathway ID is `absent` in one and a usage refusal in the other.

### F22. Limits and fixed choices the reply does not state

Design gaps. Low to Medium. Does not block; the docs or the reply should say each.

- Step 1 is met by 13 of 68 sources. Most have record types with no route and no written "no route": ClinVar aside, the lists are in the sub-reviewers' tables under [Sources that fail each step](#sources-that-fail-each-step).
- Fixed in code and unstated: Monarch's descendant scope and negated phenotype rows; MAUDE's match on the generic device name only (a brand name undercounts with no notice); LitSense's top-100 cap reported as a total with `truncated: false`; grants described as NIH-funded though 4.6% are other agencies'; FAERS and recall sort order; the STRING cap of 25 partners.
- Stated in the docs and not in the reply: ClinGen actionability is left out of a multi-gene `get gene`, including help's own five-gene example.
- Deferred by a ticket and silent in the reply: CPIC's removed pairs (`search pgx --gene CYP2A7P1 --source cpic` is `complete`, 0); the Evidence Repository's records with no allele ID; WHO prequalification's vaccine scope; a non-human WikiPathways ID.

### F23. Docs that claim what the code does not do

Inconsistencies. Low to Medium. Does not block.

- The `variant` tool description and `skills/SKILL.md` say a name like BRAF V600E must not go in `query`; it works, and the release notes and help say so.
- `sdlc/planning/upgrade.md`, linked from the README, lists four options as dropped that 1.0 has.
- `docs/configuration.md` says the `biomcp` tool keeps the complete command-line grammar; `version`, `skill`, `mcp-config`, `source list` and `saved` are refused there, some with a misleading message.
- `manifest.json` and `server.json` say "read-only"; three tools carry `readOnlyHint: false` and stdio allows `store clean`, saves and `sync`.
- `help study` says study covers GWAS studies; `get study GCST000035` is `absent` and names no route to `get gwas`.
- `docs/configuration.md` lists no table of config keys; `ncbi_email` appears only in the release notes.
- `docs/reference/commands.md` is generated and matches the grammar, but it shows `Usage:` and `Options:` blocks while `biomcp --help` prints JSON; the page does not say so.
- On the MCP surfaces, six error messages give command-line syntax. Ticket 1255 chose to keep bracketed fill-ins in refusal text, so this is a docs note, not a defect.

### F24. Code quality

Design gaps and inconsistencies. Low to Medium. Does not block.

- **Duplicated mapping.** Chromosome naming in 14 places, though the base data layer exports a parser nothing calls; month names four times and `MM/DD/YYYY` three times, with different year and digit rules; four word-splitters and three rules for "same drug name"; disease ID shape checks five times with different case rules; a cache admission test in 11 places with two policies.
- **Dead routes.** About 21 refusal messages are never sent and are kept so a release-candidate schema stays unchanged. The AlphaGenome predict route has no production caller. Cache and store migrations for versions 1 to 8 remain, with a code comment that says the local cache is outside the no-compatibility decision; that is a question for the owner.
- **Files at their limits.** Eight files at exactly 600 lines and three adapter files at exactly 300 (`fda_dsc/read.rs`, `clinvar/map.rs`, `civic/variant.rs`); 16 more adapters within 15 lines, among them `clingen/raw.rs`, `clinvar/search.rs` and `civic/variant_map.rs`; 25 functions at exactly the 80-line limit. CIViC, ClinGen and ClinVar drew the most reach tickets, so the next fix there must split a file first. `ctgov/detail.rs` is the one adapter over its limit, by exception. The typed catalog is at 187,745 of 196,608 bytes.

### F25. Smaller items

Low. Does not block.

- AlphaGenome returned `bad-reply` for 3 of 5 SNVs tried with a key; cause not diagnosed.
- CIViC drug replies offer OncoKB lookups when no key is set.
- `get disease "Huntington disease"` says "use: search disease" and offers a gene-validity call.
- `get article 19282848 pdf` offers a save that fails as `not-pdf`; a search over 10,000 PMIDs offers `--sort citations`, which is refused; `article text … --find "<text>"` runs literally (kept by 1255).
- PubMed season and month-range dates are dropped from search rows and kept by `get`.
- `pathway genes WP5098` fails with `bad-reply` on two odd entries in the publisher's file, as ticket 1215 already noted; the offline floor is built from a different export and cannot see it.
- A batch `get` with one absent input is `complete` at the top level.
- `next_values.rs` accepts a one- or two-digit record selector whenever any number in the reply equals it.

## Rubric grades by source

M met, P partly, N not met, U not measured or not checked, – not applicable. The steps are those of [source and entity design](../planning/source-design.md): 1 record types and routes, 2 join-key share, 3 three outcomes, 4 scope versus outage, 5 fixed choices stated, 6 two routes agree, 7 fixtures by class, 8 limits stated, 9 next steps are real calls. Grades are for the command line at the snapshot.

| Entity | Source | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Variant | ClinVar | P | P | N | N | M | P | P | P | P |
| Variant | CIViC | P | M | P | M | P | P | M | P | P |
| Variant | ClinGen Evidence Repository | P | M | P | P | P | M | M | N | P |
| Variant | ClinGen Allele Registry | P | U | P | P | P | P | P | P | P |
| Variant | Mutalyzer | – | – | M | P | P | M | P | M | M |
| Variant | VariantValidator | – | – | P | M | M | – | P | M | M |
| Variant | OncoKB (no key) | N | U | M | M | M | U | P | P | P |
| Variant | AlphaGenome | P | U | M | P | M | – | P | M | M |
| Variant | Cancer Hotspots | P | U | P | M | P | – | N | M | M |
| Variant | gnomAD | M | M | P | P | M | M | P | M | P |
| Variant | MyVariant.info | P | N | N | P | P | N | N | P | N |
| Variant | cBioPortal | P | P | P | N | P | M | P | P | M |
| Variant | GWAS Catalog | P | P | P | P | M | M | P | P | P |
| Pharmacogenomics | CPIC | P | M | P | M | P | M | M | N | M |
| Pharmacogenomics | ClinPGx | P | P | N | N | M | P | P | N | P |
| Gene | HGNC | P | M | P | P | M | P | P | P | M |
| Gene | MyGene.info | M | P | P | M | M | – | U | M | – |
| Gene | ClinGen (validity, dosage, actionability) | P | P | N | P | P | P | P | P | M |
| Gene | GenCC | M | M | P | M | P | P | P | M | M |
| Gene | Human Protein Atlas | P | M | M | M | – | – | N | P | M |
| Protein | UniProt | P | M | P | N | M | N | M | P | M |
| Protein | InterPro | M | U | M | N | M | P | P | M | P |
| Protein | Complex Portal | P | P | P | N | P | M | N | P | P |
| Protein | STRING | P | U | N | N | P | – | P | P | P |
| Pathway | Reactome | P | U | M | P | M | P | P | P | M |
| Pathway | WikiPathways | P | P | M | P | M | P | P | P | M |
| Drug | MyChem.info | P | P | N | N | M | P | P | P | P |
| Drug | ChEMBL | P | P | M | P | P | U | P | P | M |
| Drug | Open Targets | P | M | M | U | M | – | P | N | M |
| Drug | EMA | P | N | P | N | M | P | P | P | N |
| Drug | DDInter | M | P | N | M | P | P | N | M | P |
| Drug | WHO Essential Medicines | P | M | N | N | P | P | P | N | P |
| Drug | WHO prequalified medicines | P | – | M | P | M | M | N | N | M |
| Drug | openFDA drug label | P | U | N | P | M | N | P | P | P |
| Drug | Drugs@FDA | M | – | P | M | M | P | P | M | M |
| Drug | FDA Purple Book | M | M | M | M | M | M | M | M | M |
| Drug | FDA drug recall | P | M | M | P | M | M | M | M | M |
| Drug | FDA Drug Safety Communications | M | – | P | M | M | M | P | M | P |
| Drug | FDA Potential Safety Signals | P | – | M | M | M | – | P | M | P |
| Drug | FDA withdrawn accelerated approvals | M | P | P | P | M | – | P | N | – |
| Disease | Monarch | P | P | P | M | N | N | N | P | M |
| Disease | MyDisease.info | P | P | P | P | M | P | N | P | P |
| Disease | OLS (MONDO, DOID, NCIt, HP) | P | – | M | M | P | P | N | P | M |
| Disease | Orphadata | P | M | M | P | M | P | P | P | M |
| Disease | SEER Explorer | P | M | P | N | P | M | P | P | M |
| Disease | HPO | P | M | P | N | M | N | P | M | N |
| Trial | ClinicalTrials.gov | P | M | N | M | P | M | P | P | N |
| Trial | NCI Clinical Trials Search | M | M | M | M | P | M | P | P | M |
| Adverse event | FAERS | P | U | M | P | P | M | P | M | M |
| Adverse event | MAUDE | P | U | M | M | P | M | P | P | M |
| Adverse event | VAERS | P | – | M | P | M | – | M | M | M |
| Diagnostic | FDA companion diagnostics | M | P | P | M | M | P | P | M | P |
| Diagnostic | FDA premarket approval | P | U | M | P | M | M | M | M | P |
| Diagnostic | FDA 510(k) | P | M | M | M | M | P | P | – | M |
| Diagnostic | FDA device recall | M | M | N | M | M | N | P | P | N |
| Diagnostic | NCBI Genetic Testing Registry | P | P | P | N | M | M | M | P | N |
| Diagnostic | WHO prequalified diagnostics | P | – | M | M | M | M | P | – | P |
| Cell line | Cellosaurus | M | M | M | M | M | P | P | M | P |
| Grant | NIH RePORTER | P | – | M | M | P | – | M | P | M |
| Article | PubMed | P | P | N | M | M | P | P | N | N |
| Article | Europe PMC | P | U | N | M | M | P | P | P | P |
| Article | PMC Open Access | P | M | P | M | P | P | P | M | P |
| Article | PubTator | P | U | P | P | M | – | P | P | M |
| Article | LitSense | P | – | M | M | N | – | N | P | P |
| Article | LitVar | P | U | N | M | M | N | P | P | P |
| Article | NIH iCite | P | P | N | N | P | N | N | P | N |
| Article | Semantic Scholar | P | U | P | N | M | N | P | M | N |
| Author | ORCID | P | U | M | M | M | – | P | P | N |

Counts by step, of 68 source rows:

| Step | Met | Partly | Not met | Not measured | Not applicable |
| --- | --- | --- | --- | --- | --- |
| 1 Record types and routes | 13 | 52 | 1 | 0 | 2 |
| 2 Join-key share | 21 | 18 | 2 | 16 | 11 |
| 3 Three outcomes | 26 | 27 | 15 | 0 | 0 |
| 4 Scope versus outage | 30 | 22 | 15 | 1 | 0 |
| 5 Fixed choices stated | 41 | 24 | 2 | 0 | 1 |
| 6 Two routes agree | 19 | 24 | 9 | 2 | 14 |
| 7 Fixtures by class | 10 | 46 | 11 | 1 | 0 |
| 8 Limits stated | 22 | 36 | 8 | 0 | 2 |
| 9 Next steps are real calls | 30 | 26 | 10 | 0 | 2 |

How to read the grades. A grade is one reviewer's judgment from a sample of a few dozen commands per source, not a measurement of the whole source. "Partly" most often means one record type or one route misses the step while the main route meets it. OncoKB was graded without a key, so its reach was not measured. Step 9 here is the command line only; the MCP surfaces are under [Next steps on every surface](#next-steps-on-every-surface).

## Sources that fail each step

Each "not met" grade with the command that shows it, then the "partly" grades that carry the most weight. Commands are `biomcp …`. A finding number points to the evidence above.

### Step 1: record types and routes

- **Not met:** OncoKB. With no key every route skips it (`get variant NC_000007.13:g.140453136A>T oncokb --build GRCh37` is `partial`, OncoKB skipped), and no reply lists what a key would add.
- **Partly, with no written "no route":** ClinVar copy-number and protein-only records by plain get (F1); CIViC has no disease-first route; MyVariant.info sections such as SNPedia (`get variant rs1801133 snpedia`); cBioPortal expression profiles (`get study lgg_tcga_pan_can_atlas_2018 profiles` lists them, nothing reads them); GWAS studies under `study` (`get study GCST000035`); CPIC alleles; ClinPGx variant-kind annotations by gene (`get pgx annotations --gene CYP2C9 --source clinpgx --kind variant`); HGNC gene groups; ClinGen dosage regions (`search gene "16p11.2 recurrent region"`); Reactome reactions (`get pathway R-HSA-5675206`); non-human Complex Portal and WikiPathways records (`protein complexes P02340`, `get pathway WP1`); DrugBank IDs (`get drug DB09330`); WHO prequalified vaccines (`search drug measles --source who-pq`); Open Targets targets and diseases; EMA referrals; veterinary labels (`get drug carprofen label --label-section indications_and_usage`); MeSH disease IDs (`get disease MESH:D006816`); SEER prevalence (`get disease 47 prevalence --source seer`); humanitarian device exemptions (`get diagnostic H140006 --source fda-pma`); De Novo devices; grant publications and patents; Europe PMC patents and theses (`get article PAT:US2020123456`); Bookshelf IDs (`get article NBK554742`); ORCID employment and funding; PubTator relations.

### Step 2: join-key share

- **Not met:** MyVariant.info (no share measured for any key; the assembly a search uses is itself an unstated key, F13); EMA (`get drug EMEA/V/C/002235 --source ema`; 400 of 2,765 products, 14.5%, unreachable by ID).
- **Not measured (16 sources):** Allele Registry, OncoKB, AlphaGenome, Cancer Hotspots, InterPro, STRING, Reactome, openFDA label, FAERS, MAUDE, FDA premarket approval, Europe PMC, PubTator, LitVar, Semantic Scholar, ORCID.
- **Partly:** ClinVar (the share a plain get cannot map is unmeasured, F1); ClinPGx (the weekly probe goes by accession); ChEMBL cell lines (20.9% unmeasured); DDInter salt names (F5); PubMed's DOI share (F7); Monarch and MyDisease.info (only the Orphanet share is measured).

### Step 3: three outcomes

- **Not met:** ClinVar (F1); MyVariant.info (F2); ClinPGx (`get pgx annotations --gene nudt15 --source clinpgx`, F15); ClinGen (F6); STRING (`get protein Q05BU3 --section interactions`); MyChem.info (F4); DDInter (F5); WHO Essential Medicines (F11); openFDA label (F14); ClinicalTrials.gov (F3, F9); FDA device recall (F10); PubMed and Europe PMC (F7); LitVar (F13); iCite (F12).
- **Partly:** CIViC (`get variant 999999 civic` is `complete` with an empty section for an ID CIViC does not hold); Cancer Hotspots (`get variant NC_012920.1:m.12015T>C hotspots`); gnomAD (`variant population 'NC_000017.11:g.43045700_43045800delinsA'`); CPIC (`search pgx --gene CYP2A7P1 --source cpic`); GWAS Catalog (`search gwas --trait-id mondo_0004989`); GenCC (`get disease MONDO:0016248 gene-validity --classification refuted`); HGNC (`search gene RN7SL232P`); Drugs@FDA (`get drug Hefiya markets`); Monarch and HPO (`get phenotype HP:0000057 diseases`); MyDisease.info (`get disease ORPHA:699029 synonyms`); FDA companion diagnostics (`search diagnostic --source fda-cdx --biomarker NTRK1`); Semantic Scholar (`article references 10.1038/nature05933 --source semantic-scholar`); PubTator (`search article --source pubtator --gene NOTAGENEXYZ`); PMC Open Access (`article text 38376333`).

### Step 4: scope versus outage

- **Not met:** ClinVar (`search variant --gene RNA5SP141 --source clinvar`); cBioPortal (`variant recurrence 'NC_000023.10:g.76814303_76814306del' --source cbioportal --gene ATRX --study lgg_tcga_pan_can_atlas_2018 --profile lgg_tcga_pan_can_atlas_2018_mutations --sample-set lgg_tcga_pan_can_atlas_2018_all --build GRCh37`); ClinPGx (`search pgx --drug Warfarin --source clinpgx`); UniProt (`protein features P02340`); InterPro (`protein domains P02340`); Complex Portal (`protein complex-members P00533 --complex CPX-1056`); STRING (`get protein Q05BU3 --section interactions`); MyChem.info (`get drug DB09330`); EMA (`get drug EMEA/V/C/000131 --source ema`); WHO Essential Medicines (`get drug osimertinib essential-medicines --source who-eml`); SEER (`get disease 999 incidence --source seer --dataset 4 --period 5`); HPO (`get phenotype HP:0000057`); GTR (`sync gtr`, F16); iCite (`article citations 32134616`); Semantic Scholar (the elided-references command above).
- **Partly:** Reactome (`search pathway --gene NOTAGENEXYZ`); WikiPathways (`pathway events WP100`); Allele Registry (`get variant NP_000029.2:p.Ile1307Lys`); AlphaGenome (`get variant NC_012920.1:m.12015T>C alphagenome`); GWAS Catalog (the lower-case trait ID); MyVariant.info (`get variant clinvar:563563 all`); FAERS (`--drug-role suspect` over the cap reads `failed`); FDA premarket approval (`get diagnostic H140006 --source fda-pma`); PubTator (`get article 43102389 --section annotations`).

### Step 5: fixed choices stated

- **Not met:** Monarch (`get disease MONDO:0019064 phenotypes --source monarch --section-limit 4` includes negated rows; `get disease ORPHA:79406 phenotypes --source monarch --section-limit 50` includes descendants; neither is stated); LitSense (`search article --source litsense --gene NF2` reports the top-100 cap as a total).
- **Partly:** MyVariant.info (`search variant --source myvariant --query '_exists_:snpedia'` returns hg19 rows with no build in `query`); cBioPortal (`get study lgg_tcga_pan_can_atlas_2018 cna --gene CDKN2A`); gene validity sort (`get disease MONDO:0044970 gene-validity --section-limit 50` shows 50 ClinGen rows and none of GenCC's 260); DDInter's data date; MAUDE's generic-name match; grant agency scope; FAERS sort; STRING's score cutoff and Complex Portal's human-only scope are missing from help.

### Step 6: two routes agree

- **Not met:** MyVariant.info (`get` on GRCh38, `search` on hg19); UniProt, against InterPro (`protein domains A0A0A0MS99` returns rows for an unreviewed entry that `get protein A0A0A0MS99` refuses); openFDA label, against Drugs@FDA (`search drug Kymriah --source drugsfda` against `get drug Kymriah approvals`); Monarch (disease sections against `get phenotype HP:0002197 diseases`); HPO (four routes for `HP:0000057`); FDA device recall (search against get, F10); LitVar (F13); iCite (F12); Semantic Scholar (`article pdf 10.64898/2026.01.22.701073 --save x.pdf` against `get article 10.64898/2026.01.22.701073`).
- **Partly:** the pairs in F21; ClinPGx (`get pgx annotations --gene CYP2C9 --source clinpgx --drug Warfarin` works where `search pgx --drug Warfarin --source clinpgx` fails); MyChem.info (`search drug AVOBENZONE` against `get drug AVOBENZONE`); EMA (name route against ID route); PubMed (dates for PMID 2081192 in search against get); PMC Open Access (`article text 40073356` against `get article 40073356 --section fulltext`).

### Step 7: fixtures by class

- **Not met:** Cancer Hotspots; MyVariant.info (`tests/cases/variant/components.yaml` is BRAF V600E only); Human Protein Atlas (no data case); Complex Portal (`tests/cases/protein/examples.yaml` rests on a synthetic reply); DDInter and WHO prequalified medicines (synthetic cases); Monarch, MyDisease.info and OLS (no reach case and no weekly class); LitSense and iCite.
- **Partly, the common case:** 46 sources. The source has cases, but they lean on well-known records, or the expected values were recorded from BioMCP, or no class sampling exists. None of the nine article and author sources and none of the adverse-event sources is in `tests/cases/reach/` or the weekly floors; of the device sources, only FDA premarket approval has a weekly class, recorded at zero.

### Step 8: limits stated

- **Not met:** ClinGen Evidence Repository (records with no allele ID, silent); CPIC (`search pgx --gene CYP2A7P1 --source cpic`); ClinPGx (deferred annotation kinds); Open Targets; WHO Essential Medicines; WHO prequalified medicines; FDA withdrawn accelerated approvals (`search drug melflufen --source fda-withdrawn-approvals`); PubMed (DOI resolution is PubMed-only and stated nowhere).
- **Partly:** ClinGen (`get gene ACVRL1 ENG clingen` omits actionability; `get gene CASK clingen` has no dosage evidence block); GWAS Catalog (`get gwas association:15710339`); STRING's cap of 25; GTR (`get diagnostic GTR000500162.6 --source gtr`, a superseded version with no warning); LitVar (`search article --source litvar --variant V600E`); ORCID (`get author 0000-0002-1825-0097`); `--exact-condition` help, which says only that support is partial.

### Step 9: next steps are real calls

- **Not met:** MyVariant.info (F13); EMA (F13); HPO (the obsolete card's `--fresh` step repeats the failure); ClinicalTrials.gov (F3); FDA device recall (F10); GTR (F16); PubMed (`search article --gene ERBB2 --source pubmed --source europepmc --source semantic-scholar --source pubtator`, then its `--sort citations` step, which is refused); iCite (F12); Semantic Scholar (`author papers semantic-scholar:5984202`, then its DOI steps; `get article 19282848 pdf`, then its `article pdf` step); ORCID (`author papers orcid:0000-0001-9999-9990`, then its `get article <DOI>` steps).
- **Partly:** a `--fresh` step after a reason that cannot change (ClinVar, InterPro, Complex Portal, STRING, MyChem.info, GWAS Catalog, ClinPGx, iCite, WHO prequalification); openFDA label (`search drug Sacubitrilo --source openfda-label`); DDInter (`sync ddinter` close to its limit); `get cell-line HeLa` and `get disease "Huntington disease"` suggest help or an unrelated call where a search would serve.

## Next steps on every surface

One sub-reviewer seeded every entity tool, and the commands without one, with a success, an empty or absent reply and a usage error, then followed the steps each reply gave.

| Surface | Seed calls | Steps followed | Refused or malformed | Ran but could not deliver |
| --- | --- | --- | --- | --- |
| Command line | 161 | 236 | 0 | `sync gtr` (F16); OncoKB steps with no key |
| Typed MCP tools | 157 | 275 | 0 | the same |
| Compact MCP catalog | 155 | 266 | 0 | the same |
| Single `biomcp` tool | 15 | 25 | 0 | none |

- No bracketed placeholder appeared in any step's arguments on any surface; fill-ins appear only in `options`, as ticket 1255 chose. Every page step advanced its offset or cursor.
- Compact next steps name tools the two-tool list does not show. They run when wrapped in `call_tool`, as the server instructions say, and all 266 did.
- That sample followed each step once and judged whether it ran. The steps that run and ask something else (F3, F10, F12, F13) were found by the rubric reviewers, who compared a step's answer with the reply that offered it.
- What the checks cover: `typed_followups.rs` and `typed_replay.rs` check that a typed step names an advertised tool and fits its schema. A wrong argument name can pass, because the advertised schemas drop `additionalProperties`. `word_next.rs` and `argument_recovery.rs` run the first step of five or six usage corrections on the command line. `next_values.rs` rejects a value found in neither the request nor the reply. No check runs a next step on the compact catalog, runs a command-line step other than a usage correction, or asks whether a step does what the reply said.

## Reply honesty

The sub-reviewer cut sources off one at a time and read the status on each surface.

- **Holds.** Every simulated outage on a live read came back `failed` or `partial` with the true reason. A stale cached answer is marked `stale` and makes the reply `partial`. All four witnesses of ticket 1208 are now `partial`. Ticket 1262's rule (not found everywhere is `absent`, exit 1) holds for genes and variants. Truncated article pools are flagged.
- **Does not hold.** F5, F6 and F11 (a status that hides a lookup that did not happen), F17 (first reads and syncs that name the wrong cause), and the dropped name-source rows under F8. F8 itself is a documented exception to the rule.
- **Stored releases and first downloads.** A stored bundle that is present answers honestly and states its data date. The faults are all on the path where the bundle is missing or the download fails (F16, F17).

## What changed in the design document

[Source and entity design](../planning/source-design.md) was updated with this record.

- **Corrected.** Step 1's check: a floor of zero reached passes at any measured reach, and floors are not raised when a fix lands. Step 2's check: the CIViC floor counts field values, not observed reach, and one weekly class probes by accession. Step 3's check: what `status_words.rs` does not see. Step 7's check: some reach fixtures are synthetic or built from a different export. Step 9's check: `next_values.rs` exists and what it exempts; no check covers the compact catalog or runs a command-line step.
- **Added.** Steps 10 to 14: a fix covers every route to the source; map the source's own "nothing" and "not this one" on purpose; the caller's spelling of a name or ID is a join key; ask the record's own source before `absent`; a section built from several reads reports the worst of them. Step 9 gained two rules: a step carries the context it needs, and no retry is offered for a reason that cannot change.
- **Added, outside the steps.** Three rules for the work itself: a change of status word is not a reach fix; a floor comes from a passing measurement, rises with the fix and is never zero; a table that translates spellings needs a test per class.
- **A recommended check for every step without one,** with its cost, or the reason individual cases are enough.

## Strengths

- The gate can fail. The case harness exits non-zero when a filter selects nothing, the reach target selects exactly its cases, the gate stops at the first failure, and no test binds a fixed port.
- The fixes for tickets 1250 and 1257 hold under twice the booked load (0 failures in 80 runs each), and the fix for 1246 under one and a half times (0 in 15).
- Typed and compact next steps are built by re-parsing the command-line step through the grammar, so they parse by construction: 0 of 541 were refused.
- Corrections carry real values from the request (`--firm Abbott` on the wrong source becomes `--manufacturer Abbott` on the right one).
- Outages read as outages. The envelope names each source, its state and its reason, which is what made every finding here quick to show.
- The generated command reference matches the binary, the 18 MCP tools and their actions match the docs, config bounds are exact, and 75 of 95 runnable documented examples return `complete` on a fresh install.
- Lints deny `unwrap`, `panic`, unchecked indexing and unused `pub`; the adapter value audit shrank from 423 to 343 sites.
- Where a source was built outside-in, it shows: the Purple Book meets every step, and Cellosaurus, the NCI trial search, FDA drug recall and Drugs@FDA miss only by degrees.
- Reach expectations that were traced (the CPIC DPYD pairs, the label-history PDFs) do come from the source.

## Not checked

- Clinical or biological correctness of any reply.
- A release build, Windows, the HTTP and hosted transports, and install from a package.
- OncoKB with a key; AlphaGenome beyond seven calls.
- Security, data rights and licence terms; the review of 2026-11-14 covered those and this one did not repeat them.
- Performance.
- Whether the expectations of the 1,037 cases are right beyond the samples named.
- `make stress` itself and the whole landing gate under load.
- Every section of every entity: each source got a few dozen sampled commands.
- F16 and the suggested-search half of F14 rest on sub-reviewers' and the weigher's runs; the lead read the code and did not run them again.
- A release-build timing of `sync gtr`, which decides how F16's default is set.
- Why `PEMBROLIZUMAB` in capitals reads `absent` (F4).

## Questions for a clinical reviewer

None of these was judged here.

- Is "Refuted" (ClinGen) the same class as "Refuted Evidence" (GenCC) for a caller's filter?
- Should gene validity and prevalence follow an OMIM ID through a broader MONDO term?
- Is a multi-gene panel reply acceptable without ClinGen actionability?
- A parent disease returns genes and phenotypes of every descendant disease, and phenotype rows include negated ones by default. Is that the right default?
- `get drug Hefiya markets` shows the reference product's US row (Humira), and Zessly shows Remicade. Is that a fair reading of "markets"?
- Is a discontinued capsule the right US row for imatinib?
- Should an ingredient sold only in a combination return the combination's label?
- Cancer Hotspots returns whole-gene candidate rows for a position with no hotspot. Is that useful or misleading?
- Is the strand presentation of COSMIC-derived fields correct?
- Is a recurrence count that is right but marked `partial` clear enough?
- How should LitVar's merged candidates for `p.E746_A750del` be presented?
- FAERS counts any drug role by default. Is that the right default?
- WHO emergency-use listings for mpox appear among prequalified diagnostics. Is the label clear?
- A contaminated or misidentified cell line carries no warning in search rows, and a superseded GTR test version carries none either.

## December 1 source checks for the fourteen questions

Ian clarified that BioMCP is a proxy. For each question above, compare what the caller asked, the fields or records the upstream returned, and what the proxy claimed. The comparisons below use public provider documentation, source data and the indicated BioMCP replays. [Ian’s decision](../decisions/2026-12-01-review-answers-against-source-apis.md)

| Question | What the source and BioMCP establish |
| --- | --- |
| Refuted classifications | ClinGen uses `Refuted` and GenCC uses `Refuted Evidence`. The same MRE11 assertion appears under both publishers’ labels. The filter matches the selected label case-insensitively and identifies its source. [GenCC submission](https://thegencc.org/submissions/SGC-104981.4) · [Filter replay](../../tests/cases/disease/gene-validity-classifications.yaml) |
| OMIM, MONDO and prevalence | BioMCP discloses the MONDO ID used for gene validity. The OMIM prevalence request offers a MONDO follow-up that identifies the linked Orphanet record. MONDO classifies the recorded OMIM:182212 / MONDO:0008426 pair as exact. That example supplies no evidence about the accuracy of a broader join. GenCC’s normalized disease ID is returned. Its separate submitted ID is outside the projection. [MONDO mapping definitions](https://mondo.readthedocs.io/en/stable/editors-guide/mappings/) · [Validity replay](../../tests/cases/disease/gene-validity-ids.yaml) |
| Multi-gene actionability | ClinGen publishes separate adult and pediatric gene–condition reports. BioMCP states that a multi-gene call skips these reports and makes them available on single-gene calls. The recorded FGF23 case distinguishes an unscored adult report from a scored pediatric pair. [ClinGen downloads](https://search.clinicalgenome.org/kb/downloads#clinical-actionability-downloads) · [Single-gene replay](../../tests/cases/gene/sections/clingen-actionability.yaml) |
| Descendants and negated phenotypes | Monarch defaults to expanded associations. BioMCP preserves the actual endpoints and negation flag and states its search scope. Two distinct examples matter: MONDO:0019064 yielded 3,622 expanded rows and two direct rows. For MONDO:0019309, 16 of 27 phenotype associations carried the source’s negation flag. [Monarch API](https://api.monarchinitiative.org/openapi.json) · [HPOA polarity](https://monarch-app.monarchinitiative.org/Sources/hpoa/#disease-to-phenotype) · [Scope replay](../../tests/cases/disease/monarch-scope.yaml) |
| US market for a named biosimilar | Drugs@FDA returned zero exact brand matches for Hefiya and Zessly. Searching the ingredients led to Humira and Remicade. In job `j52339`, the Hefiya row said `found` and `matches: 1` for BLA125057/Humira. Its source notice identified the retry as `ADALIMUMAB`. Preserve the original brand miss and identify any related lookup under its actual search term. [FDA records](https://open.fda.gov/apis/drug/drugsfda/understanding-the-api-results/) · [Correction](../tickets/1349-distinguish-brand-and-ingredient-market-matches.md) |
| Imatinib market status | The chosen early Gleevec capsule application has status `Discontinued`. A separate tablet application has status `Prescription`. The representative row names its application and the reply offers the other matches. A question about the status of every imatinib product needs those other records. [FDA capsules](https://www.accessdata.fda.gov/scripts/cder/daf/index.cfm?event=overview.process&ApplNo=021335) · [FDA tablets](https://www.accessdata.fda.gov/scripts/cder/daf/index.cfm?event=overview.process&ApplNo=021588) · [Replay](../../tests/cases/drug/markets.yaml) |
| Combination-only ingredient labels | The recorded sacubitril search returned labels for combination products. The exact ingredient label lookup reports the miss and offers candidates under their recorded product names. [openFDA labeling](https://open.fda.gov/apis/drug/label/) · [Replay](../../tests/cases/drug/label-combination-ingredient.yaml) |
| Cancer Hotspots | The endpoint accepts a gene symbol. BioMCP labels its rows gene candidates and preserves the reported transcript, residue and counts. The reply discloses that an exact transcript/consequence match was unavailable. A gene-wide row cannot establish that the queried genomic position is a hotspot. [Publisher’s endpoint](https://github.com/cBioPortal/cancerhotspots/blob/master/webapp/src/main/java/org/cmo/cancerhotspots/controller/HotspotController.java#L86-L101) · [Replay](../../tests/cases/variant/hotspots-caid.yaml) |
| COSMIC-derived alleles | The caller receives a MyVariant.info parent and a separate COSMIC fragment. Their allele spellings can differ in MyVariant’s own example. BioMCP copies the fragment fields and marks its allele identity unverified. In job `j52346`, the CLI and typed MCP both returned fragment `T>A` beside parent `A>T`, with identity unverified. The source supplied no strand field. [MyVariant example](https://github.com/biothings/myvariant.py#usage) · [Mapping](../../crates/biomcp-adapters/src/myvariant/cosmic.rs) |
| Recurrence count and partial status | The paired cBioPortal replays return six confirmed matching samples. Two additional incomparable rows make the second result partial even though every page was read. The six matches and completeness of the comparison answer different questions. [cBioPortal API](https://docs.cbioportal.org/web-api-and-clients/#python) · [Partial replay](../../tests/cases/variant/recurrence-uncomparable.yaml) |
| LitVar deletion candidates | The two protein-spelling autocomplete queries returned zero candidates. A different cDNA query returned three distinct native IDs, with publication counts 76, 64 and 56. Selecting an ID fetches publications for that ID. The API supplies no instruction to combine those counts. [LitVar API](https://www.ncbi.nlm.nih.gov/research/litvar2/api) · [Replay](../../tests/cases/article/search/variant-litvar-egfr-deletion.yaml) |
| FAERS drug roles | The default is labeled `any` and counts reports. In suspect mode the name and the suspect role must occur on the same drug entry. In the recorded warfarin case seven reports matched the upstream search and three had warfarin itself marked suspect. [FDA fields](https://open.fda.gov/fields/drugevent_reference.pdf) · [Replay](../../tests/cases/adverse-event/faers-drug-role.yaml) |
| WHO diagnostic listings | BioMCP reads WHO’s prequalification export. Its 433 rows on December 1 contained no mpox entry. WHO separately lists MPXV-12644-027-00 for emergency use. Job `j52348` separately replayed the empty mpox search. The review named no historical record or snapshot demonstrating a mix-up. [Prequalification list](https://extranet.who.int/prequal/vitro-diagnostics/prequalified/in-vitro-diagnostics) · [WHO emergency-use listings](https://extranet.who.int/prequal/vitro-diagnostics/mpox-disease-pheic-emergency-use-listing-procedure-eul-ivds) |
| Cellosaurus and GTR status | The compact Cellosaurus search requests identity fields. Job `j52348` followed its link to the detailed CVCL_0007 record and verified the native warning, including qualifications about affected stocks. GTR separately supplies `now_current`. A zero means non-current. Its exact-get notice incorrectly asserted a successor even for a record with only one published version and a deletion date. Preserve the literal flag and use language supported by the source. [Cellosaurus fields](https://api.cellosaurus.org/api-fields) · [GTR FAQ](https://www.ncbi.nlm.nih.gov/gtr/docs/faq/) · [Correction](../tickets/1350-preserve-gtr-noncurrent-version-status.md) |

## Weighing

A fresh agent that wrote neither the review nor the code weighed every finding: it read the cited code, the decisions in `sdlc/decisions/`, the tickets that chose each behaviour and the ideas already declined, and ran two jobs of its own (j50395, j50396). No declined idea covers any finding here. It supports the verdict "ready after the listed fixes".

| Finding | Holds? | Decision or ticket that bears on it | Recommendation | Blocks 1.0 |
| --- | --- | --- | --- | --- |
| F1 ClinVar ID never asks ClinVar | Confirmed | Variant rulings: a ClinVar Variation ID is a valid `get` input | Accept. The ClinVar files are at their line limit, so a split may come first | Yes |
| F2 stop-gain spelling | Confirmed, run again | No-text-heuristics allows a typed HGVS parse | Accept | Yes |
| F3 `--exact-condition` case | Confirmed | No-text-heuristics forbids retrying with altered text | Accept the cheaper fix: offer the step only with a registered spelling | Yes |
| F4 ten-capital drug name | Confirmed; cause corrected | No-text-heuristics: do not fold case | Accept the corrected fix | Yes |
| F5 DDInter unresolved partner | Confirmed, run again | Ticket 1208; `docs/cautions.md` | Accept | Yes |
| F5 salt word on the input | Partly; help is ambiguous | Ticket 1210 | Reject the code change; reword help | No |
| F6 ClinGen section | Confirmed | Ticket 1208 | Accept | Yes |
| F7 DOI asks PubMed only | Confirmed | None; Europe PMC is already a source | Accept | Yes |
| F8 adverse-event `complete` after a failed name lookup | A documented choice | Ticket 0830; `docs/cautions.md` | Reject as a defect; defer the vanished rows | No |
| F9 obsolete IDs | Confirmed, run again | Ticket 1224's rule, extended to every route | Accept | Yes |
| F10 device-recall `get` | Confirmed | None | Accept the full fix | Yes |
| F11 WHO list `absent` beside a failed lookup | Confirmed, run again | `docs/cautions.md` says this reads `failed` | Accept | Yes |
| F12 iCite uncited paper | Confirmed, run again | Same class as F18 | Accept as cheap | No: a loud failure |
| F13 step with no assembly | Confirmed | None | Accept | Yes |
| F13 step that drops PubMed | Reviewer's run; reply is `partial` | None | Accept as cheap | No |
| F13 EMA veterinary ID | Confirmed | Scope is human health | Say "out of scope" on both routes; offer no step | No |
| F14 combination-only ingredient | Partly | No-text-heuristics | Defer to the clinical reviewer; fix the suggested search now | No |
| F15 ClinPGx letter case | Confirmed | No-text-heuristics | Cheaper fix: resolve the gene through HGNC; `absent` for no match | No |
| F16 `sync gtr` at the default limit | Confirmed, run again | `docs/configuration.md` promises `deadline-exceeded` and a notice | Accept the mapping; set the default from a measurement | Yes, unless a release build finishes inside the limit |
| F17 `busy` and `syncing` for the wrong cause | Confirmed in code | Ticket 1256's stated outcome | Accept with F16 | No |
| F18 "nothing" read as failure | Partly; some rows are deliberate deferrals (the DrugBank ID, by ticket 1206) | Design step 10 | Accept one rule now: no `--fresh` step for a reason that cannot change. Map each source when it is next touched | No |
| F19 zero floors | Partly: an unsampled class still fails | Ticket 1259 holds floors only for classes the source no longer serves | Accept: raise the three FDA floors, fix the two ClinVar terms | No |
| F19 status check | Confirmed | None | Accept with the blocking batch; watch for a proof spiral, since it may surface more failing cases | No |
| F19 tests that pin a fault | Confirmed | None | Accept inside each fix | No |
| F19 help ceilings, `make stress` gaps, ratchet slack | Confirmed | Ratchets are enforced by lint | Accept as cheap | No |
| F19 fixture concentration, CIViC floor | Confirmed | None | Defer until the source is next changed | No |
| F20 two timing tests | Reviewer's runs | A release finds no bugs; a repeat needs a root cause analysis | Accept before the release cut | No: test, not product |
| F21 routes disagree | Plausible, not run again | None | Accept the cheap ones (refuse classification words neither source uses; state the search assembly; a page step from the gene card); document the rest | No |
| F22 unstated limits | Plausible | None | Accept the cheap ones (LitSense cap, "NIH-funded" wording); defer the rest | No |
| F23 package says "read-only", upgrade guide, grammar claim, config keys | Confirmed | Release notes rule | Accept | No |
| F23 command-line syntax in MCP error text | Partly | Ticket 1255 kept it | Reject | No |
| F24 duplicated mapping, files at limits | Confirmed in part | Least code, easy upkeep | Defer until the next fix in each file | No |
| F24 unsent refusal messages | Confirmed | No backwards compatibility | Accept as hygiene, or defer | No |
| F24 cache migrations | Confirmed; the code claims an exemption | Contested | Question for the owner | No |
| F25 small items | Mixed; AlphaGenome unconfirmed | Ticket 1255 keeps the literal `--find` | Defer, but fix the two cheap steps (`--sort citations`, the PDF save) | No |

### What the weigher corrected

- **F4.** Capitals in general do not fail; a ten-character string of capitals is read as an ID. The finding now says so.
- **F8.** The behaviour is documented. The reviewer had cited an older ticket line.
- **F5.** The help line about salt words describes the source side of the match.
- **F12 and F15.** Loud failures, the class the review itself rates as not blocking under F18.
- **F16.** More common than the review first said: it also fails on the build machine.
- **F19.** "A zero floor cannot fail" was too strong; an unsampled class still fails.
- **F23 and F25.** The command reference and the WikiPathways item were worded more strongly than the evidence.

### Questions for the owner

1. **Do the non-blocking defects go into 1.0?** The decision "1.0 ships every known fix" (2026-10-27) points one way; this ticket's Defers line, which tickets only blocking findings, points the other. Options: blockers only (about a week and a half); blockers and the items marked "accept as cheap" (three to four days more); everything (two to four weeks more). The weigher recommends the middle option, and narrowing the older decision to match.
2. **Does "no backwards compatibility" cover the local cache and store?** A code comment exempts them; the decision says no readers or migrations. Options: drop the pre-1.0 migrations and rebuild a cache whose version does not match, or keep them and record the exemption. The weigher recommends dropping them for the cache, and asks whether saved work must survive upgrades after 1.0.
3. **May a census floor be raised to the measured level when a fix lands,** with lowering still needing a ruling? Recommended: yes.
4. **Are EMA veterinary products in scope?** Recommended: no, with the reply saying so.
5. **Should an adverse-event count stay `complete` when the name lookup did not finish (F8)?** It is the documented rule. Options: leave it, at no cost, with the notice carrying the caveat; or make it `partial`, a small change that rewrites a documented rule and its cases. The reviewer recommends `partial`, because the total is the answer a caller reads; the weigher recommends leaving it.

### Calls that came up more than once, as stances the owner could adopt

- A next step BioMCP offers must deliver what it promises. A step that returns an empty `complete` or `absent` while the source holds the record blocks a release.
- When a helper lookup fails or cannot resolve (a name, an alias, a partner, one read of several), the reply is never `complete` or `absent`, except where the docs state otherwise.
- A fix covers every route to its source, and its ticket names those routes.
- Letter-case and spelling problems are fixed with the source's own matching or the ID grammar, never by rewriting or retrying the caller's text.
- A loud failure where the source said "nothing" or "out of scope" does not block, but it never offers a retry for a reason that cannot change.
- A fix ticket updates any test that asserts the old limit as correct.

### What the weigher did not check

It read the code for F1, F3, F6, F7, F10, F13, F17, F18, F20, F21 and F22 without running them again. It timed no release build of `sync gtr`, did not find the second cause in F4, and did not check the upgrade guide's four options.
