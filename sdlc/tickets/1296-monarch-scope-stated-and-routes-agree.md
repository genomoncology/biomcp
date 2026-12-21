# 1296 — monarch-scope-stated-and-routes-agree

Status: COMPLETE.
Landed: c42fea09e39a0442fd58cd7845273ad0b2e26780

Milestone: 10

## Outcome

Monarch disease sections state that they include descendant diseases and negated phenotype rows, and the phenotype route states it reads direct links, so the two routes' different scopes are said in each reply and in help.

## Why

Findings F21 and F22 (Monarch) and step 5 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md). Whether descendants and negated rows should be the default is a clinical question left listed; this ticket states the scope and does not change it.

## Evidence

- `get disease ORPHA:79406 phenotypes --source monarch --section-limit 50` includes descendants; `get disease MONDO:0019064 phenotypes --source monarch --section-limit 4` includes negated rows; neither is stated. One parent shows 3,622 phenotypes, 2 direct; `get phenotype HP:0002197 diseases` reads direct links only.

## Proof

- Proof: Outside-in cases on recorded replies: the disease section and the phenotype route each state their scope.

## Starts from

- Starts from: the Monarch adapter and the disease and phenotype sections.

## Keeps

- Keeps: Current scope and defaults.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-adapters/src/monarch/`, disease and phenotype cases, help text.
