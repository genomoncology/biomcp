# 1669 — A broader name is not offered as the disease's own

Status: OPEN.

Kind: bug.
Milestone: 1.0.2.
Worth: A, because a reader who types a common name for a disease is sent only to a narrower one, and nothing says so.
Reported by: the nightly live check, December 24, 2026, group disease.get.aml. The behaviour came with 1665 and is in no release.
Files: crates/biomcp-query/src/disease/named.rs, crates/biomcp-adapters/src/ols/named.rs, the disease name cases, release/notes.md, the `get disease` page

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
