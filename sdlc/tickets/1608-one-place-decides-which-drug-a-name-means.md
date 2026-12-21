# 1608 — One place decides which drug a name means

> **Paused until after 1.0** (Ian, 2026-12-20: "I'm fine with that decision around the design. Go ahead and pause that ticket."). 1.0 ships with today's drug-name handling. The recorded answers landed separately as ticket 1616. The first rewrite step is on this ticket's branch at `d5e08d5e2`.
>
> **Try a local drug-name table before this design.** A trial on 2026-12-20 ran the 694 typed names of the 1,058 rows through a table built from FDA's UNII names and substance records, FDA's NDC product list and RxNorm's prescribable subset. It gave one answer for 656, several for 6 and none for 32. Where the expected drug could be checked, 415 of 451 rows agreed, 20 were missing and 16 differed. Combination packs, discontinued US products and new code names were missing. Product lists must come before FDA's substance names, which give Ziac and Lotensin HCT one ingredient. The useful data is about 9 MB compressed. openFDA's data is CC0 unless marked otherwise, and the prescribable RxNorm subset needs no licence; full RxNorm does, and is not used.

Status: OPEN.

## Outcome

One place decides which drug a typed name means. Every drug command and source asks it and gets the same answer, with the reason. A source adapter only says which names it was given and which of its records matched.

## Why

Ian, 2026-12-19: "look for opportunities for consolidation of tickets. So anything that are touching the same areas should be consolidated and turned into a refactor and a re-architecture, as well as fixing the issues."

Measured on 2026-12-19 in `crates/biomcp-query/src/drug`: name handling is about 7,500 lines without tests, in 25 files (`aliases/`, `resolve/`, `name_pages/`, `alias_lookup.rs`, `search_names.rs`, `resolver.rs`, `common_words.rs`, `name_fit.rs`, `name_gather.rs`, `widen.rs`, `abbreviations.rs`, `ingredients.rs`). 60 landings touched those files in 30 days. Many fixed one symptom each: salts (1409), tied names (1407), combinations (1636d7937, ebaa7bb5a, 982e4be62), brand against generic (1387, 9b7ff0dd3), short codes and common words (0e5eed951, ea615751c, d38ffca03), load (1431), and names refused as usage errors (1426). 1420 set out to make one resolver and did not remove the paths around it.

The last week added more of the same: Drugs@FDA names missing from its product list (1601), EMA names answered without waiting for MyChem (1597), and letters that only mention a drug (1604). Each solved "is this record about the drug asked for?" in its own adapter.

## Decisions

- Step 1, before any design or code: one table of name in, drug out. Go through the 60 landings and the existing drug cases and collect every real name they fixed, with the source asked, the right drug or the right refusal, and the ticket it came from. It runs as one test against today's code first. A row today's code gets wrong is marked as such, not dropped.
- Step 2, the design. Write the design in `sdlc/designs/` and hand it to the PM before changing code. It names the one type that carries a resolved name (typed text, names to send, how each was found, what was left out and why), the order of evidence, and what each adapter must report back.
- The design lists the files and functions it deletes. The ticket is not done while an old path remains beside the new one.
- Behaviour comes from the existing cases. Any reply that changes is listed with the old and new reply and the reason.
- Land it in slices. Each slice leaves main working, passes the whole table and deletes the old code it replaces.
- The code lands before 1.0 (Ian, 2026-12-19: "Do it now. No loose ends"). Start each step as soon as the one before it is accepted.
- No loose ends: no old path, wrapper, unused helper or "later" note stays behind. A row of the table that is wrong today is right when this closes, or the PM records why the refusal is correct. Anything found outside this ticket's scope goes to the PM by name, not into a comment.

## Keeps

- Every drug case and its recorded replies, including those from the tickets named above.
- The time limits and request counts per command; a lookup makes no more requests than today.
- Public commands, arguments and reply schemas.

## Proof

- The table from step 1 passes in full, including the rows marked wrong today. All drug cases pass, with the list of changed replies reviewed.
- The drug questions from the 48-question set, run once each on the finished build and compared with the recorded answers.
- Non-test lines and files for name handling before and after, and requests per lookup for twenty names before and after.

## Defers

- Label documents (openFDA, DailyMed, EMA and Drugs@FDA label history): about 7,600 lines in 34 files, and a likely second consolidation. Decide after this one.
