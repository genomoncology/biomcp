# Adversarial review of the BioMCP 1.0 release candidate, 2026-12-08

**Verdict: ready after the listed blockers.** There are eight. Five are wrong answers I reproduced with a live command on ordinary names outside the usual test list. Three are release-order and sign-off items that are cheap to close.

The short answer to "what do we have to do to make sure BioMCP doesn't have any bugs": nobody can promise that, but the bugs that matter here follow one pattern and the checks do not look for it. Every gate was green while the commands below returned wrong answers marked `complete`. The tests replay recorded replies for a small set of well-known names (BRAF, EGFR, imatinib, pembrolizumab). The wrong answers sit one ring out (hydrocortisone, Plavix, HER2, minoxidil, Wellbutrin, Enhertu, aspirin). About a third of the 99 same-question groups I ran live disagreed in some way. The fix is to make "ask the same thing several ways, live, on ordinary names, and fail when the answers differ" a recurring check and a release check. The section "How to stop this class" says how.

## How this review was run

- One reviewer, read-only, so that one fresh mind holds the whole judgment; eight read-only helpers were used only for bulk reading (gate scripts, hosted pages and deploy, hosted security, docs site, release hygiene, earlier fixes, core security, name resolvers). The helpers got the scope, not my suspicions. I checked every claim I kept as a blocker against the code or a live page myself; items I took from a helper without rechecking say so. One helper claim (that the hosted deploy promotes unqualified images) did not survive my check and is not a finding. The judgment is mine. A second fresh agent has not yet weighed these findings; that step is still due.
- Revisions. Core: main at 97711dad5 (later 2ab30b2f6, which only adds ticket 1410), plus the 1407 and 1409 branches. Live probes ran one build of the 1409 branch tip a03d79c29 (main + 1407 + 1409 at that hour; the branch has since moved to d40e8b8c4). That build differs from main in only three MyChem name-handling files, so every finding below except the record choices in B5 applies to main as it stands. Docs: 0401 at abef628c3 and 1406 at f7686c156. Hosted service repo: main at f3a22df4.
- Live probes: two batches on the build machine, 905 commands, through the command line and both MCP tool styles, each from a clean home folder. The first batch (575 commands, 99 groups) asked the same question several ways across genes, proteins, variants, diseases, phenotypes, trials, articles, drugs, labels, adverse events, diagnostics, pharmacogenomics, cell lines and pathways. The second (330 commands) took one source down at a time, rechecked earlier findings and tested suspicions from the code reading. Where a source's own behaviour was in doubt I asked the source directly (PubMed, openFDA, ClinicalTrials.gov, PMC).
- I do not judge clinical correctness. Where a finding turns on a clinical choice, it names the question for a clinical reviewer.

## Blockers

### B1. A drug synonym containing "#" breaks the PubMed search, and the reply says "complete, 0 articles"

- **Evidence.** `biomcp search article --drug hydrocortisone --disease "adrenal insufficiency" --limit 5 --format json` returns `"status":"complete"`, `"total":0`, exit 0. The reply's own PubMed entry shows why: the term it built includes the ChEMBL synonyms `"Hc #1"` and `"Hc #4"`, and PubMed answered `"Wrong subquery #1", "No items found."` ("#1" is PubMed's syntax for an earlier search). The same question asked as `--drug Cortef` returns 4,668 articles. Asking PubMed directly confirms it: the term with `"Hc #1"` returns 0; the same term without it returns 4,668.
- **Code (97711dad5).** `crates/biomcp-adapters/src/pubmed/query.rs:13-14` joins the names into the term as they come from the source. `crates/biomcp-adapters/src/pubmed/mod.rs:159-177` keeps PubMed's warning list, including this error message, as a notice only. `crates/biomcp-adapters/src/pubmed/raw.rs:42-49` fails the reply only when PubMed sets its `ERROR` field.
- **What goes wrong.** An agent asked for the literature on hydrocortisone in adrenal insufficiency tells the clinician there is none.
- **Blocks release: yes.** A wrong answer marked complete on a common drug; any drug with "#" in a source synonym has it. It is also text from a source being used as query syntax.
- **Smallest fix.** Leave out names that contain PubMed syntax characters (at least `#`), and treat a PubMed output message with a zero count as a failed search, not a complete one. Add hydrocortisone as a test case.

### B2. Pharmacogenomic search says "none" for a brand or synonym when the generic has an actionable guideline

- **Evidence.**
  - `biomcp search pgx --drug Plavix --source cpic --format json` returns `"status":"complete"` with 0 pairs. `search pgx --drug clopidogrel --source cpic` returns 2 pairs, including CYP2C19 at CPIC level A, "Actionable PGx".
  - `search pgx --drug Coumadin --source cpic` and `--drug Jantoven` return `complete`, 0; `--drug warfarin` returns 5.
  - On the ClinPGx route, `--drug Plavix`, `--drug Coumadin` and `--drug paracetamol` return `absent`, exit 1; `clopidogrel`, `warfarin` and `acetaminophen` return results.
  - The Plavix search returns the right 2 pairs only when MyChem is down or disabled (`... --disable-sources mychem`), because a different source then supplies the names. The answer depends on which source happens to answer.
