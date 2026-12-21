# 1608 — One place decides which drug a name means

Status: WITHDRAWN.

Reason: Paused; moved to sdlc/ideas until its initiative is shaped
Initiative: drug-names
Files: crates/biomcp-query/src/drug/identity.rs, crates/biomcp-query/src/drug/resolver.rs, crates/biomcp-query/src/drug/resolve.rs, crates/biomcp-query/src/drug/resolve/combination.rs, crates/biomcp-query/src/drug/resolve/named.rs, crates/biomcp-query/src/drug/resolve/products.rs, crates/biomcp-query/src/drug/aliases.rs, crates/biomcp-query/src/drug/aliases/named_get.rs, crates/biomcp-query/src/drug/aliases/search.rs, crates/biomcp-query/src/drug/aliases/chembl_key.rs, crates/biomcp-query/src/drug/aliases/label_fallback.rs, crates/biomcp-query/src/drug/alias_lookup.rs, crates/biomcp-query/src/drug/name_pages.rs, crates/biomcp-query/src/drug/name_pages/mychem.rs, crates/biomcp-query/src/drug/name_pages/native.rs, crates/biomcp-query/src/drug/name_pages/fallback.rs, crates/biomcp-query/src/drug/name_evidence.rs, crates/biomcp-query/src/drug/name_gather.rs, crates/biomcp-query/src/drug/name_fit.rs, crates/biomcp-query/src/drug/search_names.rs, crates/biomcp-query/src/drug/common_words.rs, crates/biomcp-query/src/drug/abbreviations.rs, crates/biomcp-query/src/drug/widen.rs, crates/biomcp-query/src/drug/ingredients.rs, crates/biomcp-query/src/drug/label_brand.rs, crates/biomcp-query/src/drug/label_choice.rs, crates/biomcp-query/src/drug/ema.rs, crates/biomcp-query/src/trial/drug_names.rs, crates/biomcp-query/src/pgx/names.rs, crates/biomcp-query/src/adverse_event/names.rs, crates/biomcp-query/src/article/drug_names.rs, crates/biomcp-adapters/src/mychem/mod.rs, crates/biomcp-adapters/src/drugsfda/rank.rs, crates/biomcp/tests/runner/drug_names.rs, crates/biomcp/tests/runner/drug_names.jsonl

**Paused.** Don't build it until its initiative is shaped and the local name table has been compared with the design.

## Outcome

One place decides which drug a typed name means. Every drug command and source asks it and gets the same answer, with the reason. A source adapter only says which names it was given and which of its records matched.

## Why

Ian, December 19, 2026: "look for opportunities for consolidation of tickets. So anything that are touching the same areas should be consolidated and turned into a refactor and a re-architecture, as well as fixing the issues."

Name handling is about 7,500 lines without tests, in 25 files, and 60 landings touched them in the 30 days before. Many fixed one symptom each: salts, tied names, combinations, brand against generic, short codes and common words. Each source's adapter answered "is this record about the drug asked for?" in its own way.

## Decisions

- The table of recorded answers comes first, and it exists: `crates/biomcp/tests/runner/drug_names.jsonl`, with rows that today's code gets wrong marked as such.
- The [design](../designs/1608-drug-names.md) lists the files and functions it deletes. The ticket isn't done while an old path remains beside the new one.
- Behaviour comes from the existing cases. Any reply that changes is listed with the old and new reply and the reason.
- Land it in slices. Each leaves main working, passes the whole table and deletes the code it replaces.
- A row that is wrong today is right when this closes, or the PM records why the refusal is correct.
- The first rewrite step is on this ticket's branch at `d5e08d5e2`.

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
