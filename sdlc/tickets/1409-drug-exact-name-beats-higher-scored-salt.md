# 1409 — drug-exact-name-beats-higher-scored-salt

Status: COMPLETE.
Landed: 4b24594ce58b2183c5dab861ca026edbc336b9ca

Milestone: 10

## Outcome

Asking for a drug by its exact name opens the record that carries that name as its own, even when MyChem scores a salt or ester of it higher:

- `get drug hydrocortisone` opens hydrocortisone, not hydrocortisone acetate;
- `get drug prednisolone` opens prednisolone, not prednisolone phosphate;
- `get drug calcium` and `get drug zinc` no longer open calcium chloride and zinc acetate. If MyChem has a record named for the element it opens; if not, the reply says several substances share the name and lists them, and does not pick one silently.

The other form stays offered as an alternative. A name that only a salt record carries (`clomacran phosphate`, `dilevalol hydrochloride`) still opens that salt.

## Why

The 1407 review (2026-12-07) compared 254 drug names live and found these four on main and on the 1407 branch. 1407 settles equal scores only; here the scores differ, so the salt wins. A clinician asking for hydrocortisone gets a different substance's card, which is the same-question kind of bug 1405 set out to stop, on very common drugs.

## Proof

- Proof: `same-question` cases from saved MyChem replies for the four names above, failing before the change. A live comparison of at least the reviewer's 254 names against main where every name whose opened record changes is listed in the ticket branch's record and changes for the better. `make handoff-check` passes and `scripts/weekly_reach_census.py --source mychem` keeps every class at its floor.

## Starts from

- Starts from: the 1407 branch (`ticket/1407-drug-name-tie-prefers-exact-name`, b4b909bc3), which adds `NameHit::named()` in `crates/biomcp-adapters/src/mychem/name_hits.rs` and the ranking in `crates/biomcp-query/src/drug/name_pages/mychem.rs` (score, then brand before generic, then own name). Check first why the own-name record scores lower or is missing from the name matches for each of the four.

## Keeps

- Keeps: brand names still open their single substance (Keytruda, Gleevec), salt names still open their salt, the real-tie case `tests/cases/drug/mychem-tied-identity.yaml`, 1404's refusal to trust short codes and junk synonyms, and the reply byte ceilings.

## Defers

- Defers: nothing.

## Changes

- Changes: the MyChem name ranking and its reason text, new same-question cases with saved replies, the sweep list and one line in `sdlc/features.md`.
