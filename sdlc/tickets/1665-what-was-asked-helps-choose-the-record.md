# 1665 — What was asked helps choose the record

Status: COMPLETE.
Landed: b312ae1da4c58297f2013ed14b6ff2ed8f45224c

Kind: bug.
Milestone: 1.0.2.
Worth: A, because a person who asks for a drug's boxed warning can be shown a different kind of product that has none.
Reported by: our ten questions in ordinary words, asked of the published 1.0.1 on December 23, 2026, and an independent review of the code the same day.
Files: crates/biomcp-query/src/drug/ (resolve/named.rs, label_choice.rs, label_elsewhere.rs), crates/biomcp/src/retired/disease.rs, crates/biomcp-types/src/query/disease/, crates/biomcp-query/src/prepare.rs, crates/biomcp-query/src/disease/orphadata.rs, crates/biomcp-query/src/variant/ (shorthand.rs, sections.rs), the usage-error text for `get cell-line`, tests/cases/, tests/replies/, release/notes.md

## Outcome

What a person asked for helps choose the record, and the reply says first which record it chose and why.

## Cause

BioMCP settles which record or source to read before it looks at the section asked for.

- `get drug minoxidil label --label-section boxed_warning` opens Women's Rogaine, a skin product with no boxed warning. 27 of 288 minoxidil labels have one, all oral tablets. Ketorolac opens eye drops with none, while 116 of 145 labels have one.
- `get disease "cystic fibrosis" prevalence` is refused, because any name is treated as an old 0.9 spelling. By number it is refused again until a source is named, though only one source has prevalence. Then the first read downloads whole Orphanet files and fails as too large.
- `get variant "MEFV M694V"` with a section finds two candidates and reads the section for neither.

## Build in this order, one step at a time

1. **Drug labels first**, because a missing boxed warning could hurt someone. When the label usually opened lacks the section and others have it, read the first one that has it, in the usual order. Say so before the text: how many labels have it, their routes, and that the usual pick, by name and route, does not. The status stays `partial` and the others are listed.
2. **Diseases.** Open a name when it is the label of exactly one MONDO disease and no other disease carries it as a name. Otherwise offer the candidates, each with a command that keeps the section asked for. A section that only one source has uses that source.
3. **Prevalence.** With no stored copy, read Orphanet's address for that one disease, about 15 KB.
4. **Variants.** With two or three candidates, show the asked section for each. With more, list them as now.
5. **Cell lines, the message only.** `get cell-line HeLa` is still refused, but the message is wrong. In the terminal it blames `search cell-line`, a command nobody typed. In JSON it says "value not accepted: give error.option a value valid_values accepts". Both should say that `get cell-line` needs an accession, such as CVCL_0030, and give the search to run: `biomcp search cell-line HeLa`. Check whether other `get` commands blame a search the same way, and fix the shared cause.

## Keeps

