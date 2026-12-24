# 1669 — A broader name is not offered as the disease's own

Status: COMPLETE.
Landed: 8985615a062fcd012dfa4e4ff163d16a21c8e052

Kind: bug.
Milestone: 1.0.2.
Worth: A, because a reader who types a common name for a disease is sent only to a narrower one, and nothing says so.
Reported by: the nightly live check, December 24, 2026, group disease.get.aml. The behaviour came with 1665 and is in no release.
Files: crates/biomcp-query/src/disease/named.rs, crates/biomcp-adapters/src/ols/ (diseases.rs, descendants.rs, raw.rs), the disease name cases, release/notes.md, the `get disease` page

## Outcome

When a typed name finds a disease, BioMCP follows what MONDO says the name is: the disease's own name, or only a broader, narrower or related one.

## Cause

BioMCP treats every MONDO synonym alike. MONDO gives each one a scope: exact, broad, narrow or related. Read on December 24, 2026:

- "acute myeloid leukaemia" is a broad synonym of MONDO:0015667 (acute myeloid leukemia by FAB classification) and no synonym of MONDO:0018874 (acute myeloid leukemia). BioMCP says "One gives it as another name: MONDO:0015667" and offers only that, the narrower disease.
- "acute myeloid leukemia" is the label of MONDO:0018874 and a broad synonym of MONDO:0015667. BioMCP offers both and opens neither.

## Decisions

- **A disease's names** are its label and its exact synonyms. Only they count when BioMCP decides whether a name belongs to one disease.
- A name that is one disease's label, and no other disease's label or exact synonym, opens that disease. So "acute myeloid leukemia" opens MONDO:0018874. The notice also names a disease that has it as a broader name.
- A name that is only an exact synonym is offered, not opened, as now.
- A name that is only a broad, narrow or related synonym is offered with MONDO's own word for it, such as "MONDO gives it as a broader name for MONDO:0015667", and `next` also offers a disease search.
- A synonym with no scope, or one we don't know, is treated as not exact and is offered without a claim.
- BioMCP doesn't turn one spelling into another. It has no source for that.
- No request is added if OLS's search reply holds the scope. If it doesn't, tell the PM what it would cost before building.

## Proof

- Cases from live replies for: the label with a broad synonym elsewhere, a broad synonym only, an exact synonym only, two labels or exact synonyms (lupus or porphyria), and no scope. The first two fail on main.
- The disease groups of the nightly check, live, once.
- Every disease name in 1665's ticket and its review gives the same disease as before, or the change is listed and explained by MONDO's scope.

## Where this stands

Built and run live. The handoff check runs on the last commit, and the handover quotes its result.

- **Changes:** `get disease` reads the scope MONDO gives a name. Only a label or an exact synonym counts as a disease's own name; a broader, narrower or related name is called that.
- **Deleted:** the test that only asked whether the name was the label (`NamedDisease.labelled`), and with it the claim "One gives it as another name" for a name that is not exact.
- **Proof:** the new case `disease/name-scope`, from live replies of the day, fails on main and passes here; the names in 1665 give the same disease, or the change is listed below with MONDO's scope.

**No request is added.** The OLS search reply that 1665's lookup already gets holds the scope: each disease lists its names under `exact_synonyms`, `broad_synonyms`, `narrow_synonyms` or `related_synonyms`.

### What a reply says now

| Asked | Before | Now |
|---|---|---|
| `get disease "acute myeloid leukemia"` | Offers MONDO:0018874 and MONDO:0015667 | Opens MONDO:0018874. "MONDO gives it as a broader name for MONDO:0015667 (acute myeloid leukemia by FAB classification)." `next` offers that disease too |
| `get disease "acute myeloid leukaemia"` | "One gives it as another name: MONDO:0015667" | "MONDO gives it as a broader name for MONDO:0015667". `next` reads that disease, then searches for the name |
| `get disease hemochromatosis` | "a name of 2 MONDO diseases" | Offers MONDO:0021001, which has it as an exact synonym, first; then says it is a broader name for MONDO:0006507 |
| `get disease "fibrocystic disease of the pancreas"` | "One gives it as another name: MONDO:0009061" | "MONDO gives it as a related name for MONDO:0009061 (cystic fibrosis)", and a search |
| `get disease "trisomy 21" prevalence` | Offers MONDO:0700126 and MONDO:0008608 | Opens MONDO:0700126, says "BioMCP found no prevalence for MONDO:0700126; the other disease may have it, and next reads it", and offers MONDO:0008608 (Down syndrome) with the section kept |

Two additions the PM approved on December 24, 2026:

