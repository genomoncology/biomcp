# 1651 — Measure whether dropping a leading c from a gene name ever gives another gene

Status: OPEN.

Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0.
Files: crates/biomcp-query/src/gene/name_rule.rs, tests/cases/same-question/gene-spelling.yaml, tests/cases/gene/leading-c-names.yaml, release/notes.md

## Outcome

Dropping a leading "c" from an unknown gene name never gives a different gene from the one the person meant. If it can, BioMCP stops doing it.

## Evidence

HGNC lists neither cMYC nor c-MYC, so `respelled` in `crates/biomcp-query/src/gene/name_rule.rs` tries the name once more without its hyphens and spaces, then without a leading "c", and the reply says which spelling matched. That gives MYC, which is right.

No source states this rule, and nobody has measured it on other names. It also drops a capital "C", which may be part of the name, and it runs before UniProt's synonyms are read. So it can answer first with another gene. No wrong answer has been seen yet.

## Expected

A name that belongs to another gene, or to none, is never answered as the gene left after the "c".

## Decisions

- Measure first. Take every human gene name in UniProt that starts with "c" or "C" and that HGNC doesn't list. Compare the gene UniProt gives with the gene this retry gives.
- If any differs, remove the leading-"c" retry, and let such a name go on to UniProt's synonyms.
- If none differs, keep the rule and record the counts.
- Dropping hyphens and spaces is outside this ticket.

## Keeps

The reply names every retry. MST-1 still finds MST1.

## Proof

- The counts, on this ticket: names tried, same gene, different gene, no gene.
- If one differs, a recorded case for that name fails today and passes after the fix, and the cMYC steps in `gene-spelling.yaml` expect the new answer.
