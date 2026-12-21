# 1451 — Drug search never sends a plain common word as a name

Status: COMPLETE.
Landed: 51a26f2435fb3b0a3e5afb007c54e10010e01d1b

## Outcome

A drug search never sends a name that is a plain common word. `search article warfarin` returns warfarin's articles, not every article containing the word "Choice", whether name expansion finishes or falls back. Finished lookups and fallbacks get the same filter.

## Why

Review of ticket 1450 (job m5:308): warfarin's resolved names include the plain word "Choice", which PubMed matches as written, so `search article warfarin` returns 489,816 articles marked complete, on main and after 1450. A reply complete for the wrong thing is a bug (Ian, 2026-12-08). 1450 kept salt words out of fallback names; this ticket covers common words in any resolved name.

## Starts from

- Starts from: where resolved names become source queries after 1450 (`crates/biomcp-query/src/drug/resolve/` and the per-search query builders); 1450's sweep of 1,159 ChEMBL names in `sdlc/tickets/1450-*.md`; which resolver source supplies "Choice" for warfarin. Reproduce through a job first.

## Keeps

- Keeps: every name-lookup deadline and source pace; replies for drugs whose names hold no common word (imatinib, Gleevec, pembrolizumab, trastuzumab, metformin, osimertinib unchanged); the one-row-per-source shape.

## Proof

- Proof: a saved-reply case for warfarin whose article query no longer carries "Choice" (fails on main); a sweep of the resolved names of the 73-brand probe table plus common generics showing no single common English word reaches a search source, with the filter's word source and size stated; live article totals for warfarin and five unaffected drugs on main and tip; the fast check; the docs check.

## Findings (2026-12-10)

### Reproduction on main (relay job 233 on the overflow builder, release build of main at e00c4581e, `scripts/name_probe.py`)

- `search article warfarin`: `complete`, 489,816 articles. Coumadin and Jantoven reply the same. The names come from MyChem's record PJVWKTKQMONHTI-UHFFFAOYSA-N, and "Choice" is ChEMBL's `TRADE_NAME` synonym for warfarin in MyChem's copy of ChEMBL (`chembl.molecule_synonyms`), sent to PubMed as `"Choice"[All Fields]`, which PubMed holds as a phrase and matches everywhere. The finished lookup and the ChEMBL fallback read the same synonym, so both sent it.

### Change

- A source-stated name that is one common English word is left out of every widened search, with the reason "common word" in the notice (`name_fit::common_word`, applied in `capped`, the one place finished lookups and fallbacks pick the names any source is sent). The typed name and the record's own main or official names stay, so typing a common word still searches it.
- Word source: size 10 of SCOWL 2020.12.07 (`english-words.10` and `american-words.10`), Kevin Atkinson's word lists, built from the 1000 most common English words of Moby Words II and frequency class 16 of Brian Kelk's UK English Wordlist, both public domain, under SCOWL's permissive notice, kept in `crates/biomcp-query/src/drug/common_words.rs` with that notice. 3,973 lowercase words of letters only. Size 10 holds "choice" but not aspirin, insulin, morphine, heroin, caffeine, nicotine, quinine, iodine, opium, lithium, cocaine, codeine or penicillin (SCOWL sizes 20 to 50).

### Sweep (relay jobs 233 for main and m5:386 for the branch at 610eadc2a, `search article NAME --limit 1`)

- 125 names: the 73 brands of `sdlc/records/1420/1433-combination-probe.md` and 52 common generics and brands (warfarin, Coumadin, Jantoven, imatinib, Gleevec, pembrolizumab, Keytruda, trastuzumab, Herceptin, metformin, Glucophage, osimertinib, Tagrisso, aspirin, insulin, morphine, caffeine, heroin, acetaminophen, Tylenol, potassium chloride, Pepaxto, Exkivity and more).
- Main sent a single common word for 3 of them (Choice, for warfarin, Coumadin and Jantoven). The branch sent 1,314 resolved names and none is a single common word.
- Every other reply searched the same names on main and the branch. Totals moved by 1 to 15 articles between the two runs, hours apart, as PubMed grew; five live lookups on main ran out of time or failed in that run (omeprazole, potassium chloride, acetaminophen, Janumet, Glyxambi) and finished on the branch's run.

| Name | Main | Branch |
|---|---|---|
| warfarin | 489,816 | 37,438 |
| Coumadin | 489,816 | 37,438 |
| imatinib | 20,263 | 20,265 |
| Gleevec | 20,263 | 20,265 |
| pembrolizumab | 15,564 | 15,567 |
| trastuzumab | 19,115 | 19,117 |
| metformin | 38,789 | 38,791 |
| osimertinib | 4,879 | 4,880 |

### Saved-reply proof

- Case `article/search/common-word-name` replays `search article warfarin` recorded live on the branch (relay job 253 on the overflow builder): `complete`, 37,438 articles, "Choice" left out and named with its reason. Main sends `"Choice"[All Fields]` among the names, a request this replay does not hold, so the case fails on main.

### Other cases the filter moved (fast check m5:394)

- `same-question/pgx-brand-names`: warfarin, Coumadin and Jantoven now send CPIC their names without "Choice"; the missing replies were recorded live (relay job 260 on the overflow builder, `scripts/fill_replays.py`), and every expected pair is unchanged.
- The FAERS runner test `adverse-event-search/alias-provider-cannot-take` used the synthetic brand "Brand&reg;", which decodes to the common word "Brand" and is now left out; it is now "Brandix&reg;", so the test still proves a marked brand is searched by its decoded name.

### Review fix: the word list's notices

- The list matches SCOWL 2020.12.07's `english-words.10` plus `american-words.10` word for word (3,973 words). Size 10 also takes inflections from SCOWL's inflection database, built with WordNet, and its 36 American spellings come from VarCon, whose notices (Kevin Atkinson, Benjamin Titze, and Ispell's Geoff Kuenning) ask to be kept in source and binary copies. `common_words.rs` now holds every notice of SCOWL's `Copyright` file that covers size 10 and the American spellings, without contact addresses, and `release/notices.py` adds that notice to each release's `THIRD-PARTY-NOTICES.txt`, as it does for the copied AlphaGenome messages, since the list ships inside the binary.
- Size 10 holds no medicine's name, but it does hold plain substances that openFDA lists as generic or ingredient names (water, air, lead, tin); a record's own main or official name keeps them, so the comments now say so.