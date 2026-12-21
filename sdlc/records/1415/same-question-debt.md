# Same-question sweep: starting debt (1415, 2026-12-08)

The live sweep (`make same-question-sweep`) was run on this branch after merging main at 0fe3f7f80. Without the allow list, 53 of the 364 groups then in the file disagreed. Each is now listed in `tests/same-question-known.json` with the open ticket that fixes it and what the sweep saw. With the list, the run passes, and a listed group that starts to agree fails until its entry is removed.

| Ticket | Groups | What disagrees |
| --- | --- | --- |
| 1409 | 1 | `get drug hydrocortisone` opens the acetate; cortisol and Cortef open hydrocortisone (fixed when 1409 landed; entry removed after live run j57852) |
| 1411 | 1 | Article search for hydrocortisone is complete with 0 against 4,668 for Cortef |
| 1414 | 4 | Label lookups: Wellbutrin and Glucophage absent; adalimumab against Humira and the valproate names open different labels |
| 1416 | 1 | Exact-condition trial search in lower case is complete with 0 |
| 1417 | 13 | Other ID forms: NCBIGene and ENTREZ gene IDs, UniProt entry names, accession-shaped symbols (P2RY12, P2RY13, and B3GAT1 from the review), legacy variant names (MTHFR C677T, F5 R506Q), a merged rsID, an alternate HPO ID in sections, a study ID in upper case |
| 1420 | 26 | Drug names widen differently: FAERS and trial totals for paracetamol, aspirin, adrenaline, Cortef, Coumadin, Plavix, Advil, Zoloft and T-DXd; CPIC and ClinPGx for Plavix, Coumadin and paracetamol; Enhertu, Entresto and STI571 records; a Klor-Con recall total; from the review, Humira opening the biosimilar Abrilada (fixed when 1410 landed; entry removed after live run j57966) and the ChEMBL ID for pembrolizumab opening another MyChem record |
| 1421 | 9 | Gene aliases: ClinVar and variant search for HER2, MLL2, TAZ and p16 complete with 0; HER1, cMYC and MST-1 absent in `get gene` or `get protein` |

Three listings were a judgement, checked by the 1415 review. The ChEMBL ID for pembrolizumab opens a different MyChem record from the names, so it moved to 1420, which owns which record a drug opens; neither ticket names it yet. The study ID in upper case stays under 1417, whose outcome does not yet name study IDs. `get gene HER1` and `get protein HER1` stay under 1421, but HGNC lists no HER1 alias for EGFR (only ERBB1 and ERRP; UniProt lists HER1), so 1421's HGNC rule alone will not fix them: whether gene lookup also reads UniProt gene names is the PM's call.

## Changed by the 1415 review

The review found three ways a disagreement passed the sweep, and closed them:

- A `usage` reply was skipped, so `get protein B3GAT1`, refused as a deleted UniProt accession while Q9P2W7 opens the protein, passed (a 1417 item). A refusal now fails its group unless the group's `"refused"` map lists that way with the command's reason; 101 ways in 56 groups are listed, each with the reason the live reply gave. Ways whose refusal is worth a product look: `get variant "CFTR p.Phe508del"` and `"TP53 R213X"`, frameshift names such as `BRCA1 E23fs`, `search trial --country USA` and `UK`, and `get disease` by name (retired by design).
- A `partial` reply was skipped, so `get drug Humira` opening the biosimilar Abrilada passed, and 13 biologic groups whose replies are all partial (MyChem `bad-reply`) were never compared. A partial reply in a record group is now compared by its records, as candidates.
- A shared rsID made two alleles the same record: KRAS G12V and G12D share rs121913529. An rsID now counts only when no ClinGen or ClinVar ID tells the records apart, and IDs a reply gives one record link the others in its group.

After 1409 landed, its own-name group became four one-question groups (hydrocortisone acetate, prednisolone, metformin hydrochloride, noradrenaline), which agree live (j57852), and `drug.get.hydrocortisone` went stale and left the allow list. After 1410 landed, its `drug.get.trastuzumab` group took the new format, the 13 antibody groups compare complete replies, and `drug.get.adalimumab` went stale and left the list, which now holds 53 entries (j57966). Judged again offline from the live run j57698 on the same file, 0 of 360 groups fail, 55 are on the allow list and 2 are unsettled. Release qualification now runs the sweep with `--release`, which fails every listed group not accepted for release; no entry is accepted (PM, 2026-12-08).

With 1422 a label is chosen by a written factual rule (own name, then the Orange Book or Purple Book reference, then original packager, then newest effective date). Its `drug.label.boxed.valproate` group became one question, `drug.label.boxed.divalproex` (divalproex sodium, divalproex, Depakote): valproate names the valproate sodium injection labels and valproic acid the valproic acid capsule and syrup labels, which are other FDA products, so under that proxy rule they are not the same question. `drug.label.boxed.adalimumab` and the divalproex group agree live (j58548) and left the list.

The 1422 review tightened how partial replies compare: a partial reply also offers its name lookup's alternatives, another way agrees with it when that way's record is one it opened or offers, and two partial replies agree only when each one's opened record is among the other's opened or offered records, so one shared alternative no longer hides a disagreement.

## Groups taken out

The earlier sweep file mixed questions in some groups. Each group now holds one question and states what must agree. Removed as not one promised question:

- Free-text searches whose spelling the source matches as it likes: trial conditions as text against an ontology ID (NSCLC, ALS, Crohn's; 1418 adds a notice pointing to `--condition-id`), OLS disease text (NSCLC, leukaemia), Cellosaurus text (MOLM-13, MCF 7, NCIt code against a disease name), Reactome text (signalling), MyChem drug text search, and FDA companion diagnostic biomarker wording (PD-L1, PDL1, CD274).
- Ways that ask about something else: `get gene TTF1` (an approved symbol of its own, not NKX2-1), `get disease OMIM:105400` (ALS type 1), Gleevec in Drugs@FDA (two applications), `get drug "vitamin B12"` (a class name), `get protein CDKN2A` (two proteins), `search trial --acronym` against `--id`, searches with and without a species filter, and variant recurrence and ClinVar assertion ways the commands refuse as asked (they need one allele and an explicit cohort).
- Duplicates of other groups.

## A broken alias fails the sweep

With HGNC's alias lookup in `crates/biomcp-query/src/gene/resolve.rs` pointed at previous symbols instead, `make same-question-sweep SWEEP_GROUPS="gene.get.erbb2 trial.gene.erbb2-alias"` failed: HER2 and Her2 became absent while ERBB2 opened HGNC:3430, so `gene.get.erbb2` and `gene.get.erbb2-alias-case` disagreed. The same groups passed on the unchanged code. Trial search by HER2 turned `partial` under the break, which is honest and so not a disagreement.

## Changed by 1417

1417 resolves a gene with a variant name in another form only through the names ClinVar files (its variant-name index, then the other names submitters gave each allele), follows dbSNP merges, and reads NCBIGene IDs, UniProt entry names, study IDs in upper case and alternate HPO IDs in sections; its 10 allow-list entries left the list, and the ways the sweep listed as refused for CFTR F508del, TP53 R213X, BRCA1 185delAG, DPYD*2A and MTHFR 677C>T now answer and left the refused maps. `BRCA1 E23fs` moved out of `variant.get.brca1-185delag` into its own group: ClinVar files eight different BRCA1 frameshifts at codon 23 under p.Glu23fs, so the short form is a question about all of them, answered as candidates, not the one allele 185delAG names. `factor V Leiden` (three words) and `--country USA` and `UK` stay refused.
