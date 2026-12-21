# 1472 — FAERS suspect-role search advises a date window that works

Status: COMPLETE.
Landed: 329714d73a4175497bf49dd092ef2d323c032a33

## Outcome

An undated FAERS adverse-event search with `--drug-role suspect` either answers completely or tells the caller the smallest date range that will work (for example a quarter or a year, measured from the candidate count), never a one-day window when a much wider one would do.

## Why

Found in family A's work (ticket 1443 notes): openFDA cannot require the suspect role and the drug name on the same drug entry, so BioMCP checks each candidate report itself and refuses above 100 candidates (vemurafenib 12,042, pembrolizumab 108,984). The reply then suggests narrowing to a single day, though a quarter works for many drugs. Advice that sends an agent through hundreds of one-day searches is a wrong answer in practice.

## Starts from

- Starts from: the FAERS adapter's suspect-role check and its refusal message; openFDA's count endpoint (one count request by receive date can size the window); the 1443 ticket notes.

## Keeps

- Keeps: the 100-candidate check and its deadline; dated searches unchanged; the reply stays partial when it cannot finish.

## Proof

- Proof: saved-reply cases for vemurafenib and pembrolizumab whose advice names a window that, when used, completes (fails on main); the fast check.

## Developer notes

- An over-cap suspect search now advises the newest receipt-date window whose candidates all fit, not the newest single day. The window is measured from the candidates: the broad page holds the newest 100 candidates sorted by receipt date, so every day newer than the page's oldest day is whole, and the window runs from the oldest whole day to the newest. Only when every one of those 100 rows falls on one day does BioMCP send the one `count=receivedate` request, and it then walks back from the newest day that fits alone, skipping days that exceed the cap, until the next day would not fit. The notice names the window and its candidate count, and `next` sets `--received-from` and `--received-to` to it.
- The window is the newest, not the widest anywhere in the record: an undated search reads newest first, and the widest older window can be years old (for example before approval).
- Recorded results (2026-12-11): vemurafenib 12,042 candidates, window 2026-03-09 to 2026-09-30 (99 candidates, 94 suspect reports; main advised 2026-09-30 alone). Pembrolizumab 108,984 candidates, window 2026-09-30 alone (68 candidates, 63 suspect reports), because the day before had 53, so no wider newest window fits. Main advised the same day for pembrolizumab, so its case fails on main only on the notice naming the window. Brukinsa's existing cases now follow 2026-09-03 to 2026-09-30 (97 candidates, 86 reports) in place of 2026-09-30 (5).
- A search already bounded to one receipt day still gets no `next`; a wider dated search that is over the cap gets the newest fitting window inside its own range. Dated searches within the cap are unchanged.
- No case reaches the count-request fallback: none of the recorded drugs has more than 100 candidates on its newest day. Main's single-day count fallback had no case either.
- Checks: Job 642 recorded the replies live. Job 646 ran the three suspect-cap cases green on 47738aa, then with main's five changed source files restored, all three failed (vemurafenib: `next` lacked 2026-03-09; Brukinsa CLI: no window notice; Brukinsa typed MCP: `received_from` was 2026-09-30); the docs check passed.
- Wrapper exception added to `wrappers.txt`: `faers/suspect.rs::ReceiptWindow | aggregate`. Its receipt dates and candidate `count` are computed by BioMCP from the candidates it fetched; no publisher states them. No field exceptions were added. The first fast check (job 649) failed only on this missing line.