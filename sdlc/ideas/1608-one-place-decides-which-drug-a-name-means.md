# One place decides which drug a name means

Status: open.

Kind: idea
When: after 1.0.1, once [its initiative](../initiatives/drug-names.md) is shaped and the local name table has been compared with the design

## Outcome

One place decides which drug a typed name means. Every drug command and source asks it and gets the same answer, with the reason. A source adapter only says which names it was given and which of its records matched.

## Why

Ian, December 19, 2026: "look for opportunities for consolidation of tickets. So anything that are touching the same areas should be consolidated and turned into a refactor and a re-architecture, as well as fixing the issues."

Name handling is about 7,500 lines without tests, in 25 files, and 60 landings touched them in the 30 days before. Many fixed one symptom each: salts, tied names, combinations, brand against generic, short codes and common words. Each source's adapter answered "is this record about the drug asked for?" in its own way.

## Decisions

- The table of recorded answers comes first, and it exists: `crates/biomcp/tests/runner/drug_names.jsonl`, with rows that today's code gets wrong marked as such.
- The [design](../designs/1608-drug-names.md) lists the files and functions it deletes. The work isn't done while an old path remains beside the new one.
- Behaviour comes from the existing cases. Any reply that changes is listed with the old and new reply and the reason.
- Land it in slices. Each leaves main working, passes the whole table and deletes the code it replaces.
- A row that is wrong today is right when this closes, or the PM records why the refusal is correct.
- The first rewrite step is on branch `ticket/1608-one-place-decides-which-drug-a-name-means` at `d5e08d5e2`.

## Keeps

- Every drug case and its recorded replies.
- The time limits and request counts per command.
- Public commands, arguments and reply schemas.

## Proof

- The table passes in full, including the rows marked wrong today. All drug cases pass, with the list of changed replies reviewed.
- The drug questions from the 48-question set, run once each on the finished build and compared with the recorded answers.
- Lines and files for name handling, and requests per lookup for twenty names, before and after.

## Defers

Label documents (openFDA, DailyMed, EMA and Drugs@FDA label history): about 7,600 lines in 34 files. Decide after this one.