- **Code (97711dad5).** `crates/biomcp-query/src/pgx/search.rs:30` and `:62`: when the typed name finds no pair, only the first four of the drug's other names are tried, in list order. For Plavix those are four salt spellings ("Clopidogrel (as bisulfate)" and so on), none of them plain "clopidogrel". Line 157: the ClinPGx route sends the name as typed, with no widening.
- **What goes wrong.** A clinician asks whether there is pharmacogenomic guidance for Plavix or Coumadin and is told there is none.
- **Blocks release: yes.** Wrong answer marked complete (CPIC) or absent (ClinPGx) in the one area where the answer is itself a prescribing recommendation.
- **Smallest fix.** Try the salt-stripped molecule name first (the 1405 work already computes it in `crates/biomcp-query/src/drug/name_gather.rs`), use the same widening for ClinPGx, and when no tried name answers, reply `partial` with the names tried.

### B3. Variant search by a common gene alias says "complete, 0"

- **Evidence.** `biomcp search variant --gene HER2 --source clinvar --limit 3 --format json` returns `"status":"complete"`, total 0, "ClinVar reported zero records for this search." `--gene ERBB2` returns 850. `--gene MLL2` returns 0, `--gene KMT2D` 7,936. `--gene TAZ` returns 0, `--gene TAFAZZIN` 909. `search variant --gene p16 --protein A148T` returns `complete`, 0, and `get variant "p16 A148T"` returns `absent`; with `CDKN2A` both find the variant.
- **Code (97711dad5).** `crates/biomcp-query/src/variant/search.rs:30-48`: the alias is looked up only when a protein change is given, and only when HGNC names exactly one gene for it. An ambiguous alias (p16, MLL2, TAZ) or a ClinVar gene listing (HER2) returns the empty answer as it is, with no notice. Article, trial and pathway search do map HER2 to ERBB2, and `get gene` returns candidates for an ambiguous alias; variant search does neither.
- **What goes wrong.** An agent asked for ClinVar variants in HER2 reports that ClinVar has none.
- **Blocks release: yes.** A false zero marked complete on one of the best-known gene names in oncology.
- **Smallest fix.** Resolve the gene through HGNC before every variant search, as the other entities do: one gene, search it and say so; several, return `partial` with the candidates.

### B4. A label lookup can say "no boxed warning" or "absent" for a drug whose other labels carry one

