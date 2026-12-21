# 1469 — Bundle sync never fails busy because readers are active

Status: COMPLETE.
Landed: 0c06d27316df87705fac14874ee692066ae0532a

## Outcome

`biomcp sync` of a bundle pair (WikiPathways and the other bundle stores) never fails with `local_error` `busy` because readers are active: the replacement waits its bounded turn and completes, and readers keep reading the old or new generation. The root cause is named, with the evidence, following `repos/agents/skills/rca.md`, since this case has now failed four times across tickets.

## Why

Landing gate m5:462 (tickets 1445 and 1455, neither touching pathways) failed only `pathway-wikipathways/concurrent-readers-during-pair-replacement`: `replacement failed Some(5)` with `"local_error":"busy"` from `biomcp.wikipathways-sync/5`. Earlier failures of the same case: 0255 (j14991), 0287 (j16003), and 0376 (j18227), which fixed the readers' side, not the writer's. The M5 had heavy file-event load at the time (Relay questions 885 and 890). A user who syncs while an agent reads would see the same failure; 1.0 ships every known fix.

## Starts from

- Starts from: the gate log (`ssh m5 'pueue log 462 --full'`, around the `cases` stage); `crates/biomcp/tests/runner/wikipathways.rs`; the bundle store's replacement path and its lock, deadline and journal handling; the records of 0255, 0287 and 0376; `sdlc/records/2026-11-05-cache-first-open-busy.md` for the SQLite busy pattern.

## Keeps

- Keeps: every deadline and the readers' guarantee from 0376; no retry loop added unless it is the bounded wait SQLite itself documents for this lock transition (as 0639 did); the case's assertions.

## Proof

- Proof: a deterministic case that makes the writer meet active readers and fails on main; the cause named with the line that returns Busy; the original case run 50 times, 4 in parallel, under load with no failure; the fast check.

## Cause

The line that returned Busy is the sync's write admission: `publish.rs:58` calls `write_transaction` (`cache.rs:464` on main), which runs `BEGIN IMMEDIATE` on the publisher's own connection. The cause is two facts together:

- The readers write too. `search pathway` saves its search snapshot to the same cache file (`pathway/search.rs:147` → `source_snapshot::write` → the query store's `Store::write`, `store/mod.rs:132`, `BEGIN IMMEDIATE`; the first search also creates the query schema, `store/mod.rs:88`). While it does, it holds SQLite's single write lock.
- Under `--replay` the sync has no busy handler. `sql_deadline` (`cache.rs:474` on main) sets the busy timeout to zero whenever the deadline runs on replay time, by design since 43a5f19b8 ("external SQLite contention still fails immediately"); `publish.rs:57` calls it just before admission.

In the pinned SQLite 3.54.1 (libsqlite3-sys 0.39.1), `sqlite3WalBeginWriteTransaction` returns `SQLITE_BUSY` when the write lock is taken (`sqlite3.c:70682`). `btreeBeginTrans` then asks the busy handler and retries only while it says yes (`sqlite3.c:76497-76498`); `sqlite3_busy_timeout(db, 0)` removes the handler (`sqlite3.c:190240`), so `sqlite3InvokeBusyHandler` says no at once and `BEGIN IMMEDIATE` fails with code 5. Pinned rusqlite 0.41.1 passes the zero straight to `sqlite3_busy_timeout` (`busy.rs:84-85`).

The case only meets this by chance: its 1.5-second GET delay is replay time (`request.rs:477-479` advances the virtual clock), so the sync does not really pause, and the processes overlap only when the machine is slow. That is why it failed under heavy load.

Live syncs were not affected: in live time `sql_deadline` gives the remaining sync budget as the busy timeout, so `BEGIN IMMEDIATE` already waited its turn. A user syncing while an agent reads did not see this; replay runs (the cases, recorded demos) did.

## RCA

Four failures of this case: 0255 (j14991, writer, no message), 0287 (j16003, reader exit 5; scope also took j16035, an FDA CDx writer), 0376 (j18227, reader busy) and gate job 462 (writer busy). All four ran the case's concurrent replay processes; none was a product bug in live use. Why it kept returning: each ticket fixed or instrumented the step in front of it (0287 typed the error, 0376 moved the publisher from a deferred to an immediate transaction to stop `SQLITE_BUSY_SNAPSHOT`), but every replay statement still ran with no busy handler, so any required write that met another process's write failed at once. The cause that stops the class is that zero-wait rule for required writes. It is local to BioMCP's store; no shared tool is involved.

## What changed

- `write_transaction` takes the deadline and sets SQLite's busy timeout to its remaining budget before `BEGIN IMMEDIATE`, in replay as in live. This is the wait SQLite documents for taking the write lock from no transaction, bounded by the deadline the writer already had; replay time does not advance while it waits. It covers every required bundle writer: publication (WikiPathways and every other bundle store), transfer, first-read admission and the sync claim. All other replay SQL still refuses at once, and no deadline changed.
- New case `pathway-wikipathways/replacement-waits-for-reader-write`: a connection holds the write lock, as a reader saving its snapshot does, before the sync starts, so the sync always meets it at publication. The case releases it once the sync has fetched both catalogs and either exited or kept waiting a little longer; the sync must finish and a later search must read the new catalog.
- The concurrent case's sync now writes the opt-in SQLite diagnostics, so a failure names its source line.
- The two held-store-lock cases hold a lock they never release, so their sync now waits out its budget before reporting `busy`; they set `sync_timeout_seconds` to 10 to keep that wait short (1 was too short for their unlocked first sync on a loaded host, which took 3.5 seconds in job 492). Their assertions are unchanged.
- `replay_external_writer_stays_external_while_an_admission_owner_does_no_sql` in the fetch bundle tests asserted the old rule: a replay sync refused an external writer at once. It is now `replay_sync_waits_for_an_external_writer_and_an_admission_owner_doing_no_sql`: with the writer's lock and a no-SQL admission owner both held, the sync waits, and it completes within the watchdog once both let go (publication waits for the writer; its data-date read waits for the owner).
- Unit test: under a replay clock, a held write lock makes `write_transaction` wait out the budget on the wall clock without advancing replay time, then succeed once the lock is released.

## Proof

Job 497 at 621e94c (job 492 at 5590a1c for format, lint, docs check and the store unit tests):

- Red: with main's store code (`crates/biomcp-fetch/src` restored to 0b03f05) and the new case, the sync failed `replacement failed Some(5)` with `"local_error":"busy"`, the same envelope as gate job 462. The branch changes only write admission in that code, and the same case passes with it, so the Busy came from `BEGIN IMMEDIATE` in `write_transaction`.
- Green: the new case, both held-store-lock cases and the original concurrent case pass.
- Stress: the original case 50 times and the new case 10 times, 4 at a time beside 4 busy CPU loops, on a host with load average 17.6 rising to 23.9: 60 of 60 passed.
- The held-store-lock cases now take about 32 and 39 seconds, since each of their two held syncs waits out the 10-second budget.