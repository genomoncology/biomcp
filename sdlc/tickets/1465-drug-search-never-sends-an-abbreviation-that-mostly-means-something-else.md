# 1465 — Drug search never sends an abbreviation that mostly means something else

Status: COMPLETE.
Landed: 83034a6f9999da56ad89bb8aef5b750c26d7bf57

## Outcome

A drug search never sends a short capital abbreviation that PubMed or another source reads mostly as something else. `search article abacavir` does not search "ABC" (81,956 PubMed articles against 2,933 for abacavir); abbreviations that mostly mean their drug (APAP in labels, MTX, HCTZ, CPFX) keep working.

## Why

Review of tickets 1442 and 1451 (jobs m5:413, m5:414, blue:157): nine finished-lookup names are 3 or 4 capital letters; ABC, ASA, MPH and MFF return mostly other meanings, so the reply is complete for the wrong thing, the same class as 1450 and 1451 (Ian, 2026-12-08: a reply complete for the wrong thing is a bug). Pepaxto's article search sends "MFF" and returns 1,520 articles where its other names found 86.

## Starts from

- Starts from: 1451's common-word filter in `common_words.rs` and where it applies; the reviewer's list of the nine abbreviations with their PubMed totals in the 1451 review verdict; which sources each search sends names to (PubMed, Europe PMC, trials, labels).

## Keeps

- Keeps: the typed name and the record's main and official names always sent; every deadline and source pace; replies for drugs whose names hold no such abbreviation.

## Proof

- Proof: a saved-reply case for abacavir whose article query no longer carries "ABC" (fails on main); a table of the nine abbreviations with source totals for each and the rule's decision; live totals for abacavir, aspirin, acetaminophen, methotrexate and four unaffected drugs on main and tip; the fast check.

## Findings (2026-12-10)

### Rule

- A source-stated name of two to four capital letters and nothing else is searched only when PubMed measured it mostly naming the drug: more than half of the PubMed articles holding it also name the drug, and the record states that drug's name. Every other such name is left out of every widened search, with the reason "abbreviation mostly of other things" or "unmeasured abbreviation" in the notice (`crates/biomcp-query/src/drug/abbreviations.rs`, applied in `name_fit::capped` beside 1451's common-word filter, so finished lookups and fallbacks match). The typed name and the record's own main and official names are always searched.
- Measured, not hand-picked, but the measurements are a checked-in table. No property of the letters separates the two kinds: each of the nine abbreviates one of its drug's names (ABC abacavir, ASA acetylsalicylic acid, MTX methotrexate, APAP N-acetyl-para-aminophenol), so ABC and MPH are as much the drug's own abbreviations as MTX and HCTZ. The split is a property of PubMed's corpus, so it is measured there. Measuring at search time would add two PubMed requests to every search of such a drug, trial, label and adverse-event searches included, and tie those searches to PubMed's pace and health; the counts change slowly, so the table holds them with their date and query, and the code applies the threshold. An abbreviation no one has measured is left out, which costs only the articles that use it and none of the drug's other names, never a reply counted for another meaning.
- Counts: PubMed E-utilities `esearch` totals of 2026-12-10, `"ABBR"[All Fields]` (alone) and `"ABBR"[All Fields] AND "DRUG"[All Fields]` (both). The table holds every abbreviation of two to four capital letters that a finished lookup stated for the 254 drug names of the 1442 and 1451 review sweeps (jobs m5:413, m5:414, blue:157): 21 names. The measured shares fall in two groups with a gap between 0.30 and 0.63, so the threshold of one half is not tuned to the rows. Two-letter "FF" (Trelegy Ellipta) and "TG" (Tabloid) were sent on main too and matched 29,341 and 109,462 articles; the rule covers them. "TAHOR", a five-letter capitalised brand of atorvastatin, is outside the rule, as are other capitalised brands such as GLEEVEC; it matches 8 articles.
- CCNU is lomustine's old code, but only 1,011 of the 3,745 articles holding it name lomustine; PubMed also matches it in author affiliations (Central China Normal University). It is left out; Gleostine's article search drops from 5,439 to 2,736.

### The nine abbreviations of the 1442 and 1451 reviews

