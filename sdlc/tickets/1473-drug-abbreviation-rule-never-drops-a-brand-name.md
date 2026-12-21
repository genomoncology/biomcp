# 1473 — Drug abbreviation rule never drops a brand name

Status: COMPLETE.
Landed: e207bbfb63276af3e0ac8685164da3f95ff3ce03

## Outcome

The drug abbreviation rule from ticket 1465 never mistakes a brand name for an abbreviation, catches mixed-case abbreviations such as "CsA", and has unit tests for its unmeasured and wrong-drug branches.

## Why

Review of 1465 (accepted at c5cb70f61): all-caps four-letter brand names such as "ZIAC" are dropped and labelled "unmeasured abbreviation", though a source marks them as brands; mixed-case abbreviations escape the rule; two branches have no unit test. A possible improvement the reviewer measured: sending short abbreviations as `[tiab]` would keep CCNU (0.60 in titles and abstracts) without author-address noise.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/abbreviations.rs` and its table; how each source marks a name's kind (brand, synonym, code); the 1465 review verdict.

## Keeps

- Keeps: the typed, main and official names always sent; the measured table and its 50% cut-off; every drug the 1465 table already decides.

## Proof

- Proof: a case where a drug with an all-caps brand keeps the brand (fails on main); unit tests for the unmeasured and wrong-drug branches; if `[tiab]` is adopted, the table re-measured the same way; the fast check.

## Findings (2026-12-11)

### What the rule can see

- A name's kind (brand, synonym, code) does not reach the rule. The adapters read every source's names into one list on the drug card, so `abbreviations.rs` sees only the letters. Spelling is no stand-in: ChEMBL states lomustine's code as "Ccnu" as well as "CCNU", so a rule that read title case as a brand would have sent CCNU, which 1465 measured mostly naming other things. Carrying the kind through BioData's card is left to 1452 (PM, 2026-12-11).
- No recorded or probed drug sends an all-caps short brand to the rule. Of the 4,138 ChEMBL molecules in MyChem with a trade name, none states a trade name of two to four letters with a capital after the first; MyChem holds no openFDA brand names; an openFDA label's first brand is its own name and always searched.
- Short brands split like abbreviations when measured, and in word case they were sent on main: "Soma" (carisoprodol) 90 of 18,579 PubMed articles name the drug, "Ella" (ulipristal acetate) 18 of 2,365, "Tobi" 82 of 641, while "Onfi" (clobazam) 14 of 15 and "Axid" (nizatidine) 10 of 14 mostly name theirs. Keeping a brand because it is a brand would reopen 1465's bug, so the PM chose to measure every short name instead (question 1212).

### Rule

- Any source-stated name of two to four ASCII letters, in any case, is searched only when PubMed measured it mostly naming the drug, as 1465 measured capital ones. The typed name and the record's own main and official names are always searched. PubMed ignores case, so a row decides every spelling of its letters ("Ccnu" by the CCNU row).
- The reasons no longer call every such name an abbreviation: "short name mostly of other things" and "unmeasured short name". A brand such as "ZIAC" that no one measured is left out as an unmeasured short name.
- `[tiab]` not adopted: it changes the PubMed query builder, outside this ticket's file; CCNU stays left out.

### Table rows added (PubMed E-utilities `esearch`, 2026-12-11, `"NAME"[All Fields]` alone and `AND "DRUG"[All Fields]`, as 1465)

76 rows: every other name of two to four letters the recorded MyChem replies state (synthetic test records left out), plus the names stated for cyclosporine, gemcitabine, ulipristal acetate, carisoprodol, tobramycin, nizatidine and clobazam. The 1465 rows are unchanged.

- Kept (share above one half): CyA 0.53 (cyclosporine), dFdC 0.86, TDXd 0.90, Axid 0.71, Onfi 0.93, ABPC 0.64, AZT 0.69, ZDV 0.84, Ibu 0.58, agua 0.55 (water), Jext 0.75, Jod 0.73 (iodine). AZT, ZDV and ABPC were left out on main as unmeasured capitals; they are now searched.
- Left out, among them: CsA 0.35, KCl 0.15, NACl 0.27, HOAc 0.22, Hc 0.02, Soma 0.00, Rela 0.00, Ella 0.01, Tobi 0.13, Ziac 0.43, Zide 0.01, Arg 0.21, Gly 0.15, NAC 0.26, DOPA 0.39, FMN 0.45, Oxis 0.46, and CEZ and Eryc at exactly 0.50 (the rule keeps only more than half). The full list with counts is in `crates/biomcp-query/src/drug/abbreviations.rs`.
- 1465 found a gap between 0.30 and 0.63 in its 21 rows; the new rows fill it (CyA 0.53, FMN 0.45, Oxis 0.46, Ziac 0.43), so the one-half threshold is the rule's choice, not a gap in the data.

### Replies that change, from the recorded cases

| Search | Before | Branch | Names left out on the branch |
|---|---|---|---|
| article cyclosporine | sent CsA | 65,424 | CsA (CyA kept) |
| article carisoprodol | sent Soma, Rela | 497 | Soma, Rela |
| article --drug hydrocortisone, adrenal insufficiency | 5,985 (2026-12-10) | 5,971 | Hc |
| drug potassium chloride, recalls | 70 (2026-12-08) | 56 | KCl |

The before totals of the last two are older recordings, so part of each difference may be the sources' own change.

### Proof

- Unit tests in `crates/biomcp-query/src/drug/abbreviations_tests.rs` cover the unmeasured branch ("ZIAC", "Ziac" and "ziac" for bisoprolol and hydrochlorothiazide), the other-drug branch ("MTX" on a record without methotrexate, "DPA" on penicillamine), a row deciding every spelling ("Ccnu", "mtx", "NaCl"), short brands ("Soma", "Onfi") and a check that every row is a name the rule reads; listed as an inside test in architecture 10.4.
- Saved-reply cases, recorded live on 2026-12-11 (m5:648): `article/search/abbreviation-name` gains cyclosporine and carisoprodol steps; `same-question/drug-recall-mineral-salt` and `same-question/article-drug-syntax` re-recorded whole. All four affected cases pass on the branch (m5:652).
- With the branch's replies and main's rule (m5:652), `drug-recall-mineral-salt` fails with replay-miss because main sends "KCl", and `article-drug-syntax` fails with replay-miss because main sends "Hc"; `abbreviation-name` fails on main too, first at its abacavir step's renamed reason.
- `make site-build` passed with the edited openFDA caution (m5:648).
- The synthetic case `search/drug-names/official` used two-letter trade names (Ab, Bc, Cd) as the short names the official names must outrank under the name cap; the rule now leaves those out before the cap (fast check m5:656), so the synthetic replies name them Abaxo, Becol and Cidra, still shorter than the official names.