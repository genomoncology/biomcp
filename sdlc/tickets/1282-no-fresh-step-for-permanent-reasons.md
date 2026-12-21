# 1282 — no-fresh-step-for-permanent-reasons

Status: COMPLETE.
Landed: b154d691d576ca5ffa2b8cf1046ca224c008000f

Milestone: 10


## Outcome

No next step offers `--fresh` (or any retry) after a source reason that a retry cannot change, such as `not-found`, an out-of-scope refusal or a malformed request; `--fresh` stays for reasons a retry can change (timeouts, rate limits, unavailable, stale).

From 1318: No reply offers a next step that cannot deliver: OncoKB steps without a key, `get disease "Huntington disease"`'s gene-validity call, `get cell-line HeLa`'s help step, `get article … pdf`'s failing save, a refused `--sort citations`, and ORCID or Semantic Scholar DOI steps that end `absent`.

## Why

Finding F18's common rule and design step 9 of `sdlc/planning/source-design.md`; ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

From 1318: Findings F25 and step 9 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- F18: most of 14 sources' "nothing" or "not this one" replies offer a `--fresh` retry that cannot succeed (ClinVar, InterPro, Complex Portal, STRING, MyChem.info, GWAS Catalog, ClinPGx, iCite, WHO prequalification).
- `biomcp get phenotype HP:0000057` is `failed` `bad-reply` and its `--fresh` step repeats the failure (j50379).
- Build the rule once where next steps are assembled, keyed on the source reason, so the per-source tickets 1283 to 1288 only map reasons.
- (1318) CIViC drug replies offer OncoKB lookups when no key is set (all surfaces).
- (1318) `get disease "Huntington disease"` says "use: search disease" and offers a gene-validity call; `get cell-line HeLa` suggests help where a search would serve.
- (1318) `get article 19282848 pdf` offers a save that fails as `not-pdf`; a search over 10,000 PMIDs offers `--sort citations`, which is refused (`search article --gene ERBB2 --source pubmed --source europepmc --source semantic-scholar --source pubtator`).
- (1318) `author papers semantic-scholar:5984202` and `author papers orcid:0000-0001-9999-9990` offer DOI steps; recheck after ticket 1270 lands; if 1270 has not landed when this is built, merge main once it does before review.
- Merged from 1318 (coordinator, 2026-11-30): same files or pattern; each folded ticket's outcome, evidence and proof is carried here.

## Proof

- Proof: A case-runner check that fails when a reply offers `--fresh` beside a reason on the permanent list, run over every recorded case; cases for one permanent and one transient reason.
- Proof: (1318) Outside-in cases on recorded replies that follow each offered step and get an answer, or show no step is offered.

## Starts from

- Starts from: the next-step builders in `crates/biomcp-query/src/` and the reason enum in `crates/biomcp-types/src/`.; (1318) the next-step builders for each route.

## Keeps

- Keeps: `--fresh` for transient reasons.; (1318) Steps that work.

## Defers

- Defers: nothing.

## Changes

- Changes: next-step assembly, `crates/biomcp/tests/runner/`.; (1318) the named routes, matching cases.
