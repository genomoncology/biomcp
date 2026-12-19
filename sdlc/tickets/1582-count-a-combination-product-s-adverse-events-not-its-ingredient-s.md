# 1582 — Count a combination product's adverse events, not its ingredient's

Status: COMPLETE.
Landed: 1f893a8092842ad64f501e5429dd3e23174a2b65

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

## Report

### Reproduced causes (live)

- `Soliqua`: MyChem's `COCFEDIXXNGUNL-RFKWWTKHSA-N` (Insulin glargine) lists `"soliqua"` in `drugcentral.synonyms`, while `0024-5761` (`ndc.proprietaryname: "Soliqua 100/33"`, `ndc.nonproprietaryname: "insulin glargine and lixisenatide"`) was dropped by `mychem::name_records` before resolution. That expanded `Soliqua` to plain insulin glargine names (`Lantus`, `Toujeo`, etc.), giving ~260,018-260,041 FAERS reports (60 with `--reaction "optic ischaemic neuropathy"`) vs 3,688 reports (0 with that reaction) for `Soliqua` / `Soliqua 100/33` / `insulin glargine and lixisenatide`. The same structural cause also affected `Symbicort`, `Suboxone`, `Paxlovid`, `Entresto`, `Cobenfy`, `Advair`, and `Combivent`.
- Reverse check (single-ingredient searches): openFDA FAERS phrase-matches `patient.drug.openfda.generic_name`, so single-ingredient queries do count combination products containing that ingredient (e.g. `valsartan` counts 116,184 Entresto reports; `insulin glargine` counts 3,660 Soliqua reports). Totals are kept unchanged and single-ingredient FAERS `drug-name-search` notices now disclose `"counts combination products containing this ingredient"`.
- Unmatched reaction: `semaglutide` has 86,061 FAERS reports, 0 matching US `"optic ischemic neuropathy"` and 885 matching British MedDRA `"optic ischaemic neuropathy"`.

### Changes

- `crates/biomcp-adapters/src/mychem/{mod,name_hits,name_record,names}.rs`: retain product rows (`ndc`, `openfda`), record own names, and ChEMBL `"component of"` pairs on `NamePage` from the existing single MyChem phrase request.
- `crates/biomcp-query/src/drug/{ingredients.rs,resolver.rs,search_names.rs,name_gather.rs,resolve.rs,resolve/combination.rs}`: classify active-ingredient sets (`Single`, `Combination`, `MultipleSets`, `Unestablished`) before opening any single-ingredient record; combinations expand only to names for the same active-ingredient set and skip salt-base molecule lookups; product lines with multiple ingredient sets (e.g. `Robitussin`) and unestablished names stay typed only.
- `crates/biomcp-query/src/adverse_event/names.rs`: disclose combination ingredients, single-ingredient combination counting, and unestablished ingredient sets in `drug-name-search`.
- `crates/biomcp-types/src/adverse_event/query.rs`, `crates/biomcp-adapters/src/faers/{mod,search}.rs`, `crates/biomcp-query/src/adverse_event.rs`: when a FAERS `--reaction` search returns 0 reports, probe the drug without `--reaction`; if the drug has reports, add guidance explaining MedDRA British spelling (without guessing spellings) and a `configure` `next` command (`--aggregate reactions`).
- `crates/biomcp/tests/runner/faers_names/{mod->faers_names.rs,combinations.rs}`: outside-in CLI/MCP proof for Soliqua, Symbicort, Robitussin, unestablished names, single-ingredient disclosure, and unmatched reactions on drugs with and without reports.
- `tests/cases/adverse-event/faers-widened-names.yaml`: updated single-ingredient notice expectations (totals `282309` and `271006` unchanged).
- `tests/cases/drug/label-lookup-one-row-per-source.yaml` and removed `tests/replies/drug/label-lookup-one-row-per-source/`: `Janumet` now resolves its combination names in one MyChem read instead of timing out through `metformin`; switched the ticket 1436 timeout case to `apixaban` with `drug_name_lookup_seconds: 1` on `drug/label-widened-names`.
