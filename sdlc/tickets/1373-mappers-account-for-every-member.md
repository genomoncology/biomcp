# 1373 — mappers-account-for-every-member

Status: COMPLETE.
Landed: 2d54787e70c70be031d7245fa208daff3bf02cf3

Milestone: 10

## Outcome

Each source mapper accounts for every native member it was asked to map. It returns the admitted members, the refused members and the source's literal unmapped values, and these survive filtering, joins and rendering to the final status. A refused required member makes the reply partial and is named; an ordinary optional-field omission stays a field-level problem; a representable native "NA" stays known. On these routes:

1. `get gene … expression` (HPA): a malformed tissue or subcellular entry is a refused row, not just a field problem.
2. `variant population` and `get variant … population` (gnomAD): a repeated population ID is a refused group.
3. `variant normalize --source mutalyzer` and `--source variantvalidator`: a malformed or identity-mismatched mapping row is refused and counted, and normalization isn't reported as cleanly resolved.
4. AlphaGenome scoring: a refused native track or gene position reaches the final status.
5. `get phenotype HP:… ancestors` (OLS), `author papers ORCID`, `article citation-evidence` (Semantic Scholar contexts), `get drug CHEMBL… targets --source opentargets` and `search grant` (RePORTER rows with an invalid project number): totals count refused members instead of only survivors.
6. `get article` (PubMed): an `ErratumFor` correction, and other unrecognized relation types, keep the raw relation and the linked ID instead of vanishing.
7. FDA HTML readers: a skipped index row in FDA safety communications, a changed quarter link in the safety-signals archive, and tables after the first matching one in withdrawn approvals and safety signals are counted as lost, not silently dropped.

## Why

Mechanism 2 of the [answer-correctness deep analysis](../records/2026-12-02-answer-correctness-deep-analysis.md), ranked second (11 scenarios for 25 units). **The analysis marks it as blocking 1.0.** Mappers drop requested rows as optional-field problems, so the reply says `complete` over fewer rows than the source sent. Treating every field problem as partial would bring back the CIViC false alarms, so the fix keeps the literal value and tests a clean absence beside each refusal. The analysis's evidence lines: `crates/biomcp-adapters/src/mapped/refusals.rs:1–47`, `crates/biomcp-adapters/src/pubmed/efetch.rs:228–257`, `crates/biomcp-query/src/variant/normalize.rs:36–49,74–85` and `crates/biomcp-query/src/variant/alphagenome_page.rs:14–20`.

## Proof

- Proof: regression witnesses on 56f25ca7e. The analysis ran these on the f7ac21c53 candidate against response-edited copies of checked-in recordings and traced the same code at 56f25ca7e; rerun each on 56f25ca7e:
  - `get gene CLDN18 expression` with one of two HPA tissue entries made malformed: `complete`, one row kept.
  - `variant normalize --source mutalyzer --hgvs 'NM_004333.4:c.1799T>A'` with an added malformed equivalent-description row: `complete`, 3 mappings.
  - `variant population CA123643 --detail` and `get variant CA123643 population` with the first native group duplicated: `complete`, a field problem only.
  - `variant normalize --source variantvalidator --build GRCh38 --hgvs 'NM_004333.4:c.1799T>A'` with `submitted_variant` changed to `other` in one row of `tests/replies/variant/normalization/variantvalidator/`: `complete`, 1 mapping of 2.
  - `get phenotype HP:0012469 ancestors` with the fourth `directAncestor` in `tests/replies/phenotype/ancestors` replaced by the number 42: `complete`, total 6 not 7.
  - `article citation-evidence 33123537 17611497` with the target edge's third context in `tests/replies/article/evidence/source` replaced by a number: `complete`, 5 contexts not 6.
  - PubMed, live: efetch of PMID 43035845 carries `ErratumFor` 40635220, which the article card drops.
- Proof: outside-in CLI and typed-MCP cases for each item, each paired with a clean case where an optional field is legitimately absent and status stays complete; CIViC "NA" cases still pass.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from: `crates/biomcp-adapters/src/hpa/map.rs:61–86,98–141`, `crates/biomcp-query/src/gene/sections/expression.rs:25–54`; `crates/biomcp-adapters/src/gnomad/variant/map.rs:12–36,46–65`, `crates/biomcp-query/src/variant/population_detail.rs:47–55,253–269`; `crates/biomcp-adapters/src/mutalyzer/normalization.rs:49–83`; `crates/biomcp-adapters/src/variantvalidator/raw.rs:46–66`, `variantvalidator/normalization.rs:24–29,42–52`, `crates/biomcp-query/src/variant/normalize.rs:36–49,74–85,157–163`; `crates/biomcp/tests/runner/alphagenome_tls.rs:325–373,383–391`; `crates/biomcp-adapters/src/ols/ancestors.rs:100–123`, `crates/biomcp-adapters/src/mapped.rs:113–134`; `crates/biomcp-adapters/src/orcid/works.rs:222–246`; `crates/biomcp-adapters/src/semantic_scholar/graph.rs:93–104`; `crates/biomcp-adapters/src/opentargets/map.rs:116`; `crates/biomcp-adapters/src/nih_reporter/search.rs:129–133,158–166,259–264`; `crates/biomcp-adapters/src/pubmed/efetch.rs:233–253`, `crates/biomcp-query/src/article/get.rs:237–249`; `crates/biomcp-adapters/src/fda_dsc/page.rs:41–69`, `fda_signals/archive.rs:32–50`, `fda_html.rs:13–38`, `fda_withdrawals.rs:76–95`, `fda_signals/table.rs:47–56`. Final status: `crates/biomcp/src/incomplete.rs:29–50,65–77`.

## Keeps

- Keeps: CIViC combination, negative-direction and "NA" handling from 1355 and 1359; field-level problems for optional fields; the existing refusal flag, reused.

## Defers

- Defers: WHO eEML heading and decision-type losses, which weren't replayed, until a recorded WHO reply shows one.

## Changes

- Changes: the common mapping, refusal and status owners, the adapters and queries named above, and their cases.
