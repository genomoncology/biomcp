# 1587 — Count a brand name's records the same as its generic's

Status: COMPLETE.
Landed: 17bd61979dfe002780767271b44b730c2f557222

## Outcome

Searching adverse events or trials by an ordinary brand name such as Tylenol, Advil or Ozempic counts the same records as its generic name, and combination products still count only themselves.

## Why

Ticket 1582 (982e4be62) broke this. The nightly live check passed on December 18 and failed on December 19 (m5:2623 at 576182672): 7 of 396 groups disagree. Reproduced on two builds:

| Search | dc7a0b3e9 adverse events / trials | 576182672 adverse events / trials |
|---|---|---|
| Ozempic | 111,489 / 838 | 70,863 / 106 |
| Tylenol | 1,005,351 / 2,869 | 519,181 / 2,164 |
| Advil | 569,704 / 1,196 | 267,333 / 1,133 |

Each reply now says "multiple products with different active ingredients; typed only" and still reports `complete`. Lipitor, Keytruda, Humira, Eliquis, Jardiance and Zoloft still expand.

## Starts from

- `by_brand` in `crates/biomcp-query/src/drug/ingredients.rs`, which returns `MultipleSets` whenever the rows matched for a brand hold more than one ingredient set. Confirm with the live MyChem rows why each of the three brands lands there; Ozempic has its own comment in that function and still fails.

## Decisions

- PM decision 2026-12-19: when a single-ingredient product is sold under the typed brand, expand to that ingredient's names. Sibling products with added ingredients (a "PM" or "Cold" version) do not block it, and their extra ingredients are never added.
- A route, salt or form word in a generic name is not a different ingredient.
- Keep typed only when the brand has no single-ingredient product and its products disagree, or when its single-ingredient products have different molecules. Robitussin is the existing case.
- A combination still expands only to names for the same ingredient set. Every 1582 result stays.
- Decide from source fields, with no list of brand names and no text guesses.

## Keeps

- 1582's counts for Soliqua, Symbicort, Suboxone, Paxlovid, Entresto, Cobenfy, Advair and Combivent, its notices, and its British spelling help.

## Proof

- Recorded cases through the command line and MCP for Tylenol, Advil and Ozempic, in adverse events and in trials, each equal to its generic, plus Robitussin and the 1582 combinations unchanged.
- Run the live same-question sweep on the branch, in a job. The seven groups agree and no other group newly fails. Do not add to the allow list.

## Defers

- Nothing.
