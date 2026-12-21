# 1442 — Drug name lookup reads each MyChem record once

Status: COMPLETE.
Landed: bc45da921166d77491d8ec1b436935b280ea4634

## Outcome

A drug name lookup reads each MyChem record or query at most once, so a lookup that a single caller makes alone (Pepaxto is the known case) finishes inside the name-lookup window and is no longer partial for lack of time, without changing MyChem's pace or the window.

## Why

Ticket 1436 found that MyChem is paced at one read per second per server (BioThings' guidance for large queries) and a name lookup gets about 8 seconds, so a lookup needing more than about eight reads comes back partial even with no other load. Pepaxto's lookup makes 10 reads, two of them repeats of reads it already made. The pace follows the provider's guidance and stays; the window stays. Fewer reads is the fix within our control, and it also shortens every lookup under parallel load.

## Starts from

- Starts from: the 1436 findings in `sdlc/tickets/1436-*.md`; the drug name resolver under `crates/biomcp-query/src/drug/resolve/` and the MyChem calls it makes; how `search_names.rs` records each read. Record, for the 71-brand table in `sdlc/records/1420/`, how many MyChem reads each lookup makes on main and how many are repeats.

## Keeps

- Keeps: MyChem's one-read-per-second pace, the name-lookup deadline, every reply's facts and statuses for names that finish today, and the one-row-per-source reply shape from 1436.

## Proof

- Proof: the read counts before and after for the 71-brand table, recorded in this ticket file; a saved-reply case where Pepaxto alone is complete (or, if MyChem truly needs more than eight distinct reads, an honest partial with the read list, and the ticket says so); the fast check; the docs check.

## Findings (2026-12-10)

### Reproduction on main (relay jobs m5:319, m5:327, m5:339; release build of main with `scripts/name_probe.py`, `NAME_PROBE_READS=1`)

`search drug NAME --source openfda-label`, each command in its own empty home, counting every MyChem request from the command's own `--observe` log; once with the default settings and once with a 60-second lookup (`drug_name_lookup_seconds` 60, `command_timeout_seconds` 200) to count what each lookup needs.

- Pepaxto alone, default settings: `partial`, "name lookup ran out of time", 8 MyChem reads sent and 2 more answered from the reply cache. With 60 seconds: `complete` after 8 reads, none repeated.
- The 2 "repeats" 1436 counted are reads of the same address that the reply cache already answers: the fallback after the record read timed out asks ChEMBL's copy and the molecule's phrase read again, and both come from the cache in no time and spend no paced read. No lookup of the 139 names below sends any request twice. Repeats are not what makes Pepaxto partial.
- What does: Pepaxto needs 8 distinct reads, and the record step gets 6 of the lookup's 8 seconds, about six reads at MyChem's one a second. In order: the phrase read for Pepaxto (rows: melphalan flufenamide YQZNKYXGZSVEHI, its hydrochloride ZCMWSKHHXLCVHI, a row with no fields), get drug's name ranking for Pepaxto (only the empty row), ChEMBL's copy for Pepaxto (MELPHALAN FLUFENAMIDE HYDROCHLORIDE), the ranking for that name, the hydrochloride's record, then, because a salt record resolves to its molecule, the phrase read for MELPHALAN FLUFENAMIDE (the same two structures again), its ranking, and the molecule's record. The first read already said which molecule it was; six reads went to reaching it through its salt.

### Change

- When the rows of a phrase read are one molecule and its own salt or ester forms (every other structure's main names are salt forms of the molecule's main name, by the one salt word list), the resolver reads the molecule's record by its key, as it does for a name only one structure states (`resolver::salt_family`). The molecule's own record names answer, without the phrase rows' names, which is what the salt path gave. The base molecule's own phrase read (`based`) takes the same step. Only main names count, as in the salt rule. No deadline, pace or name rule changed.

### Read counts (relay jobs m5:339 main at d393e220e, m5:338 branch at 671491aee; same commands, same hour)

Every reply is the same on main and the branch, in both windows, but Pepaxto's (partial to complete) and Neosporin's at 8 seconds, which runs out of time on both and named a different unfinished read from one live run to the next. MyChem reads for the 139 commands: 400 on main, 351 on the branch. The slowest lookups now are Janumet and Neosporin (8 to 9 reads; both still run out of time at 8 seconds, as on main) and levothyroxine (5).

The 73 brands of `sdlc/records/1420/1433-combination-probe.md` (MyChem reads; "cached" are reply-cache answers):

| Name | Main, 8 s | Branch, 8 s | Main, 60 s | Branch, 60 s |
|---|---|---|---|---|
| Exforge HCT | 2 | 2 | 2 | 2 |
| Tribenzor | 2 | 2 | 2 | 2 |
| Trikafta | 2 | 2 | 2 | 2 |
| Symtuza | 2 | 2 | 2 | 2 |
| Biktarvy | 4 | 4 | 4 | 4 |
| Genvoya | 2 | 2 | 2 | 2 |
| Stribild | 4 | 4 | 4 | 4 |
| Triumeq | 2 | 2 | 2 | 2 |
| Atripla | 2 | 2 | 2 | 2 |
| Complera | 4 | 4 | 4 | 4 |
| Odefsey | 2 | 2 | 2 | 2 |
| Delstrigo | 4 | 4 | 4 | 4 |
| Symfi | 4 | 4 | 4 | 4 |
| Trelegy Ellipta | 2 | 2 | 2 | 2 |
| Breztri | 2 | 2 | 2 | 2 |
| Breztri Aerosphere | 1 | 1 | 1 | 1 |
| Caduet | 2 | 2 | 2 | 2 |
| Tarka | 2 | 2 | 2 | 2 |
| Lotrel | 2 | 2 | 2 | 2 |
| Benicar HCT | 2 | 2 | 2 | 2 |
| Diovan HCT | 2 | 2 | 2 | 2 |
| Micardis HCT | 2 | 2 | 2 | 2 |
| Twynsta | 2 | 2 | 2 | 2 |
| Exforge | 2 | 2 | 2 | 2 |
| Azor | 2 | 2 | 2 | 2 |
| Hyzaar | 2 | 2 | 2 | 2 |
| Avalide | 2 | 2 | 2 | 2 |
| Atacand HCT | 2 | 2 | 2 | 2 |
| Tekturna HCT | 2 | 2 | 2 | 2 |
| Amturnide | 2 | 2 | 2 | 2 |
| Soliqua | 2 | 2 | 2 | 2 |
| Xultophy | 2 | 2 | 2 | 2 |
| Ryzodeg | 2 | 2 | 2 | 2 |
| Janumet | 8, partial | 8, partial | 9, partial | 9, partial |
| Jentadueto | 4 | 4 | 4 | 4 |
| Glyxambi | 2 | 2 | 2 | 2 |
| Trijardy XR | 4 | 4 | 4 | 4 |
| Qternmet XR | 2 | 2 | 2 | 2 |
| Evotaz | 2 | 2 | 2 | 2 |
| Prezcobix | 2 | 2 | 2 | 2 |
| Kaletra | 2 | 2 | 2 | 2 |
| Epzicom | 2 | 2 | 2 | 2 |
| Trizivir | 2 | 2 | 2 | 2 |
| Descovy | 2 | 2 | 2 | 2 |
| Truvada | 4 | 4 | 4 | 4 |
| Cimduo | 4 | 4 | 4 | 4 |
| Dovato | 5 | 4 | 5 | 4 |
| Juluca | 4 | 4 | 4 | 4 |
| Cabenuva | 2 | 2 | 2 | 2 |
| Vytorin | 2 | 2 | 2 | 2 |
| Nexlizet | 2 | 2 | 2 | 2 |
| Duexis | 2 | 2 | 2 | 2 |
| Vimovo | 2 | 2 | 2 | 2 |
| Consensi | 2 | 2 | 2 | 2 |
| Prestalia | 2 | 2 | 2 | 2 |
| Byvalson | 2 | 2 | 2 | 2 |
| Entresto | 2 | 2 | 2 | 2 |
| Stalevo | 2 | 2 | 2 | 2 |
| Dutoprol | 2 | 2 | 2 | 2 |
| Lopressor HCT | 2 | 2 | 2 | 2 |
| Tenoretic | 2 | 2 | 2 | 2 |
| Ziac | 2 | 2 | 2 | 2 |
| Zestoretic | 2 | 2 | 2 | 2 |
| Lotensin HCT | 2 | 2 | 2 | 2 |
| Vaseretic | 2 | 2 | 2 | 2 |
| Maxzide | 2 | 2 | 2 | 2 |
| Aldactazide | 2 | 2 | 2 | 2 |
| Beyaz | 4 | 4 | 4 | 4 |
| Safyral | 4 | 4 | 4 | 4 |
| Suprep | 2 | 2 | 2 | 2 |
| Plenvu | 2 | 2 | 2 | 2 |
| Neosporin | 8, partial | 8, partial | 8 (+1 cached) | 8 (+1 cached) |
| Prepopik | 2 | 2 | 2 | 2 |

The five 1436 brands and common generics and brands:

| Name | Main, 8 s | Branch, 8 s | Main, 60 s | Branch, 60 s |
|---|---|---|---|---|
| Pepaxto | 8 (+2 cached), partial | 2 | 8 | 2 |
| Exkivity | 4 | 2 | 4 | 2 |
| Truseltiq | 4 | 2 | 4 | 2 |
| Aliqopa | 4 | 2 | 4 | 2 |
| Ukoniq | 4 | 2 | 4 | 2 |
| imatinib | 3 | 2 | 3 | 2 |
| Gleevec | 3 | 2 | 3 | 2 |
| imatinib mesylate | 3 | 2 | 3 | 2 |
| pembrolizumab | 3 | 3 | 3 | 3 |
| Keytruda | 4 | 4 | 4 | 4 |
| trastuzumab | 3 | 3 | 3 | 3 |
| Herceptin | 4 | 4 | 4 | 4 |
| metformin | 3 | 3 | 3 | 3 |
| metformin hydrochloride | 3 | 3 | 3 | 3 |
| Glucophage | 4 | 2 | 4 | 2 |
| osimertinib | 3 | 2 | 3 | 2 |
| Tagrisso | 3 | 2 | 3 | 2 |
| warfarin | 3 | 3 | 3 | 3 |
| Coumadin | 4 | 2 | 4 | 2 |
| clopidogrel | 3 | 2 | 3 | 2 |
| Plavix | 3 | 2 | 3 | 2 |
| atorvastatin | 3 | 3 | 3 | 3 |
| Lipitor | 3 | 2 | 3 | 2 |
| sertraline | 3 | 3 | 3 | 3 |
| Zoloft | 3 | 2 | 3 | 2 |
| estradiol | 3 | 3 | 3 | 3 |
| Estrace | 2 | 2 | 2 | 2 |
| hydrocortisone | 3 | 3 | 3 | 3 |
| Cortef | 3 | 3 | 3 | 3 |
| omeprazole | 3 | 3 | 3 | 3 |
| Prilosec | 3 | 2 | 3 | 2 |
| fluoxetine | 3 | 3 | 3 | 3 |
| Prozac | 3 | 2 | 3 | 2 |
| methotrexate | 3 | 3 | 3 | 3 |
| Trexall | 3 | 2 | 3 | 2 |
| hydroxychloroquine | 3 | 2 | 3 | 2 |
| Plaquenil | 3 | 2 | 3 | 2 |
| fludrocortisone | 3 | 2 | 3 | 2 |
| Florinef | 6 | 2 | 6 | 2 |
| mobocertinib | 3 | 2 | 3 | 2 |
| melphalan flufenamide | 3 | 2 | 3 | 2 |
| sotorasib | 2 | 2 | 2 | 2 |
| Lumakras | 2 | 2 | 2 | 2 |
| levothyroxine | 5 | 5 | 5 | 5 |
| Synthroid | 5 | 4 | 5 | 4 |
| amlodipine | 3 | 3 | 3 | 3 |
| Norvasc | 3 | 2 | 3 | 2 |
| losartan | 3 | 3 | 3 | 3 |
| potassium chloride | 3 | 3 | 3 | 3 |
| acetaminophen | 3 | 3 | 3 | 3 |
| Tylenol | 4 | 4 | 4 | 4 |
| ibuprofen | 3 | 3 | 3 | 3 |
| Advil | 3 | 2 | 3 | 2 |
| epinephrine | 3 | 3 | 3 | 3 |
| semaglutide | 3 | 3 | 3 | 3 |
| Ozempic | 3 | 3 | 3 | 3 |
| dabigatran etexilate | 3 | 2 | 3 | 2 |
| escitalopram | 3 | 2 | 3 | 2 |
| Lexapro | 3 | 2 | 3 | 2 |
| sildenafil | 3 | 3 | 3 | 3 |
| Viagra | 3 | 2 | 3 | 2 |
| doxycycline | 3 | 3 | 3 | 3 |
| ciprofloxacin | 3 | 3 | 3 | 3 |
| albuterol | 3 | 3 | 3 | 3 |
| montelukast | 3 | 2 | 3 | 2 |
| Singulair | 3 | 2 | 3 | 2 |

### Saved-reply proof

- Case `drug/label-lookup-reads-molecule-once` replays `search drug Pepaxto --source openfda-label` recorded live on the branch (relay job 200, overflow builder): `complete`, two MyChem reads (the phrase read and melphalan flufenamide's record), the molecule's names searched. Main's lookup asks for get drug's name ranking for Pepaxto, which this replay does not hold, so the case fails on main.
- Case `drug/label-lookup-one-row-per-source` (1436) relied on Pepaxto's lookup running out of time; it now replays Janumet, whose lookup still needs 8 to 9 MyChem reads and runs out of time alone (recorded on the branch, relay job 200), with the same claims: partial with the reason, each source once, MyChem skipped with `deadline-exceeded`.
- Case `article/search/salt-name-fallback` (1450) also relied on Pepaxto's lookup running out of time. Live, Pepaxto's article lookup now finishes (complete, 1,520 articles, relay job 231 on the overflow builder), and no other probe name reaches a ChEMBL salt-record fallback alone (Neosporin and Janumet finish their article lookups). The case keeps its recording and adds one reply written by hand: MyChem answers the read of melphalan flufenamide's record 503, so the lookup falls back to ChEMBL's salt record as before, and the notice says "The name lookup failed" in place of "ran out of time".

### For the PM

- Pepaxto's finished article lookup searches "MFF", a name MyChem's record states for melphalan flufenamide; PubMed reads it as an abbreviation of other things (mitochondrial fission factor among them), so the finished search counts 1,520 articles against 86 for the fallback names. It is one word in capitals, not a common English word, so ticket 1451's filter does not cover it; it may want its own ticket.