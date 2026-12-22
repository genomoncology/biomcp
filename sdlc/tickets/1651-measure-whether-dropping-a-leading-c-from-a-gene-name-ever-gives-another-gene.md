# 1651 — Measure whether dropping a leading c from a gene name ever gives another gene

Status: WITHDRAWN.

Reason: Set aside in [ideas](../ideas.md), December 22, 2026: no wrong answer seen.

Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0.
Files: crates/biomcp-query/src/gene/name_rule.rs, tests/cases/same-question/gene-spelling.yaml, tests/cases/gene/leading-c-names.yaml, release/notes.md

## Outcome

A gene name that UniProt lists for another gene is never answered as the gene left after dropping a leading "c". Names the retry gets right today, such as cMYC, still work.

## Evidence

HGNC lists neither cMYC nor c-MYC, so `respelled` in `crates/biomcp-query/src/gene/name_rule.rs` tries the name once more without its hyphens and spaces, then without a leading "c", and the reply says which spelling matched. That gives MYC, which is right.

No source states this rule, and nobody has measured it on other names. It also drops a capital "C", which may be part of the name, and it runs before UniProt's synonyms are read. So it can answer first with another gene. No wrong answer has been seen yet.

## Expected

UniProt's synonyms answer before the leading "c" is dropped.

## Decisions

- **Check UniProt's synonyms first.** The order becomes HGNC, then the name without hyphens and spaces, then UniProt's synonyms, then the name without its leading "c".
- **Keep the retry when UniProt has no answer.** Don't remove it in this ticket, whatever the counts show: [a 1.0.x release breaks nothing](../decisions/does-biomcp-keep-old-names-and-formats-working.md), and cMYC finds MYC today. Removal [waits for 1.1](../decisions/what-comes-in-1-1.md).
- If UniProt can't be reached, the retry still runs, and the reply is `partial` and says UniProt wasn't checked.
- Measure, for the 1.1 decision. Take every human gene name in UniProt that starts with "c" or "C" and that HGNC doesn't list. Compare the gene UniProt gives with the gene this retry gives.
- Dropping hyphens and spaces is outside this ticket.

## Keeps

The reply names every retry. MST-1 still finds MST1, and cMYC and c-MYC still find MYC.

## Proof

- The counts, on this ticket: names tried, same gene, different gene, no gene.
- A recorded case where UniProt lists the typed name for a different gene gives UniProt's gene. It fails today. If the counts find no such name, use a synthetic reply.
- The cMYC and c-MYC steps in `gene-spelling.yaml` still answer MYC.
