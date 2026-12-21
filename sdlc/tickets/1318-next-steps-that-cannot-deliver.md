# 1318 — next-steps-that-cannot-deliver

Status: WITHDRAWN. superseded by 1282

Milestone: 10

Depends on: 1270

## Outcome

No reply offers a next step that cannot deliver: OncoKB steps without a key, `get disease "Huntington disease"`'s gene-validity call, `get cell-line HeLa`'s help step, `get article … pdf`'s failing save, a refused `--sort citations`, and ORCID or Semantic Scholar DOI steps that end `absent`.

## Why

Findings F25 and step 9 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- CIViC drug replies offer OncoKB lookups when no key is set (all surfaces).
- `get disease "Huntington disease"` says "use: search disease" and offers a gene-validity call; `get cell-line HeLa` suggests help where a search would serve.
- `get article 19282848 pdf` offers a save that fails as `not-pdf`; a search over 10,000 PMIDs offers `--sort citations`, which is refused (`search article --gene ERBB2 --source pubmed --source europepmc --source semantic-scholar --source pubtator`).
- `author papers semantic-scholar:5984202` and `author papers orcid:0000-0001-9999-9990` offer DOI steps; recheck after ticket 1270.

## Proof

- Proof: Outside-in cases on recorded replies that follow each offered step and get an answer, or show no step is offered.

## Starts from

- Starts from: the next-step builders for each route.

## Keeps

- Keeps: Steps that work.

## Defers

- Defers: nothing.

## Changes

- Changes: the named routes, matching cases.
