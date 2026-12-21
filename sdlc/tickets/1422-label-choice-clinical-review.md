# 1422 — label-choice-clinical-review

Status: COMPLETE.
Landed: 1eb4a3468c5bd603faaf21edf2495795dc5df130
Opened as: 2026-12-08. No clinical review: BioMCP proxies FDA label data, so label choice follows a stated factual rule (Ian, 2026-12-08: "My system doesn't make any clinical decisions. All it does is proxy stuff, so if there's something that's incorrect with how it's being proxied, fix the bug.").

Milestone: 10

## Outcome

When one name matches several FDA labels, BioMCP picks the first label by a written, factual rule from the data itself and says which rule picked it, and never presents one label as the drug's only label: the reply names how many labels match and offers the others. The rule, in order: a label whose own brand or generic name equals the asked name; the Reference Listed Drug for that name (FDA Orange Book designation) or, for biologics, the reference product (Purple Book); the most recent effective label. Ties that remain say `partial` with the candidates. No rule depends on clinical judgment (route preference, indication). Cases: adalimumab and Humira (one label for both), valproate, valproic acid and divalproex, minoxidil, bupropion and Wellbutrin, brand prefix matches (Sudafed, Lamisil), and the ingredient fallbacks (Coumadin, Zyban, Glucophage).

## Why

1414 made label replies honest but left the first pick to the old ranking. The 1415 sweep allow-lists the adalimumab, valproate and bupropion groups under this ticket.

## Proof

- Proof: the rule written in `sdlc/features.md` and the label help text; saved-reply cases for each listed name; the three allow-list entries removed because the sweep agrees; `make landing-gate` passes.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/label_choice.rs`, the 1414 cases, and the Orange Book and Purple Book data BioMCP can already reach or the openFDA fields that carry the same designation.