| Name | Drug | PubMed alone | With drug | Share | Decision |
|---|---|---|---|---|---|
| ABC | abacavir | 81,956 | 546 | 0.01 | left out |
| ASA | aspirin | 47,392 | 4,837 | 0.10 | left out |
| MPH | methylphenidate | 13,241 | 2,139 | 0.16 | left out |
| MFF | melphalan flufenamide | 1,430 | 0 | 0.00 | left out |
| OMEP | omeprazole | 37 | 11 | 0.30 | left out |
| APAP | acetaminophen | 4,515 | 3,791 | 0.84 | kept |
| MTX | methotrexate | 17,765 | 15,577 | 0.88 | kept |
| HCTZ | hydrochlorothiazide | 1,312 | 1,290 | 0.98 | kept |
| CPFX | ciprofloxacin | 310 | 281 | 0.91 | kept |

The other twelve rows: kept BCNU (0.75), BTZ (0.63), NIVO (0.69), OFLX (0.89), OFX (0.82), TMZ (0.88), VPA (0.75); left out CCNU (0.27), CINU (0.00), DPA (0.01), FF (0.01), TG (0.01).

### Live totals, main and branch (`search article NAME --limit 1`, release builds of main at eab773395 and the branch, relay job 318 on the overflow host and blue:179, `scripts/name_probe.py`)

| Search | Main | Branch | Names left out on the branch |
|---|---|---|---|
| article abacavir | 84,363 | 2,953 | ABC |
| article Epzicom | 84,363 | 2,953 | ABC |
| article aspirin | 126,627 | 84,901 | ASA |
| trial aspirin | 4,928 | 3,009 | ASA |
| trial abacavir | 2,583 | 298 | ABC |
| article methylphenidate | 22,409 | 11,307 | MPH |
| article Pepaxto | 1,520 | 90 | MFF |
| article Tabloid | 109,462 | 8,342 | TG |
| article Trelegy Ellipta | 29,341 | 720 | FF |
| article Gleostine | 5,439 | 2,736 | CCNU, CINU |
| article Depakote | 33,750 | 27,285 | DPA (VPA kept) |
| article omeprazole | 13,451 | 13,425 | OMEP |
| article acetaminophen | 40,344 | 40,344 | none (APAP kept) |
| article Tylenol | 40,344 | 40,344 | none (APAP kept) |
| article methotrexate | 70,152 | 70,152 | none (MTX kept) |
| trial methotrexate | 2,881 | 2,881 | none (MTX kept) |
| article ciprofloxacin | 41,409 | 41,409 | none (CPFX kept) |
| article hydrochlorothiazide | 10,068 | 10,068 | none (HCTZ kept) |
| article Velcade, Opdivo, Temodar, ofloxacin | unchanged | unchanged | none (BTZ, NIVO, TMZ, OFLX, OFX kept) |
| article imatinib | 20,265 | 20,265 | none |
| article warfarin | 37,438 | 37,438 | Choice (1451) |
| article pembrolizumab | 15,567 | 15,567 | none |
| article metformin | 38,791 | 38,792 | none |
| trial imatinib | 874 | 874 | none |

- On the loaded overflow host the branch's acetaminophen, ofloxacin and metformin lookups ran out of time (partial); rerun on another host (blue:179), main and branch both finished with identical names and totals, listed above.

### Saved-reply proof

- Case `article/search/abbreviation-name` replays `search article abacavir` (complete, 2,953 articles, "ABC" left out with its reason) and `search article methotrexate` (complete, 70,153, "MTX" searched), recorded live on the branch (blue:179). Against main's build the abacavir step sends `"ABC"[All Fields]`, a request the replay does not hold, and fails with replay-miss (blue:179).
- `drug/label-lookup-reads-molecule-once` and `same-question/label-short-codes` searched "MFF" in their openFDA label queries; the requests without it were recorded live (blue:179) and the three superseded replies of each removed. Pepaxto still finds its one label set in both.
- The whole case suite on the branch with these replies (blue:179): 1,898 passed; the two cases above failed only on their old expectations, now updated, and `search/drug-names/budget`, a synthetic two-second command-budget case that names no abbreviation, failed on timing on the loaded host.
- The first fast check (m5:528) failed only this new case's methotrexate step, which asserted a list as one member of the names; the step now asserts "MTX" alone. Every other case passed (1,894), `search/drug-names/budget` included.