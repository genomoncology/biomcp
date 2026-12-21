# 1405 — same-question-same-answer

Status: COMPLETE.
Landed: 263e11b3d644580d6d7d8870b52c573b65afc939

Milestone: 10

## Outcome

For every command, asking the same question in different ways gives the same answer, and the release checks fail if it doesn't. Ways to vary a question:

- brand name vs. generic name;
- gene symbol vs. alias or HGNC ID;
- variant written as an rsID vs. HGVS vs. protein change;
- disease name vs. synonym vs. ontology ID;
- different label search wordings, including an abbreviation vs. the spelled-out term;
- letter case and spacing;
- trial or article ID styles;
- the CLI vs. MCP.

"The same answer" means the same records and the same verdict: found, absent, failed or refused. The wording and order of the reply may differ.

Every disagreement is either fixed in BioMCP or written down as a real source difference, with the reason shown in the reply.

## Why

On 2026-12-04 the persona recheck found two bugs that about 1,800 test cases had missed: label history answering differently depending on the wording, and drug-name widening that trusted junk synonyms (1403, 1404). Both are cases of the same question getting different answers. Our tests mostly ask each question one way, so they can't see this kind of bug. Ian, 2026-12-04: "what do we got to do to make sure BioMCP doesn't have any bugs?"

## Proof

- Proof: a test-case group (`same-question`) that runs offline from saved source replies, with each case listing two or more ways to ask and the answer they must share. It runs in `make handoff-check`. Sweep every command and its main lookups first, live where saved replies don't exist yet. Turn each finding into a saved case before fixing it.

## Starts from

- Starts from:
  - the test-case runner and its replay fixtures in `crates/biomcp/tests/cases`;
  - the name and ID resolvers (drug `name_fit.rs`, gene aliases, variant normalize, disease lookup);
  - the 1403 and 1404 cases, which are the first two members of this group.

## Keeps

- Keeps: the reply byte ceilings, honest notices for real source differences, and the existing 1,809 cases.

## Defers

- Defers: persona runs. Ian decides on a broader Sol pass separately.

## Changes

- Changes: test cases and fixtures, the resolver code where a finding needs a fix, and the Makefile only if the new group needs a target.
