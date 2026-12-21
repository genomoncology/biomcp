# 1414 — label-section-checks-other-labels

Status: COMPLETE.
Landed: 3fbe77142195f4852b088a6392ee53e1a48de71c

Milestone: 10

## Outcome

`get drug minoxidil label --label-section boxed_warning` no longer says complete with no boxed warning: when the chosen label lacks the asked section and other labels under the same name carry it, the reply is `partial`, says how many do, and offers them. `get drug Wellbutrin label ...` and `get drug Glucophage label ...` find the brand labels (prefix match such as WELLBUTRIN XL) or fall back to the generic and say so; they are not `absent`. The label identity shows route and dosage form.

## Why

Finding B4 of `sdlc/records/2026-12-08-adversarial-review-1-0.md`: an agent asked whether minoxidil has a boxed warning answers no, though 26 of its labels carry one.

## Proof

- Proof: cases from saved openFDA replies for minoxidil, Wellbutrin and Glucophage, failing before the change; live runs.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/label_choice.rs:11-27` and the openFDA label adapter (one extra count query for the section).

## Keeps

- Keeps: the label chosen when it does carry the section, 1403 label history agreement, byte ceilings.

## Defers

- Defers: which label to prefer for multi-label generics (reference product against biosimilar, route): a clinical reviewer rules on that first.
- Defers: dosage form in the label identity. openFDA label records carry `openfda.route` but no structured dosage form (only free text in `spl_product_data_elements` and the title), so the identity shows route alone; a dosage form would need another source, such as the NDC directory.
- Defers: ketorolac, whose labels are named "ketorolac tromethamine", stays absent until 1420 builds the one salt and ester list; "tromethamine" goes on that list, not on today's 17-word list, so salt matching changes once, under 1420's same-question proof.

## Changes

- Changes: the label choice and openFDA label adapter, cases.