- **The offered search asks for 10 rows**, not 5, wherever a disease name offers it. For "acute myeloid leukaemia", MONDO:0018874 is the seventh of 23 results, so it is now on the first page.
- **An opened name also offers the other diseases that have it**, each with a command that keeps the section. Without that, "trisomy 21" prevalence was a dead end: MONDO links that record to no Orphanet record. The reply says that nothing was found only when every source answered, and it doesn't claim that the other disease has data. Run live as printed, the Down syndrome command returns Orphanet:870 with its estimates.

### The same diseases as before

Thirty-three names, asked live on December 24, 2026 (m5:4907) and answered by main's program and this one from the same replies. They include the disease names in 1665's ticket and its review. Twenty-four give the same disease or the same offers. Nine differ, each because of MONDO's scope:

| Name | Before | Now | The other disease has it as |
|---|---|---|---|
| breast cancer | Offered two | Opens MONDO:0007254 | broad: MONDO:0004989 (breast carcinoma) |
| porphyria | Offered two | Opens MONDO:0037939 | broad: MONDO:0019142 (inherited porphyria) |
| glioblastoma | Offered two | Opens MONDO:0018177 | broad: MONDO:0020690 (adult glioblastoma) |
| lung cancer | Offered two | Opens MONDO:0008903 | broad: MONDO:0005138 (lung carcinoma) |
| leukemia | Offered two | Opens MONDO:0005059 | broad: MONDO:0004355 (childhood leukemia) |
| lymphoma | Offered three | Opens MONDO:0005062 | broad: MONDO:0003659 (pediatric) and MONDO:0003660 (adult) |
| trisomy 21 | Offered two | Opens MONDO:0700126 (trisomy 21) | narrow: MONDO:0008608 (Down syndrome) |
| acute myeloid leukemia | Offered two | Opens MONDO:0018874 | broad: MONDO:0015667 |
| acute myeloid leukaemia | Offered MONDO:0015667 as its other name | The same disease, called broader, and a search | broad: MONDO:0015667 |

Porphyria is no longer an example of a name two diseases share, so the case for that is lupus, in `disease/name-opens`.

### What a reviewer should know

- **`gene-validity` by name follows the same rule.** It uses the same lookup, in `crates/biomcp-adapters/src/ols/descendants.rs`, which the ticket didn't list. A name that is one disease's label, and only a broader name of another, now gets that disease's descendants instead of "Several MONDO terms match".
- **The no-scope reply is made up.** No live MONDO name without a scope turned up in about 60 tried. The case removes the exact list from the live reply for NSCLC, and `provenance.json` says so. The reply then says "OLS does not say what kind of name it is for".
- **Narrower and related names are named too** when another disease opens. The ticket asked for that only for broader ones.
- **Letter case:** a name matches in any letter case, accented letters included. Before, only A to Z.
- **Other files outside the list:** `ols/raw.rs`, `ols/mod.rs`, the structure test's list of types, `sdlc/planning/slices/disease.md`, and the OLS source page with its text in `site/src/data/source-cautions.md`, `crates/biomcp-types/src/query/disease/search.rs`, the two same-question files in `tests/`, and one sentence in `docs/development.md`. The `get disease` page is generated from the command's help. It says "exact MONDO name", which is still right, so it didn't change.
- **The Orphanet pages for Down syndrome are made up,** like the others in `disease/prevalence-one-disorder`; its README says so.
- **No reply schema changes.**

### The nightly check

`disease.get.aml` is off the allow list, which is now empty. Two names moved to groups of their own, as HNPCC did in 1668, with the PM's approval of December 24, 2026. Each group says why, and each name is held to the record MONDO gives it:

- "acute myeloid leukaemia" with MONDO:0015667, in `disease.get.aml-british`. MONDO doesn't give that spelling to MONDO:0018874.
- "trisomy 21" with MONDO:0700126, in `disease.get.trisomy-21`. It is that record's label.

### What was run

- **m5:4927:** every disease group of the nightly check, live, once, one question at a time: 27 groups and 94 questions, all agree, none on the allow list, none unsettled.

- **m5:4911:** the 62 disease cases and lint pass. With main's code, `disease/name-scope` and `disease/gene-validity-descendants` fail: the first opens nothing for "acute myeloid leukemia", and the second finds 0 rows where 17 are right.
- **m5:4913 and m5:4921,** live: the offered search, and prevalence for "acute myeloid leukemia", "acute myeloid leukaemia" and "trisomy 21". m5:4921 failed on one check in my case that read the wrong part of `next`; the reply was right.
- **m5:4907:** the structure tests pass, and the comparison above. The job itself failed on a lint rule and on offered commands my case had left short; both are fixed.
