# 1575 — Find a trial's papers when the trial name is searched

Status: OPEN.

## Outcome

Searching articles for a trial's name finds that trial's papers, or says the name was not matched and what to try.

## Why

On dc7a0b3e9, 2026-12-18, `biomcp search article SERENA-4` answers `complete` with one paper, "On scrapie interference and artificial prions." PubMed's own reply is the same: esearch for `SERENA-4` gives count 1 (PMID 15488657) and `SERENA-4[tiab]` gives 0. `SERENA-4 camizestrant` gives 0. `--source europepmc --sort date` gives 24,784 hits, newest first, none about the trial on the first page; Europe PMC's own count for the unquoted text is also 24,784, and 481 for the quoted text. KEYNOTE-189, DESTINY-Breast04, CheckMate 067 and MARIPOSA-2 work well, so the fault is not every trial name.

## Starts from

- The article search path and its PubMed and Europe PMC query building. Find out first why PubMed misses the SERENA-4 papers, for example by trying `SERENA 4`, `SERENA AND 4` and `SERENA AND camizestrant`. The cause above is not yet known.

## Decisions

- PM decision 2026-12-18: fix by a general rule for hyphenated name-plus-number text, never a list of trials. Say in the reply which form was searched. Do not widen a search that already works.

## Keeps

- The four working names above keep their first results. Text the user quotes stays exact.

## Proof

- Recorded cases for SERENA-4 alone and with camizestrant, on PubMed and Europe PMC, and one working name unchanged.

## Defers

- Ranking changes for ordinary topic searches.
