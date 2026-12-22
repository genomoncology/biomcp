# 1657 — Homepage questions open to show how an agent answers them

Status: OPEN.
Kind: feature.
Milestone: 1.0.1.
Worth: B, because the maintainer found the homepage's list of questions told readers nothing, and the account link named the wrong thing.
Files: site/src/content/docs/index.mdx, site/src/components/Questions.astro, site/src/styles/components.css

## Outcome

Each homepage question opens to show, in plain English, the steps an agent takes to answer it. The commands behind the steps are one more click away. The link at the bottom says "Your account".

## Text

The section is called "See how it works", with the line "Open a question to see how an agent answers it, step by step." Every command below was run on released 1.0.0 on December 22, 2026.

### Clinical research: "Find recruiting melanoma trials for BRAF V600E in the United States."

1. Search ClinicalTrials.gov for melanoma trials that mention BRAF V600E, are recruiting and have a site in the United States.
2. Open each match and read who can join. Some trials name BRAF V600E only to set a rule, such as which drugs a person must have tried first.
3. List the trials that fit, each with its ClinicalTrials.gov link.

```sh
biomcp search trial --condition melanoma --variant "BRAF V600E" --status recruiting --country "United States"
biomcp get trial NCT06194929 eligibility
```

### Variant interpretation: "What does ClinVar say about BRAF V600E?"

1. Find the exact DNA change. More than one change can be written as BRAF V600E.
2. Read its ClinVar record: how it is classified, for which condition, and how well reviewed that is.
3. Report the classifications with links, and point out where they disagree.

```sh
biomcp search variant --gene BRAF --protein V600E
biomcp get variant rs113488022 clinvar
```

### Rare disease: "How strong is the evidence linking SCN1A to Dravet syndrome?"

1. Look up SCN1A in ClinGen, where expert panels grade how strongly a gene is linked to a disease.
2. Find the Dravet syndrome entry. The epilepsy panel graded it "Definitive", the highest grade.
3. Give the grade, its date and the link to the panel's report.

```sh
biomcp get gene SCN1A clingen
```

### Drug safety: "What is the boxed warning on the warfarin label?"

1. Find the current warfarin label in the FDA's label data.
2. Read only its boxed warning, which starts "WARNING: BLEEDING RISK".
3. Quote the warning and name the label it came from.

```sh
biomcp get drug warfarin label --label-section boxed_warning
```

### Biopharma: "Which companies are running phase 3 trials for KRAS G12C?"

1. Search ClinicalTrials.gov for phase 3 trials that mention KRAS G12C.
2. Read every page of results, not just the first.
3. Group the trials by sponsor, and leave out any that only mention KRAS G12C in passing.

```sh
biomcp search trial --keyword "KRAS G12C" --phase phase3
```

### Literature review: "Find recent reviews on KRAS G12C inhibitor resistance."

1. Search PubMed for review articles on the topic since the start of last year.
2. Read the abstracts and keep the ones about resistance.
3. Summarize what they agree on, with a PubMed link for each.

```sh
biomcp search article --query "KRAS G12C inhibitor resistance" --type review --since 2025-01-01
biomcp get article 39732595
```

## Decisions

- The maintainer saw pictures of this design on the real page, phone and computer, and approved it on December 22, 2026. Build it as shown.
- Native `<details>` in one named group, so opening a question closes the last. No script. The first is open, so a reader sees what the others hold.
- The kind of work sits left of the question on a wide screen and above it on a phone. A command wraps only between options.
- The steps and commands are in the page's Markdown copy too.
- The page may be 1.5 screens tall at 820 × 1180, up from 1.3, with the first question open.

## Proof

- On a phone, tablet and computer, light and dark: no sideways scrolling, no accessibility failures, and every question opens by touch and by keyboard.
- Every command runs on the documented program and exits 0.
- `make docs-check` and `make site-build` pass.