- **Evidence.**
  - `biomcp get drug minoxidil label --label-section boxed_warning --format json` returns `"status":"complete"`, exit 0, and opens "Mens Rogaine Extra Strength Unscented" (a topical product), with the label section `empty` and the hint "...has no boxed_warning section". openFDA holds 278 minoxidil labels, 26 of which carry a boxed warning (the ones I opened are the oral tablets).
  - `get drug Wellbutrin label --label-section boxed_warning` returns `absent`, exit 1. openFDA holds WELLBUTRIN XL and WELLBUTRIN SR, both with a boxed warning, and `get drug bupropion label ...` opens WELLBUTRIN XL. `get drug Glucophage label --label-section boxed_warning` is also `absent`, while `get drug metformin label ...` returns the boxed warning.
  - `get drug Ozempic label --label-section indications_and_usage` opens the oral tablet label (application NDA213051, route oral, published under both brand names), not an injection label, and the identity block does not show the route. `get drug semaglutide label ...` opens a different label (NDA209637, a repackager's copy).
  - `get drug denosumab label --label-section indications_and_usage` opens CONEXXENCE, a newer product, not Prolia or Xgeva. `get drug methotrexate label --label-section boxed_warning` opens JYLAMVO. `get drug hydrocortisone label --label-section boxed_warning` opens Cortenema. `get drug finasteride label ...` opens PROSCAR, not PROPECIA.
- **Code (97711dad5).** `crates/biomcp-query/src/drug/label_choice.rs:11-27`: one label is chosen by a fixed ranking (exact brand, brand-name application, original packager, most numbered indications, newest). The reply does name the chosen label and how many others share the name, which is honest, but the status is `complete` and the section reads as the answer for the drug.
- **What goes wrong.** An agent asked "does minoxidil have a boxed warning" answers no. An agent asked for Wellbutrin's or Glucophage's boxed warning says there is no such label.
- **Blocks release: yes for the first two bullets.** They are factual: the source holds the warning and the reply says there is none, or that the label is absent. The other cases are questions for a clinical reviewer, not defects I can call.
- **Smallest fix.** When the chosen label lacks the requested section and other labels under the same name have it (one extra openFDA count query), reply `partial` and point to them. When an exact brand finds nothing, try the brand as a prefix and the drug's generic name, and return candidates, not `absent`. Show route and dosage form in the label identity.
- **Questions for a clinical reviewer.** For a generic name with several labels that differ in route, indication or boxed warning (minoxidil, sildenafil, finasteride, denosumab, semaglutide, methotrexate, estradiol), is choosing one label ever right, or should the reply always list candidates? Is "most numbered indications" a sound tie-break? Should a biosimilar or a newer formulation be chosen over the reference product?

### B5. Drug names still give different answers for the same drug, on the newest branch

This is the class behind tickets 1403, 1404, 1405, 1407, 1409 and 1410. Three are still open (1407 landing, 1409 in development, 1410 filed today). My probes ran on the 1409 branch and still found it on ordinary names.

- **Evidence: a different record for the same drug (`get drug`), all on a03d79c29.**
  - `get drug "trastuzumab deruxtecan"` opens the ingredient record 5384HK7574, whose own alternate names include "enhertu" and "fam-trastuzumab deruxtecan-nxki". `get drug Enhertu` and `get drug "fam-trastuzumab deruxtecan-nxki"` open the product record 65597-406 "Enhertu", with no alternate names. All three say `complete`. (Kadcyla, Lantus and Humalog do open the ingredient record, so the rule exists but does not hold here.)
  - `get drug Humira` opens "ABRILADA", another company's product, as `partial`.
  - `get drug norepinephrine` opens the drug record (31 names); `get drug noradrenaline` opens a different, sparse record named "noradrenaline", chosen by the new 1409 rule ("carries the name as its own").
  - `get drug Entresto` opens product 71610-807; `get drug "sacubitril and valsartan"` opens product 31722-673; `get drug sacubitril/valsartan` is `failed`, exit 4.
  - `get drug Glucophage xrefs` lists 6 cross-references; `get drug metformin xrefs` lists 1,250 (salt record against base record). `Adriamycin` opens the hydrochloride record; `Doxil` and `doxorubicin` open the base.
  - Common words open one arbitrary record as `complete`: sodium opens "Sodium acetate", fluoride "Hydrogen fluoride", glucose "Beta-D-Glucose", saline "Saline 1.5 FL OZ" (a retail product), penicillin "Benzylpenicillin", insulin "Insulin human".
  - Spelling decides the outcome: `STI571` is `absent`, `STI-571` and `STI 571` open imatinib; `MK3475` is a usage error, `MK-3475` opens pembrolizumab. Real names are refused as usage errors, exit 2: `T-DXd`, `LCZ696`, `nab-paclitaxel`, `TMP-SMX`, `RG7204`, while `search trial --intervention T-DXd` accepts the same name.
  - Antibody names are `partial` with MyChem failed: I reproduced it for trastuzumab, Herceptin, nivolumab, Opdivo and adalimumab; the team's record on the 1409 branch (`sdlc/records/1409/drug-name-comparison.jsonl`) lists 22 such names (ticket 1410).
- **Evidence: different totals for the same drug (searches widened by drug names).** All `complete`.
  - FAERS reports: `search adverse-event aspirin` 888,306; `"acetylsalicylic acid"` 988,615. `acetaminophen` and `Tylenol` 995,271; `paracetamol` and `APAP` 1,005,333. `warfarin --reaction "Stevens-Johnson syndrome"` 2,622; `Coumadin` 2,678. `hydrocortisone` 135,229; `Cortef` 133,565.
  - Trials: `search trial --intervention T-DXd --count-only` 262; `"trastuzumab deruxtecan"`, `Enhertu`, `DS-8201a` 238. `paracetamol` 2,860; `acetaminophen`, `Tylenol` 2,787. `hydrocortisone` 1,624; `Cortef` 1,618.
  - The cause is visible in the replies: the typed name decides which source record supplies the list of names to search ("the names stated by chembl record CHEMBL112" for acetaminophen, "mychem record ..." for paracetamol), and the two lists differ. Many replies also say names were left out ("Left out 79 of 109 names") and are still `complete`.
- **What goes wrong.** Two clinicians, or one agent on two days, ask about the same drug by two of its names and get different records or different counts, with nothing to say which is right.
- **Blocks release: yes.** "Same question, same answer" is the promise the release candidate was named for (`sdlc/plan.md:14`), and three tickets on it are open. This is the sixth ticket on one cause, which under the team's own rule calls for a root-cause analysis before another per-name fix.
- **Smallest fix.** Finish 1407, 1409 and 1410. Make the search widening resolve the typed name to one drug record first and take the names from that record, whichever name was typed. Make a brand that MyChem holds only as a product open the ingredient record, as Kadcyla does. Add the names above to the same-question cases. If any of this stays open at release, the reply should say `partial` with the reason, and the promise on the site should be worded to match.
- **Question for a clinical reviewer.** Should a class or element word (sodium, insulin, penicillin, fluoride) open one record, or return candidates?

### B6. What would ship is not what was qualified

- **The hosted service pins an old core.** `config/service.json:17` in the hosted repo (f3a22df4) pins core commit 00269b1c4. Core main has since taken the serde_json security update (97711dad5) and is about to take 1407, 1409 and 1410. `sdlc/plan.md:14-15` still calls 00269b1c4 "the 1.0 release candidate". The pin is used consistently inside the hosted repo, but nothing compares it with a release tag. Deploying hosting today would put a core on biomcp.org that 1.0 will not be.
- **The docs branch changes the program and is set to land after the tag.** `sdlc/tickets/0401-land-docs-site-after-release.md:13` says main takes the site "immediately after successful 1.0 publication". The branch (f7686c156 against main) changes 53 files outside `site/`, 20 of them under `crates/` (help pages in `crates/biomcp/src/grammar/local.rs`, MCP output shape, schema, a new test). The published 1.0 binary would not contain them, while the site's reference pages are generated from them. The site's example check compares only the version string (`site/scripts/run-examples.mjs:107-112`), so it cannot tell.
- **Links from the program to the site are dead until the site is published.** `https://biomcp.org/reference/commands/` and `https://biomcp.org/getting-started/use-the-mcp/` return 404 today; help output and the README point there.
- **Blocks release: yes.** Each piece is small, but together they mean the binary, the docs and the hosted service would describe three different programs.
- **Smallest fix.** Decide the order once and write it in the plan: land the docs branch's program changes before the tag (or split them out and land them now); cut the tag; repin hosting to the tag and requalify its image; then deploy and publish. Add one check that fails when the hosted pin is not the release tag. Update the plan's release-candidate line.

### B7. The hosted terms and privacy pages are still marked as drafts

- **Evidence.** Hosted repo f3a22df4, `src/pages/privacy.html:2` and `src/pages/terms.html:2`: "Draft for approval. Effective date will be set before publication." The live privacy page already shows this line. `terms.html:3` says "By using the service, you accept these terms." One accuracy point for the approval: the privacy page says the logged request fields "are the time, user ID, tool name with the name of the command it ran, status and duration"; `src/proxy/logging.rs:107-125` also logs a request ID, the RPC method, an argument-type label, an error code, a tool count and an outcome label. None of those is sensitive, but the list reads as complete and is not.
- **What goes wrong.** Clinicians sign in and give consent under terms that say they are not final.
- **Blocks the hosted deploy: yes.** Only Ian can close it.
- **Smallest fix.** Ian approves the text; correct the log-field list; set the effective date; remove the banner.

### B8. Release qualification never runs the MCP client check, and nothing compares answers with live sources

- **Evidence (97711dad5).** `Makefile:47-55` runs `mcp-interop` only when `BIOMCP_LANDING_GATE=1`. `scripts/landing_gate.py:15-30`: the full suite's stage list has no interop stage. `.github/workflows/release.yml:134` runs `make fmt lint test docs-check`, also without it. `release/qualification.md` does not mention interop, the nightly live check, the weekly census or the stress run (`sdlc/plan.md:55` says final qualification records a stress job), and its line 54 lists eight full-suite stages where the suite has ten. The two "changed" stages print `none` and pass when the checked-out commit is main itself, which is the state at release. `scripts/changed_tool_proofs.py:32-35` does not list `crates/biomcp-decode/`. `scripts/nightly_live_check.py:21-48` runs 25 fixed commands on flagship names and checks only that each reply is complete and non-empty. `scripts/same_question_sweep.py` asserts nothing and is in no gate.
- **What goes wrong.** The plan already records one broken MCP client check reaching main this way (`sdlc/plan.md:19`). And B1 to B5 all passed every gate.
- **Blocks release: yes for the interop stage** (one line in two places, and the product is an MCP server). The live comparison is the lasting fix for B1 to B5; see the next section.
- **Smallest fix.** Add `mcp-interop` to the full suite and to the release workflow. Add rows to `release/qualification.md` for one interop run, one stress run and one live same-question sweep on the release commit.

## How to stop this class

1. **Widen the same-question sweep and make it fail.** Today it is 127 groups on flagship names and asserts nothing. Add ordinary names: about 300 common drugs, each as generic, brand, international name, abbreviation and salt; gene aliases that collide or are ambiguous (HER2, TTF1, MST1, PD1, p16, MLL2); variants in each notation, with legacy names and merged rsIDs; alternate and obsolete ontology IDs. Assert that each group's ways agree on the record ID or total, or that the reply says why not. The probe lists from this review (132 groups) are a starting point.
2. **Run it live, nightly and at qualification.** Recorded replies cannot catch B1 to B5; only live sources can.
3. **Treat "the source warned, refused or was cut short" as not complete.** B1 (a source error kept as a notice), B5 (names left out, still complete) and S1 below are the same habit.
4. **Resolve names once, the same way, for every entity.** B2, B3, B5 and S5 are all one entity resolving a name differently from its neighbours.
5. **Run the root-cause analysis on drug names** before the next per-name ticket.
6. **Get a clinical reviewer to rule** on label choice (B4), class and element words (B5) and the questions under "Should fix".

## Should fix before release

None of these blocks alone. S1 to S6 are reproduced wrong or misleading answers and are cheap to fix.

### S1. Three ways a reply stays "complete" when part of the question was not asked

Taking sources down one at a time held up well (see strengths). The exceptions:

- With the name source switched off, a widened search is `complete` with a far smaller total. `biomcp search drug Glucophage --source fda-drug-recall --limit 3 --disable-sources mychem` returns `complete`, total 3, "no other names". The normal answer is 91. When MyChem is down rather than disabled, the same command correctly says `partial`, "name lookup unfinished; typed only".
- With MyChem down, `search adverse-event Keytruda --limit 1` is `complete` with 109,014 (normally 109,152), and `search article --drug Keytruda --disease melanoma` is `complete` with 2,685 (normally 2,694). A second source supplied a different list of names; the reply lists MyChem as skipped but still says complete.
- An exact-condition trial search returns a complete zero when the letter case differs from the registry's: `search trial --condition "breast cancer" --exact-condition --count-only` returns `complete`, 0; `--condition "Breast Cancer"` returns 13,702. The help text says the match is case-sensitive (`docs/reference/commands.md:2163`), but the reply carries no notice. This is finding F3 of the 2026-11-29 quality-and-test review, only partly fixed (`crates/biomcp-adapters/src/ctgov/filters.rs:47`).

Smallest fix: `partial` when the name source was skipped or disabled; on an exact-condition zero, add the notice or retry in the registry's case.

### S2. A phenotype's alternate ID reads as "absent" in its sections

`biomcp get phenotype HP:0001275 diseases --section-limit 3` returns `absent`, total 0, exit 1. HP:0001275 is an alternate ID of HP:0001250 (seizure), and `get phenotype HP:0001250 diseases` returns 2,561 diseases. The card route gets this right (`get phenotype HP:0001275` is `partial` and points to HP:0001250), and so does the obsolete-ID route. `crates/biomcp-query/src/phenotype/obsolete.rs:13-26` only catches an ID mismatch on the card and a "deprecated" flag from Monarch. Smallest fix: run the card's ID check before reading a section.

### S3. Gene symbols shaped like a UniProt accession fail on `get protein`

`biomcp get protein P2RY12` returns `absent`, exit 1 (also over MCP). `get protein p2ry12` (lower case) returns the protein, as do `get protein Q9H244`, `get gene P2RY12 protein` and `search protein --gene P2RY12`. `get protein P2RY13` is also `absent`. `get protein B3GAT1` and `get protein H2AC11` return a usage error that says "UniProt deleted this accession", which is false: they are current gene symbols. The input is read as an accession because of its shape (`crates/biomcp-types/src/protein/query.rs:42-47` tries the accession form first). P2RY12 is the target of clopidogrel. Smallest fix: when an accession-shaped input finds no UniProt entry, try it as a gene symbol before answering.

### S4. Common variant names read as "absent", and merged rsIDs as "absent" or "failed"

- `get variant "MTHFR C677T"` and `get variant "F5 R506Q"` (factor V Leiden) return `absent`, exit 1. Both are the names in everyday clinical use, but neither is a protein change in current numbering (the same variants answer as `MTHFR A222V` or rs1801133, and `F5 R534Q` or rs6025). The program reads them as protein changes and reports no such variant.
- Merged rsIDs: `get variant rs8175347` (the older ID for UGT1A1*28, merged into rs3064744) returns `absent`; `rs4134713`, `rs1801711` and `rs199826652` (merged into rs1801133, rs6025 and rs113993960) return `failed`, exit 4, with the source marked `ok`. None points to the current ID.
- A ClinVar ID that does not exist reads as answered when a section is named: `get variant clinvar:999999999 clinvar` returns `complete`, exit 0, with an empty ClinVar section; without the section it is `absent`. (The CLI review's `get gene BRAF bogussection`, exit 0 and `complete`, is the same shape and still open.)
- Refused with a usage error, which is honest but unhelpful: `CFTR F508del`, `TP53 R213X`, `BRCA1 185delAG`, `DPYD*2A`, `MTHFR 677C>T`, and any `chr7:g...` form without `--build` (while `7-55181378-C-T` assumes GRCh38).
- **Question for a clinical reviewer:** should a gene-and-protein lookup that finds nothing say "absent", or say that the name may be a legacy or DNA-level name? Smallest fix: on an empty gene-and-protein lookup, add that notice; for a merged rsID, say what it was merged into; for an ID that does not exist, `absent` with or without a section.

### S5. Other places where the same thing asked two ways disagrees

- **Companion diagnostics.** `search diagnostic --source fda-cdx --biomarker PD-L1` returns 15; `--biomarker PDL1` and `--biomarker CD274` (the approved gene symbol) return `complete`, 0. `HER2` returns 34; `ERBB2` returns 36. The filter matches the FDA table's own wording. Say so in the reply when it finds nothing or the value is a known gene alias.
- **Gene symbol against alias.** `get gene TTF1` opens TTF1 (transcription termination factor 1); `get gene TTF-1` opens NKX2-1, the gene clinicians mean by "TTF-1". `get gene MST1` opens MST1, not STK4. Both are right by HGNC's rules and both are `complete` with no hint (`crates/biomcp-query/src/gene/resolve.rs`: aliases are consulted only when no symbol matches). **Question for a clinical reviewer:** should a symbol that is also another gene's alias carry a notice?
- **Trial condition text.** `search trial --condition "Crohn's disease" --count-only` 2,121; `"Crohn disease"` 2,130; `"Crohns disease"` 2,113. `ALS` 1,099; `"amyotrophic lateral sclerosis"` 1,025. `"heart attack"` 4,002; `"myocardial infarction"` 3,941. This is the registry's own text search, and `--condition-id` is stable (MONDO:0005011 gives 2,130). Add a notice on free-text condition searches that points to `--condition-id`.
- **Articles in PMC with no PubMed ID.** `get article PMC6711238` and `get article PMC6703886` return `absent`, exit 1. Both exist in PMC with a DOI and no PMID. The lookup goes through PubMed only (`crates/biomcp-adapters/src/pubmed/query.rs:114`).
- **Unknown against unsupported.** A drug name the source does not know is `absent` (STI571), a usage error (`get drug notadrugzzz`, T-DXd) or `failed` (anything with a slash: `sacubitril/valsartan`, and `lopinavir/ritonavir`, finding F11 of the 2026-11-29 review, which is `absent` with MyChem disabled and `complete` as "lopinavir + ritonavir"). An ID in a form the program does not read is `absent`, as if the thing did not exist: `get gene NCBIGene:7157` (while `get gene 7157` opens TP53), `get protein PDCD1_HUMAN` and `EGFR_HUMAN` (the entry names the program itself prints). Unsupported forms should be usage errors that name the supported forms; unknown names should be `absent`.

### S6. The new "use the MCP" page tells hosted users to add a key the hosted service refuses

`site/src/content/docs/getting-started/use-the-mcp.mdx` (f7686c156) line 70 says "A source says it needs a key. Add your own key for that source on your account page", and lines 126 and 207 use OncoKB as the example. The hosted service accepts NCBI, NCI and openFDA keys only (hosted repo `src/keys/catalog.rs`, `docs/user-keys.md`). Lines 176-181 define `complete` as "Every source the question needed answered" next to an example where OncoKB was skipped. By a helper's read, eight of the page's ten examples were last run on 2026-12-03 though the page says "verified: 2026-12-07", and neither this page nor the Claude Desktop page it links gives a download link for the desktop extension that line 97 tells readers to install. Fix before the page is published.

### S7. Release and hosted items

- **The hosted support page links to a page that does not exist.** Hosted repo `src/pages/support.html:7` links to `https://biomcp.org/get-started/troubleshooting`, which returns 404; `/troubleshooting/` returns 200.
- **The release workflow publishes to PyPI before the GitHub release exists.** `.github/workflows/release.yml:378-379`: the PyPI job needs the container job, not the GitHub release job (`:309-310`). If the GitHub release step fails, PyPI already holds a 1.0.0 that cannot be replaced. Make PyPI need the GitHub release job.
- **Over stdio MCP, a save into a folder can write a dot-file.** `crates/biomcp/src/command/mcp_policy.rs:121-143` checks only the caller's save path. `crates/biomcp/src/save.rs:32-36` then appends a file name taken from the source when the path is a folder, and `crates/biomcp-types/src/query/article_supplement.rs:136-141` rejects only slashes, `.` and `..` (`crates/biomcp-adapters/src/pmc_oa/location.rs:17-24` allows a leading dot). Read from the code, not reproduced. Local stdio only, new files only. Apply the hidden-file check to the final path.
- **The hosted account page offers a choice the service does not allow.** `src/account/render/sources.rs:133-138` says "or choose non-commercial academic research"; the usage ceiling is the restricted level.
- **Small text faults.** Article search replies carry empty PubMed warning notices on ordinary searches. The help text for `get drug` is cut off mid-sentence ("Brands identical to") and repeats option lines in `docs/reference/commands.md`. Several refusals carry the unhelpful message "expected a supported command with checked arguments" (`get disease EFO:0000253`, `get drug T-DXd`).

## After launch

- No page to list or revoke connected apps; tokens are verified offline only (hosted repo `docs/sign-in.md:27`, `src/auth/verifier.rs:68-109`).
- By a helper's read, not reproduced: account write routes have only a per-address rate limit (hosted repo `infra/lib/edge.ts:109-149`); a client that disconnects early can hold its per-user slot for up to 270 seconds (`src/proxy/ownership.rs:31-53`); a saved key whose name leaves the accepted list cannot be deleted (`src/account/routes.rs:234-243`).
- 62 of the 430 floor numbers in the weekly census (`scripts/weekly_reach_floors.json`) are zero, so those source slices can go empty without an alarm.
- The short-page check (`crates/biomcp-query/src/status.rs:265`) is not applied to Europe PMC, PubMed, ClinVar, CIViC, UniProt, Reactome or GWAS (an item of the 2026-12-02 answer-correctness analysis, partly fixed). Local bundles carry no copy date (same analysis, deferred in 1377 with no idea file).
- A wrong reference base reads as `absent`, not as a mismatch: `get variant 7-140753336-G-T` (the reference there is A).
- Cell-line search does not rank the exact name first: `search cell-line HeLa` and `MCF-7` do not show the line itself (CVCL_0030, CVCL_0031) in the first five of 2,355 and 698 results; `MCF7` and `MCF-7` give 632 and 698.
- Spelling variants: `search pathway "MAPK signaling"` and `"MAPK signalling"` return different first pages; `search disease leukaemia` returns 93 and `leukemia` 304.
- `saved.sqlite` is created with default file permissions (`crates/biomcp-query/src/store/saved/store.rs:166`); the cache file is created owner-only.
- The PDF reader runs in a child process that is capped but not sandboxed, with no memory cap on macOS and no limits on Windows (`crates/biomcp/src/pdf_child.rs:128-153`; helper's read).
- The bundled Purple Book file is from October 2026.

## Cleanup

- Three internal machine nicknames remain in more than 100 files under `sdlc/`, in two source comments (`crates/biomcp-adapters/src/pdf/download.rs:14`, `crates/biomcp-adapters/src/chembl/target.rs:9`) and in one test README, although ticket 0992 is complete and `sdlc/decisions/2026-11-16-review-follow-ups.md` item 3 says they are replaced before the history is published. `scripts/check_docs.py` skips the folders they sit in. By a helper's count, build-job IDs appear in about 800 files and agent message IDs in about 270; no ruling covers those.
- `.claude-plugin/marketplace.json:12` still says "Read-only biomedical search and evidence retrieval", though the program can save files. `manifest.json` and `server.json` say "cancer care evidence" where the README says "biomedical research".
- `docs/development.md` (near line 109) still tells the reader to configure GitHub Pages to serve biomcp.org; the release workflow's installer job (`.github/workflows/release.yml:440-461`) still commits `install.sh` to the Pages branch, which now only redirects to biomcp.org. Remove the job or the doc line.
- `sdlc/decisions/2026-10-24-pdfs-are-downloaded-not-read.md` is contradicted by the shipped PDF reader; `crates/biomcp-adapters/src/pdf/download.rs:1` carries the stale comment.
- `sdlc/plan.md:3` points to `planning/build-plan.md`, which is stale; `ROADMAP.md:468` likewise. Ticket 1028 (gene-set enrichment) is open but is in no plan. `tests/cases/drug/approvals-incomplete-top.yaml` tells a different story from its name (earlier finding, still open).
- Two `#[ignore]` tests are run by nothing: `crates/biomcp-fetch/tests/bundle.rs:450` and `crates/biomcp-adapters/src/monarch/native_contracts.rs:6`.
- By a helper's read: `site/product.config.mjs:1` and `site/scripts/run-examples.mjs:53` name another internal project; `site/src/content/docs/reference/data-sources.md:16,19` shows internal notes as licence labels; `first-query.mdx` says "BioMCP 1.0.0" where the output says `biomcp 1.0.0`; the CHANGELOG and CITATION files carry no release date; the LICENSE copyright holder differs from the manifests.
- Hosted repo, by a helper's read: its `sdlc/plan.md` is stale, ticket 0011 is open, `docs/operations.md:51,109` are stale, the usage level has three names across pages, the image's default `DOCUMENTATION_VARIANT` is `legacy` (`Dockerfile:5`), and `config/documentation.json` pins the old docs commit, so a hosting build does not pick up the new docs branch by itself.

## Earlier findings: do the fixes hold?

Nearly all hold. A helper rechecked the findings of the 2026-12-02 release review, the 2026-11-29 quality-and-test review, the 2026-12-02 answer-correctness analysis, the CLI review and the docs review against the code; I rechecked a sample live.

- **Hold, rechecked live:** citation evidence returns `complete` for both test pairs; `search variant --gene FANCM --protein "Q1701*"` finds the variant; upper-case drug names (NELARABINE, PEMBROLIZUMAB) resolve; a preprint DOI is found through Europe PMC; `clinvar:217107` and `VCV000217107` agree; a disabled ClinGen section is `partial`, not empty.
- **Hold, read in code:** the installer's banner check before replacing a file; the compiled-in checkout path; the fixture check for licensed sources; upgrade links; the build-module gap in the tool-proof selector; the status-word check; the saved-work findings; hosted findings 4, 5, 7, 9 and 14; and hosted finding 13, the deploy digest check (`Makefile:104-112` and `scripts/security_deploy.py:26-37` in the hosted repo).
- **Only partly fixed:** the exact-condition zero (S1); the slash in drug names (S5); the stress run, which is still only in the plan's prose (B8); the short-page check and copy dates (after launch).
- **Open by decision:** `get gene BRAF bogussection` exits 0 as `complete` (CLI review, declined); the hosted service builds its own copy of the docs (release review finding 12, accepted by rulings); the account call-limit risk (finding 17, deferred).
- **Could not tell:** the default timing of the GTR sync; whether `search article --drug` marks the reply partial when the name lookup itself fails.

## What held up (strengths)

- **Outages are reported honestly.** I took 16 sources down one at a time across about 80 commands, and all of them at once. Apart from the cases in S1, every reply was `failed` or `partial` with the source named, never `complete` or `absent`. `--offline` replies are `failed`, never empty.
- **Ambiguity is usually surfaced, not guessed.** Ambiguous gene aliases (MLL2, TAZ, NRF2, PD1, p16) return candidates in `get gene` and `get protein`. Obsolete disease and phenotype IDs return `partial` with the replacement. A trial search on an obsolete condition ID says the registry was not searched. `get disease <name>` refuses and sends the reader to search, so disease synonyms cannot silently diverge. rsIDs with several alleles return candidates.
- **Same question, same answer held where the 1405 work reached.** Gene aliases in article, trial and pathway search (PD-L1, PDL1, CD274 agree); EGFR T790M in thirteen notations; albuterol and salbutamol; Enhertu and trastuzumab deruxtecan in FAERS; six names for trastuzumab deruxtecan in trial search bar one; letter case almost everywhere; the command line and both MCP styles gave the same reply in every pair I ran.
- **Installer.** It verifies checksums, accepts the 0.9 layout and checks the banner before replacing a file. The script the hosted service will serve is byte-identical to the core's `release/install.sh` and works against the current 0.9.3 release assets, so deploying hosting before the 1.0 release does not break installs.
- **Release identity.** By a helper's read, workflow actions are pinned by commit and tools by digest, there are no ignored advisories, and publication rechecks what it is about to publish.
- **Hosted service.** The usage ceiling defaults to the restricted level and the stored setting cannot exceed it (`src/config/settings.rs:184-187`, `src/proxy.rs:200-225`); all client `x-biomcp-*` headers are stripped (`src/proxy.rs:118-137`); tokens are checked for signature, issuer, audience and expiry (`src/auth/verifier.rs:68-109`); `make deploy` refuses to run without the qualified-image record and checks local image digests against it. By a helper's read, keys are bound to the user with KMS, logs carry fixed labels only, and a failed dependency fails closed. Nothing critical or high was found in the hosted security read.
- **Core security.** By a helper's read: keys go only to their own host, redirects are off, the HTTP front is strict, MCP callers cannot reach process controls, and next steps are argument lists, not shell strings.
- **Docs site.** By a helper's read: 8,391 internal links resolve, counts match the program, hosted steps match the hosted code, and the earlier docs-review findings are fixed.
- No credentials, real internal paths or TODO markers were found in the public tree.

## Suspicions (not supported well enough to be findings)

- After a hosted deploy, nothing compares the running task's image digest with the qualified record, and `scripts/deployed_check.py:155-164` cannot tell a new deploy from the old one because `/health` already says 1.0.0. (The pre-deploy check does compare digests.)
- The core pins a BioData revision; I did not confirm that revision is on the public repository, which the tag needs.
- A re-pushed tag might overwrite container tags (`release/publication.py:41-52`); helper's read only.
- Other query-syntax characters in source synonyms (brackets, colons, asterisks, quotes) may break PubMed, ClinicalTrials.gov or openFDA searches the way "#" does in B1. Only "#" was reproduced.
- `get variant "Egfr T790M"` returns the variant as one candidate where `EGFR T790M` returns it as resolved: same record, different wrapper. Mixed-case gene names may take a different path elsewhere.
- Three live results were source timeouts on the day (OLS for `search disease ALS`, Europe PMC for one DOI, ClinGen for one gene). All were reported as `failed` or `partial`, which is right; I did not check whether the time limits are too tight for a cold start.

## What I did not get to, and confidence

Not done:

- I did not run the landing gate, the full suite, the stress run or the release workflow; gate findings come from reading the scripts.
- The hosted service is not deployed and I may not touch its accounts, so sign-in, consent and the account page were read as code and as the public pages, not exercised. Only the restricted usage level was read closely.
- Probes ran on a03d79c29. The later commits on the 1409 branch and the 1410 branch were not probed; B5's record choices may already have moved.
- MCP over HTTP was not probed (stdio only). Linux and Windows artifacts, the installer run, performance and load were not tested.
- Not probed at all: studies and cBioPortal, GWAS, organisation and biomarker trial search, article citations, references and supplements, AlphaGenome, anything needing a key.
- I did not build the docs site or run its example checks; I read the new page, the branch diff and a helper's review.
- Each probe ran once. Live counts move from day to day; the differences reported are between commands run minutes apart.

Confidence:

- **Correctness of answers.** High that each listed defect is real: each was reproduced live, and for B1 to B4 the cause was read in the code and the source's own answer checked. Low that the list is complete: a third of my groups disagreed, I chose them in an afternoon, and entire entities were not probed. Expect more of the same class.
- **Honesty of replies.** Medium to high for outages (broadly tested); medium for "complete" on truncated or warned searches (three cases found, not swept).
- **Security and data rights.** Medium. Read-only, mostly by helpers, with spot checks. Nothing critical found; the hosted flows were not exercised.
- **Release readiness.** High for the order, pin and qualification findings (each verified in the files). Medium for the hygiene list (helper counts).
- **Gate trust.** High that the gates cannot catch B1 to B5, since they did not.
- **Docs site.** Medium.
