# Drug names: own-name record against main, 2026-12-07

Ticket 1409 makes `get drug NAME` open the MyChem record that carries the asked name as its own name, ahead of records MyChem scores higher but that only match the name as a synonym, a product ingredient or a salt form. This record compares the branch with main over 380 drug names, live.

## How it was run

`python3 scripts/drug_name_compare.py FETCH_HEAD sdlc/records/1409/drug-names.txt` after `git fetch origin main` (main at a476a5837), in pm job j57502 on the final ranking code. The names are in `sdlc/records/1409/drug-names.txt` and every result line is in `sdlc/records/1409/drug-name-comparison.jsonl`. Two earlier runs (j57385, j57403) used a wider rule, described under "The rule that was narrowed".

## Why main opened the wrong record

For all four names in the ticket the own-name record was among MyChem's name matches on the first page, with a lower score than a salt or ester:

| Asked | Own-name record: rank, score | Record main opened: rank, score |
| --- | --- | --- |
| `hydrocortisone` | Hydrocortisone: 2nd, 28.28 | Hydrocortisone acetate: 1st, 28.33 |
| `prednisolone` | Prednisolone: 3rd, 29.81 | Prednisolone phosphate: 1st, 30.39 |
| `calcium` | Calcium (the element): 32nd, 22.43 | Calcium chloride: 4th, 23.13, the best-scored match |
| `zinc` | Zinc (the element): 41st, 21.03 | Zinc acetate: 9th, 22.18, the best-scored match |

MyChem has a record named for each element, so neither needed the "several substances share the name" reply.

## The rule

Among the drug records that match the name, the record whose own main name is the asked name goes first, whatever the scores; then the higher MyChem score; then an exact brand before a generic. MyChem pages are read (up to the existing 250-row cap) until an own-name record scores above the last row read, because an own-name record further down would beat any score. When the cap is reached with no such record, the best-scored match opens as on main, and the reply says none of the rows read carries the name as its own.

An own-name record also gives way to a higher-scored record of the same molecule, one whose InChIKey shares its first block and differs only in stereo or charge: a stereo form is not a salt or ester, and the score decides between them. This was added in review after the 2026-12-08 adversarial review (`sdlc/records/2026-12-08-adversarial-review-1-0.md`, B5) found `noradrenaline` opening a sparse racemic record named noradrenaline (SFLSHLFXELFNJZ-UHFFFAOYSA-N) on this branch, where main and `norepinephrine` open L-norepinephrine (SFLSHLFXELFNJZ-QMMMGPOBSA-N). Noradrenaline was not in the 380 names. In pm job j57672 the review fix reran every name below whose record or reason changed, plus noradrenaline, norepinephrine, metformin hydrochloride, sodium and insulin, against the branch before the fix (d40e8b8c4): only noradrenaline changed, back to main's L-norepinephrine, and every other record and reason stayed the same. The case `tests/cases/same-question/drug-stereo-name.yaml` holds it.

The rule does not apply when the asked name is itself a salt or ester form of a shorter name, such as `metformin hydrochloride`: the name ends in a salt word and what is left is not just an ion. Such a name keeps main's order (score, then brand before generic, then own name on a tie) and main's reading. A mineral salt such as `calcium chloride` is not treated as a form of `calcium`.

## Names whose opened record changed

18 names open a different record for a ranking reason, all for the better. No name went from complete to partial; `dilevalol`, `tirzepatide` and `dextrose` went from partial to complete.

### The four ticket names: better

| Asked | main opened | this branch opens |
| --- | --- | --- |
| `hydrocortisone` | Hydrocortisone acetate | Hydrocortisone |
| `prednisolone` | Prednisolone phosphate | Prednisolone |
| `calcium` | Calcium chloride | Calcium |
| `zinc` | Zinc acetate | Zinc |

### Other base names that opened a salt, an ester or another substance: better

| Asked | main opened | this branch opens |
| --- | --- | --- |
| `fluticasone` | Fluticasone propionate | Fluticasone |
| `beclomethasone` | Beclomethasone dipropionate | BECLOMETHASONE |
| `cortisone` | Hydrocortisone | Cortisone |
| `clobetasol` | Clobetasol propionate | Clobetasol |
| `medroxyprogesterone` | Medroxyprogesterone acetate | medroxyprogesterone |
| `megestrol` | Megestrol acetate | Megestrol |
| `magnesium` | Magnesium sulfate | MAGNESIUM |
| `potassium` | Monopotassium phosphate | POTASSIUM |
| `aluminum` | Aluminum chloride | Aluminium |
| `alcohol` | Isopropyl alcohol | Ethanol |
| `vitamin d` | Ergocalciferol | Vitamin D |