- **A question that 1.0.1 answers is still answered the same way.** Only a wrong choice or a refusal changes. When the usual label has the section, that label still opens.
- Nothing is picked silently, and BioMCP [doesn't guess what someone means](../decisions/does-biomcp-guess-meaning-from-text.md). "Lupus" is the name of two MONDO diseases, so it offers both.
- A label opened by set ID, and a disease opened by number, never change to another.

This reverses two earlier limits: 1660 left alone which label a generic name opens, and `sdlc/planning/slices/disease.md` says get never selects by name. Correct that page.

## Proof

- Each case above fails on main and passes here, from replies recorded on the day.
- Clindamycin still opens the capsules, flecainide's reply names the labels that carry the warning, and a name with one label sends the same requests as before.
- `get cell-line HeLa` names the right command in the terminal and in JSON, and the search it gives runs as printed.
- "Lupus" offers two diseases, and each offered command runs as printed.
- State the requests each path sends, before and after. Expect one more for a label or a disease name, two for prevalence, and one or two for each variant candidate.
- Name every existing case that changes, and why. The review expects six cases and one runner test.
- The reviewer asks ten questions the builder has not seen.

## Defers

Which label opens when no section is asked for.

## Where this stands

Ready for review. Not landed.

- **Changes:** the section asked for now helps choose the label, a disease name that belongs to one MONDO disease opens it, prevalence reads Orphanet's pages for that one disease, two or three variant candidates each show the section, and `get cell-line` says it needs an accession.
- **Deleted:** the refusal of disease names as an old 0.9 spelling, the need to name the only source a section has, and the terminal's habit of blaming the suggested search.
- **Proof:** a new case for each fault that fails on main and passes here, from replies recorded on the day, and the same replies as 1.0.1 for 24 ordinary lookups replayed from their own recordings.

### Old and new replies

Live replies of December 23, 2026: the published 1.0.1, then this branch.

| Asked | 1.0.1 | Now | Requests |
|---|---|---|---|
| `get drug minoxidil label --label-section boxed_warning` | Womens Rogaine Unscented (`TOPICAL`), no warning text; the hint counts 27 of 288 labels with one | Minoxidil tablets (`ORAL`), with the warning. The hint first says that 27 of 288 have it, all `ORAL`, and that Womens Rogaine Unscented (`TOPICAL`) does not. `partial` | 12 → 13 |
| `get drug ketorolac label --label-section boxed_warning` | Acular eye drops (`OPHTHALMIC`), no warning text | Sprix (`NASAL`), with the warning. 116 of 145 have it: 54 `ORAL`, 46 `INTRAMUSCULAR/INTRAVENOUS`, 15 `INTRAMUSCULAR`, 1 `NASAL`. `partial` | 9 → 10 |
| `get drug flecainide label --label-section boxed_warning` | A Flecainide Acetate label with no warning | The first Flecainide Acetate label with the warning. 20 of 25 have it, all `ORAL`; the reply names six of them. `partial` | 5 → 6 |
| `get disease "cystic fibrosis" prevalence` | Refused: "select an exact CURIE before get" | Opens MONDO:0009061 and says why; one Orphanet record with 62 estimates. `complete` | 0 → 4 |
| `get disease MONDO:0009061 prevalence` | Refused until `--source orphadata` is given; then `failed` | The same record. `complete` | 0 → 3 |
| `get disease lupus phenotypes` | Refused | Offers MONDO:0007915 and MONDO:0004670, each with a command that keeps `phenotypes`. Both ran as printed. `partial` | 0 → 1 |
| `get disease MONDO:0007915 phenotypes` | Refused: add `--source monarch` | Monarch's phenotypes. `complete` | 0 → 2 |
| `get variant "MEFV M694V" clinvar` | Two candidates, neither with ClinVar. `partial` | The same two, each with its ClinVar section. `complete` | 2 → 4 |
| `get cell-line HeLa`, terminal | Blames `search cell-line` | "get cell-line needs an accession, such as CVCL_0030; search cell-line finds it by name. Try biomcp search cell-line HeLa." | 0 → 0 |
| `get cell-line HeLa`, JSON | "value not accepted: give error.option a value valid_values accepts" | The same sentence, and `next` runs `search cell-line HeLa` | 0 → 0 |

Clindamycin still opens the capsules, with the same requests. A name with one label sends the same requests.

### Requests

- **Label by name:** one more, and only when the usual label lacks the section and another has it. Two sections asked for at once can open two labels, and each is checked with DailyMed, so minoxidil's `boxed_warning,indications_and_usage` takes two more.
- **Disease name:** one, to OLS.
- **Prevalence with no stored copy:** two for each linked Orphanet record, after one to MyDisease for the links. This corrects the plan above, which expected two in all. Cystic fibrosis has one record, so two; Marfan syndrome has two, so four. One reply reads three records at most, so six. Past three it names the rest, offers each in `next` and is `partial`. If one record's page fails, the others are shown and the reply says which failed. In MONDO's release of 2026-12-01, 8,964 diseases link to Orphanet: 8,867 to one record, 88 to two, 6 to three, and one each to four, five and six (MONDO:0009726, MONDO:0015912 and MONDO:0010663). A copy from `sync orphadata` still answers first, with no limit.
- **Variant candidates:** one for each candidate's ClinVar section. `population`, `erepo` and `civic` first need one ClinGen Allele Registry lookup for each candidate: MEFV M694V takes 5 requests for `population` and 6 for `erepo`.

### The same answers as 1.0.1

Twenty-four of 25 lookups saved from 1.0.1 give the same answer and send the same number of requests. Twenty-three are byte for byte the same; the other, "cystic fibrosis" `gene-validity`, is explained below. Each was replayed from its own recording.

The 25 lookups saved before any change:

- **Labels (10):** clindamycin, warfarin, tazarotene and Ozempic `boxed_warning`; metformin `indications_and_usage`; Keytruda `warnings_and_cautions`; atorvastatin `contraindications`; imatinib and minoxidil with no section; and Womens Rogaine Unscented's `boxed_warning` by set ID.
- **Diseases (9):** MONDO:0009061 alone, with `synonyms` and with `xrefs --source mydisease`; MONDO:0007915 `phenotypes --source monarch`; MONDO:0007739 `genes --source monarch`; DOID:1485; ORPHA:586; "cystic fibrosis" `gene-validity`; and `search disease lupus`.
- **Variants (6):** HFE C282Y, rs6025 and rs334 with `clinvar`; MEFV M694V and KRAS G12C with no section; and BRAF V600E `clinvar`.

BRAF V600E `clinvar` changes on purpose: it has two candidates, and each now shows the section (2 → 3 requests). "cystic fibrosis" `gene-validity` differs from its first saved reply only because the recording leaves out GenCC's large file; 1.0.1 replaying the same recording gives the same answer as this branch.

### Existing cases that changed

The review expected six cases and one runner test. Eight cases, two runner tests, one library test and two rows of the drug-name table changed.

- `drug/label-section-elsewhere`: opens the oral tablet. Its size limit goes from 4,480 to 6,200 bytes, for this case only and approved by the project manager. The reply is now 6,059 bytes, and 1,762 of them are the warning that was missing. No product limit changed.
- `drug/label-others-unchecked`: two flecainide steps open the first label that has the warning.
- `drug/label-product-section`, and two of the three trials in `drug_label/product_section.rs`: the section asked for now opens FAVLYXA.
- `disease/name-recovery`: the name opens where it was refused.
- `disease/get-refusals`: MONDO `genes` needs no source, so that refusal is gone.
- `same-question/obo-ids`: `breast_cancer` is read as a name, so it is `absent` with a search where it was refused.
- `grammar/usage-missing-option`: its example no longer lacks an option. It now uses `get diagnostic P170019 supplements`.
- `grammar/wrong-forms-name-the-fix`: its step names a source, so it still tests the wrong form.
- `cell-line/name-recovery`: the new message.
- `first_read.rs`, `prevalence()`: reads one disease's pages, not the whole files.
- `disease_contracts.rs` in `biomcp-types`: a name such as "breast cancer" is now accepted as an ID. `MONDO_0007254`, and a name asked of another ontology, are refused.
- `drug_names.jsonl`, lines 136 and 145: the section asked for chooses the label.

New cases: `drug/label-section-chosen`, `disease/name-opens`, `disease/prevalence-one-disorder`, `variant/get-few-candidates`, a runner test for one failed Orphanet record, and two lines in `cli_errors/plain.rs`.

### Other `get` commands with the cell-line fault

The terminal took the command's name from the suggested next step. Two commands did this: `get cell-line NAME` and `get drug NAME --source fda-dsc`. Both now name themselves. The other `get` commands I tried already did.

### What a reviewer should know

- **An older label can open.** The rule takes the first label with the section in the usual order, which can be a repackager's older copy. When the usual label and the one opened share an application, the reply gives both dates.
- **A synonym is offered, not opened.** "SLE" and "type 2 diabetes" are other names for a disease, not its MONDO label, so BioMCP lists the disease and doesn't choose it.
- **The notice's place.** Markdown says which disease was opened first. In JSON, `query.id` is the chosen MONDO ID, and the sentence is a notice on the first `sources` entry, after `result`.
- **The Orphanet pages in the tests are made up.** The repo's decision of 2026-11-16 keeps real Orphadata replies out, so `disease/prevalence-one-disorder` uses invented ones in the shape of that day's pages. Its OLS and MyDisease replies are live. I first pushed real pages to this branch and replaced them when the handoff check caught it. The branch was then rewritten, so no commit on it holds one.
- **Orphanet records with no page.** Of the first three records for MONDO:0015912, Orphanet had pages for one. The reply now names the two with nothing; the review added that, for the pages and for a stored copy.
- **SEER.** `get disease breast incidence` and `survival` now read SEER with no source named.
- **ClinVar's own candidates** keep the status `partial`. `CFTR Y1092X clinvar` listed three records and read none, because ClinVar states its number twice; that is fixed.
- **Files outside the ticket's list:** the `ols` and `orphadata` adapters, `context.rs`, `view/mod.rs`, `grammar/`, `mcp/typed.rs`, `variant/assertions.rs`, `disease/numeric_id.rs`, the generated schemas, `release/schema-reviews.json`, and the site's label, results, Orphanet and `get disease` pages.
- **One push went out while `public-scan` listed findings.** Every one was an ordinary word in ClinVar's recorded replies that the scan also treats as a private name, so nothing private was published. Later pushes stopped on any other finding.
- **The traced-cause record:** I read it through line 67 and did not see the reviewer's questions.

### What was run

- **`make handoff-check`:** every stage passed, the whole case suite included, except one library test. That test said a disease name can never be an ID; it is updated and now passes with the rest of its crate.
- **`make docs-check`:** passed up to one script test, `test_a_hung_command_or_empty_reply_fails_closed_and_the_run_continues`. It gives each stand-in command one second. Two of them missed it on a busy machine and passed when retried, so it counted 34 attempts, not 32. This branch doesn't touch that script or its test, and the same test passed in the handoff check that evening. The one part after it, `release.test_security`, was run on its own.
- **`make site-build`:** found one reference page out of date, now fixed, and was run again.
- **New and changed tests against main's code:** 18 fail there, each for the fault it covers. They all pass here. The two `grammar/` cases pass on both, because only their examples changed.
- **The comparison with 1.0.1** described above.
- **Live runs** of the cases above on December 23, 2026.

### Main becomes 1.0.2

1.0.1 is published, and the landing gate freezes the reply schemas of the version main names. This branch changes schemas, so the gate refused it while main still called itself 1.0.1. One commit on this branch sets 1.0.2. It releases nothing, and the published 1.0.1 schema baseline is unchanged.

- **By the site's own scripts:** four recorded examples that print the version and the line in the 0.9 command map that names it.
- **By hand:** the package files, `site/src/data/site.json`, and two cases that check the current version, `local/commands` and `readme/version`.
- **Two site pages and the source cautions say "BioMCP 1.0.2 or later".** The site check refuses a page that names the current version by itself, so "From 1.0.2" would fail there. `release/notes.md` keeps "From 1.0.2".
- **Unchanged:** the release date in `CITATION.cff` and the changelog's 1.0.1 heading. Only a release tag checks them.
- **`docs/development.md`** now says to set main to the next version straight after a release.

**Before 1.0.2 is published:** its release files don't exist, so `install.sh --version 1.0.2` fails. No page shows that command; `site.json` holds it unused. The other install and upgrade commands take the newest published release. A site published from main before then would show 1.0.2 in those examples, the command map and `version.json`, and `site/README.md` says not to publish it that early. `skill status` compares with the installed program, not with a published release, so a 1.0.2 build calls guidance installed by 1.0.1 `stale`.

**Checked on that commit:** `changed-schema-release-check` first and alone, then `compatibility-check`, the housekeeping and version cases, `docs-check` and `site-build`. The path selector names every check for a version change, so the rest ran too. `pre-job` and `changed-tool-proofs` had never run on this branch before.
