# 1664 — A server renews its GTR copy without running out of memory

Status: OPEN.

Status: OPEN.

Kind: bug.
Milestone: 1.0.2.
Worth: A, because a server that renews its own saved copies is killed for memory when it reaches GTR. Its copies then stay old, and an old copy can say that no approved companion test exists when FDA lists one.
Reported by: our run of the published 1.0.1 with `hosted_bundle_refresh` on, December 23, 2026: at half a processor and 1,024 MB, 13 of 15 copies were renewed in 36 seconds, then the process was killed while renewing GTR.
Files: crates/biomcp-fetch/src/bundle/ (set.rs, set_downloads.rs, parse.rs, streamed.rs, publish.rs, scheduled.rs, scheduled_worker.rs), crates/biomcp-adapters/src/gtr/bundle.rs, crates/biomcp-fetch/tests/bundle/, release/notes.md

## Outcome

A server with 1,024 MB renews every saved copy, GTR included, and keeps answering while it does. A failed renewal is tried again within about an hour.

## Cause

GTR has three files: test versions, test relations and the full XML release, about 192 MB compressed. The program holds each download and all its parsed rows in memory until the whole set is stored. Memory was already near 690 MB before the largest file.

Separately, `refresh_if_due` waits a full period after a failure, so one failed renewal would leave a 7-day copy 14 days old.

**More memory alone doesn't fix it.** The same run with 1,792 MB, later on December 23, renewed GTR in 121 seconds, but:

- The program's own memory peaked at 1,317 MB and stayed at 924 MB afterwards.
- For about 20 seconds just before GTR was published, every health check failed (503 after 2 seconds) and one question waited 20 seconds. Another server on the same machine, not renewing, answered normally. A host that checks health every 15 seconds could replace the server, and the new one would start the renewal again.
- GenCC answered 429 (too many requests), so its copy stayed old. Today it would wait a full period.

## Decisions

- **Read and store all three files in pieces.** Download to a temporary file, then parse and stage rows in small batches. Fixing only the XML file isn't enough.
- **The server keeps answering while a copy is swapped in.** Find what blocks it for 20 seconds, and fix that too.
- **All or nothing stays.** A reader sees the whole old copy or the whole new one. A failure at any point keeps the old copy and says why, as now.
- Temporary files are removed on success, on failure and at the next start after a kill.
- **Retry a failed renewal after an hour**, not after a full period. A source that says when to retry is obeyed.
- **Wait five minutes after a start** before the first renewal, so a server that keeps restarting doesn't keep downloading.
- The size limits in `gtr/bundle.rs` stay as they are. `biomcp sync` uses the same path and gives the same rows and counts.

## Proof

- One renewal of every copy at half a processor and 1,024 MB: nothing is killed, memory peaks under 60%, no health check fails or takes over a second, and questions asked throughout are answered. Memory falls back afterwards, so a second renewal starts from the same place. Report the peak and the time for GTR, before and after.
- The stored GTR rows are the same as those 1.0.1 stores from the same files.
- Tests: a part that fails halfway keeps the old copy whole; a stop during a renewal leaves no temporary file after the next start; a failure is tried again after an hour, and a success is not. Tests wait for the event, not for a number of seconds.

## First, a test that fails on a busy machine

`drug-purple-book/every-shipped-name` failed two more checks on December 23, 2026. It sends 16 questions at once to a server that runs one at a time, so on a busy machine the last ones wait past the 10-second queue limit and the server rightly refuses them. In `every_name` (crates/biomcp/tests/runner/purple_book.rs), set `mcp_queue_wait_seconds` to 120, as the queue tests do. The test isn't about waiting, and every name must still be found.

## Defers

Whether a hosted server turns the setting on, and how often it renews each source.
