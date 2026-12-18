# 1582 — Count a combination product's adverse events, not its ingredient's

Status: OPEN.

## Outcome

An adverse event search for a combination product counts that product, not every product sharing one ingredient.

## Why

On aa6b60a6f, `search adverse-event Soliqua` returns 260,041 reports and `--exact-term` returns 3,688. The wide search adds Lantus, Toujeo and other plain insulin glargine names, but Soliqua is insulin glargine with lixisenatide. With `--reaction "optic ischaemic neuropathy"` it returns 60 reports; `--exact-term` returns 0. A safety reader would report 60 cases for a product with none.

Separately, `search adverse-event semaglutide --reaction "optic ischemic neuropathy"` returns 0 with no help, because FAERS uses the British MedDRA spelling, "optic ischaemic neuropathy".

## Starts from

- The FAERS drug name expansion (notice kind `drug-name-search`).

## Decisions

- PM decision 2026-12-18: expand a name only to names for the same set of active ingredients. For a combination, never add a single ingredient's names. If the ingredient set cannot be established, search the name as typed and say so.
- Check the reverse too: a single-ingredient search should say whether combination products are counted.
- When a reaction finds nothing but the drug has reports, say that FAERS uses MedDRA terms in British spelling, and give a `next` command that lists this drug's reported reactions. Do not guess spellings (decision 2026-10-24, no text heuristics).

## Proof

- Cases for Soliqua, one other combination, a single-ingredient drug whose total must not change, and a reaction with no match.

## Defers

- A MedDRA dictionary.
