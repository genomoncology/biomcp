# 1344 — hgnc-first-read-deadline

Status: COMPLETE.
Landed: 174ea36da25d1794adab621f8a66ca309ebb66a8

Milestone: 10

## Outcome

The first read of the full HGNC bundle finishes on a live run, or stops with a reply that names the cause and a step that works; its cause is named first.

## Why

Found while building and reviewing 1288 (2026-12-01). The first read of the full HGNC file ran out of time, so 1288's HGNC case used a trimmed recording. The failure raised a question about the user's first gene search. Under the F16 and F20 rulings, name the cause first (download size, parse cost, or the deadline itself), keep a sync time limit configurable, and scale a budget only for machine load.

## Evidence

- The original debug run, `j51471`, used `--record`. Each search and get saved three HTTP 200 copies of the complete approved TSV before its 20-second command deadline expired. Recording forced a fresh transfer and re-indexed the bundle at each indexed lookup. Both replies offered `--fresh` first and `sync hgnc` second.
- On the M5, `j52067` measured a direct transfer of all 17,062,111 bytes in 2.69 seconds. A release CLI search from an empty store took 4.96 seconds with one transfer, then reused the published index for its other three lookups. The same search in release record mode took 15.60 seconds across four full transfers. These measurements support keeping the existing limits.
- `j52076` ran the new HGNC recovery case against the old code and failed at the first timed-out get: its follow-ups were `fresh`, then `sync`. The new case checks both search and get and follows the offered sync before an offline search.
- `j52108` ran the debug CLI from separate empty stores. The ordinary search took 6.31 seconds and the recorded search took 6.58 seconds. Each downloaded the complete 17,062,111-byte file once. With a one-second command limit and an empty store, the CLI exited 4 with `deadline-exceeded` and offered `sync hgnc` first. Executing that step stored 50,877 approved and withdrawn rows. The same search then returned KRAS (HGNC:6407) offline.

## Proof

- Proof: the named cause, with the job log that shows it; a live first read of the full HGNC bundle that completes, or a reply that states the cause and offers a working step (for example `sync hgnc`); a test that fails on the old code if the fix is in the product.

## Starts from

- Starts from: 1288's job logs (j51471, the trimmed-recording README under the HGNC replay), the HGNC bundle declaration and first-read path, ticket 1323's sync code.

## Keeps

- Keeps: every limit unless the cause is shown to be the limit itself, in which case it becomes a named configurable default.