`cortisone` opened hydrocortisone on main, and `alcohol` opened isopropyl alcohol. `vitamin d` now opens MyChem's record for vitamin D as a class in place of ergocalciferol (vitamin D2); that record is smaller, but it is the one the name means.

### Ties main left open or settled for the salt: better

| Asked | main opened | this branch opens |
| --- | --- | --- |
| `dilevalol` | DILEVALOL HYDROCHLORIDE | DILEVALOL |
| `tirzepatide` | None | TIRZEPATIDE |
| `dextrose` | Dextrose, unspecified form | DEXTROSE |

### Differences that are not ranking

`trastuzumab`, `rituximab`, `adalimumab`, `infliximab`, `etanercept` differ only because MyChem failed for them on both sides and the ChEMBL fallback answered on one side and not the other; `epoetin alfa` is complete here and partial on main for the same reason. These antibody names fail the same way on main and are a separate problem.

## Unchanged, with a new reason

`sodium`, `glucose` and `insulin` have no own-name record in the first 250 MyChem rows. They open the same record as on main (sodium acetate, beta-D-glucose, insulin human) and stay complete, and the reply now says so: "None of the first 250 of 8997 MyChem matches carries this name as its own. This record scored highest (20.79124) of those that carry it as a synonym or a salt form; later matches were not examined." The other matches stay listed as next reads.

## The rule that was narrowed

The first version applied own-name-first to every name. It also changed 61 salt and ester names, which opened the thin salt record in place of the base record that holds the DrugBank and product rows, and 3 brands whose labelled ingredient is a salt name (Glucophage, Coumadin, Zofran). For a reader those names mean the base drug, so the rule was narrowed as above. In the final run every one of the 64 opens the same record as main:

`metformin hydrochloride`, `morphine sulfate`, `sertraline hydrochloride`, `amlodipine besylate`, `atorvastatin calcium`, `rosuvastatin calcium`, `metoprolol succinate`, `metoprolol tartrate`, `diclofenac sodium`, `diclofenac potassium`, `naproxen sodium`, `warfarin sodium`, `levothyroxine sodium`, `clopidogrel bisulfate`, `omeprazole magnesium`, `esomeprazole magnesium`, `pantoprazole sodium`, `lidocaine hydrochloride`, `diphenhydramine hydrochloride`, `tramadol hydrochloride`, `oxycodone hydrochloride`, `fentanyl citrate`, `sildenafil citrate`, `tamoxifen citrate`, `erlotinib hydrochloride`, `imatinib mesylate`, `sunitinib malate`, `lapatinib ditosylate`, `sorafenib tosylate`, `doxorubicin hydrochloride`, `irinotecan hydrochloride`, `gemcitabine hydrochloride`, `ondansetron hydrochloride`, `valproate sodium`, `divalproex sodium`, `penicillin g potassium`, `ampicillin sodium`, `ciprofloxacin hydrochloride`, `doxycycline hyclate`, `propranolol hydrochloride`, `ketamine hydrochloride`, `methylphenidate hydrochloride`, `bupropion hydrochloride`, `fluoxetine hydrochloride`, `quetiapine fumarate`, `codeine phosphate`, `hydrocortisone sodium succinate`, `prednisolone sodium phosphate`, `methylprednisolone acetate`, `methylprednisolone sodium succinate`, `fludrocortisone acetate`, `norethindrone acetate`, `ranitidine hydrochloride`, `methotrexate sodium`, `vincristine sulfate`, `etoposide phosphate`, `leucovorin calcium`, `dopamine hydrochloride`, `atropine sulfate`, `albuterol sulfate`, `losartan potassium`.

Recognising two of them as salt forms needed two words added to the salt word list: `bisulfate` (clopidogrel bisulfate) and `ditosylate` (lapatinib ditosylate).

## Cost

6 of 380 names read more MyChem rows than on main: `Tylenol` 50 to 58, `magnesium` 50 to 100, `potassium` 50 to 150, `sodium` 50 to 250, `glucose` 50 to 250, `insulin` 50 to 250. Every other name reads the same rows.

## Not caused by this change

Antibody names (trastuzumab, nivolumab, Herceptin, Opdivo and others) are partial or failed on main and on the branch alike, with the MyChem source failed. `STI571` is absent, `BMS-936558` fails, and `RG7204` and `JNJ-54767414` are refused as usage errors on both sides.
