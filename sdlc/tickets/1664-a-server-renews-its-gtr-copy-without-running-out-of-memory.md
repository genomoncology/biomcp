# 1664 — A server renews its GTR copy without running out of memory

Status: COMPLETE.
Landed: 62026f26c34fb5ef3f25d4044f115e8000daad81

Kind: bug.
Milestone: 1.0.2.
Worth: A, because a server that renews its own saved copies is killed for memory when it reaches GTR. Its copies then stay old, and an old copy can say that no approved companion test exists when FDA lists one.
Reported by: our run of the published 1.0.1 with `hosted_bundle_refresh` on, December 23, 2026: at half a processor and 1,024 MB, 13 of 15 copies were renewed in 36 seconds, then the process was killed while renewing GTR.
Files: crates/biomcp-fetch/src/bundle/ (set.rs, set_downloads.rs, parse.rs, streamed.rs, publish.rs, scheduled.rs, scheduled_worker.rs), crates/biomcp-fetch/tests/bundle/, release/notes.md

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
- **A copy goes in in one transaction**, as in 1.0.1. Saving a result is a convenience: while a copy goes in, a question that can't save almost at once is answered without saving, and never gives a link that would fail.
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

## Where this stands

**What changes:** each GTR file goes to disk as it arrives, and its rows go into the existing temporary tables in small batches, where the search keys are sorted. The copy is then put in place in one transaction, as 1.0.1 does. Nothing that only reads waits for a write any more, and a question that wants to save waits under a second while its own server puts a copy in. A failed renewal is tried again after an hour, the first one waits five minutes, and a start removes the downloads that a killed server left.
**What is deleted:** the first of two parses of each file, both in-memory copies of each download, and the list that holds the whole set's rows.
**What proves it:** the runs below, `crates/biomcp-fetch/tests/bundle/renewal.rs`, `readers_never_wait_for_the_turn_to_write_and_a_save_soon_gives_up`, `a_save_waits_its_turn_when_no_copy_is_going_in`, `a_save_waits_only_briefly_while_this_process_puts_in_a_copy` and the runner's `store-lock` cases. On the code before the cause was fixed, all 14 cases where a question finds the store held failed, after waits of about 20 seconds.

### What blocked the server

Measured December 23, 2026 on main's code with timers, at half a processor, with a full-size GTR set:

- The thread `hosted-bundle-refresh` replaced the stored copy in one transaction and held the store's only write turn for 14.4 seconds (19.1 in another run).
- A question on a thread `mcp-http-tool` had its answer and wanted to save it. It took the connection that every reader shares, then waited for the write turn: 8.0 seconds to save a reply, then 4.6 to save its result pages.
- `/health` needs that connection, so all four checks in that time failed after 2 seconds. In a run where no question had anything to save, no check failed.

SQLite lets readers go on while another connection writes. So the long transaction was never the problem; waiting for it while holding the readers' connection was.

### The rule now

A question never waits for the write turn while holding the readers' connection. Saves go through the connection kept for writing. A save gives up soon only while its own program puts in a stored copy. Each write falls in one of these groups:

| What is written | How long it waits while its own program puts in a copy | Otherwise | If it can't |
| --- | --- | --- | --- |
| A source's reply, or a reply filtered again before use | 250 ms | up to 10 seconds for this program's other writes, then up to 3 for another program's | The question is answered. The reply isn't kept, and the source's part of the answer has a `cache-problem` notice of reason `busy`. |
| Result pages, record snapshots, article sets and citation evidence, which a later request names | 750 ms | the same | The question is answered with the same notice. No link to the unsaved pages is given; the next step is the same request again. |
| Setting up a store that has never been used, for one of those saves | 750 ms | the same | The same |
| Removing a stored reply that a question can't use | 250 ms, or not at all while it reads the store | its turn, as for a reply, but never for another program; not at all while it reads the store | It stays until a later read or save removes it. |
| `biomcp store clean`, `biomcp sync` and the scheduled renewal | their own time limit | the same | They fail and say so, as before. |
| The first read of a source that has no stored copy | the question's time limit | the same | It fails and says so, as before. The copy is the answer, so there is nothing to give without it. |

**The next step after an unsaved answer.** It used to be the same request as a fresh read. A hosted server and the typed tools refuse a fresh read, so there an unsaved answer named no next step at all: the proof run showed it for the typed tools, and the review for both hosted forms. It is now the same request as an ordinary one, and a fresh read only when the caller asked for one. Asking again reads the source again only if its reply wasn't saved either. Three `article-search/late-store-lock-names-the-…` cases check it for the typed tools and for both hosted forms.

The review held the store's write turn for 54 commands, one for each kind of link that a recorded reply gives, in all five forms: the command line, both local app forms and both hosted ones. No reply gave a link that failed. Every offer to ask again was then run as printed. Each that a recording could answer worked and gave the links that were missing; 13 runs, for three commands, needed a reply that isn't recorded.

No save waits past the question's own time limit. After one gives up, later ones wait 10 ms until one succeeds, so a question that saves many replies doesn't add up its waits. A server that renews its copies sets up the query tables when it starts, so the first question doesn't meet that.

### Why a save waits 10 and 3 seconds

The first version of this change gave up after 250 or 750 ms whatever held the store. A question's own sources save at the same time, so on a slow disk they made each other give up, where 1.0.1 waited and saved. In job m5:4889, 40 recorded questions ran one at a time, each with its own store. With 0.3 seconds added to each save, 8 left a reply unsaved, and none did on main.

**10 seconds for this program's own writes.** They are short and the queue always moves. In job m5:4893 the longest wait was 1.9 seconds at 0.3 seconds a save (4.3 once, on a busy disk) and 8.1 seconds at 1 second a save. A limit of 5 seconds left 5 of 59 questions unsaved at 1 second a save; 10 seconds left 1, as main did. On the Mac's own slow-disk mode, 1,032 waits took 0.3 seconds at most.

**3 seconds for another program's write.** That covers a program that holds the store for a second at a time. A program that puts in a large copy holds it for 10 to 20 seconds, which is not worth waiting for.

All 553 recorded questions then ran on main and on this change (job m5:4896):

| Added to each save | Questions that left a reply unsaved, of 494 that save | Slowest answer | Status or exit code changed |
| --- | --- | --- | --- |
| 0.3 seconds, main | 0 | 10.7 seconds | |
| 0.3 seconds, this change | 0 | 10.0 seconds | none |
| 1 second, main | 0 | 18.2 seconds | |
| 1 second, this change | 1 | 18.1 seconds | none |

No question took more than 0.4 seconds longer than on main. The one is `get gene BRCA1 clinvar`, which saves about 18 replies.

### Several programs on one store

Job m5:4912, in one Linux container, as answers with a `cache-problem` notice. "Slow disk" takes 10 ms for each flush. "Before" is the first version of this change.

| Programs on one store | Before | This change | Before, slow disk | This change, slow disk |
| --- | --- | --- | --- | --- |
| Two at once | 0 of 80 | 0 of 80 | 0 of 80 | 0 of 80 |
| Six at once | 0 of 240 | 0 of 240 | 23 of 240, slowest 7.6 seconds | 1 of 240, slowest 3.2 seconds |
| One, while another holds the store 1 second at a time | 4 of 40 | 0 of 40 | 8 of 40 | 0 of 40 |

**When another program puts in a large copy,** a question with something to save waits 3.1 to 3.2 seconds, once, and at most 3.5 (30 questions, store held throughout). It is then answered without saving. 1.0.1 waits up to the question's 20 seconds.

Counts for 1.0.1 are left out. They were taken from recorded replies, and with those 1.0.1 never waits for another program, as it does in real use. So they made it look worse than it is.

### How long the transaction is

At half a processor the store can't be written for 13 to 21 seconds while GTR's copy goes in. The work itself takes 6.6 to 6.9 seconds of processor time, against 8.8 to 9.2 for 1.0.1's own statements on the same rows and store; sorting the keys first makes the difference. A page cache of 64 or 200 MiB saves nothing more (job m5:4802).

**It is no worse than now.** This build and the published 1.0.1 each renewed GTR twice, side by side on one machine, half a processor and 4,096 MB each:

| | 1.0.1 | This change |
| --- | --- | --- |
| Store can't be written, first and second renewal | 21.5 and 14.0 seconds | 17.3 and 9.9 seconds |
| Health checks failed | 11 of 260 | 0 of 259, slowest 0.22 seconds |
| Slowest question | 20.1 seconds, and it ended with an error | 0.70 seconds, of 314 |
| The program's own memory, highest and at the end | 1,436 and 926 MiB | 50 and 44 MiB |

Another program that wants to write to the store meets the same single transaction as with 1.0.1, so it waits or fails to write as it does today.

### At 1,024 MB

Job m5:4817, December 23, 2026: the server image that holds old copies, half a processor, GTR's own three files, kept from the live run below, a health check every half second, and two questions in turn throughout, one of which saves a new reply and its pages each time.

| | Two renewals in one server |
| --- | --- |
| The program's own memory, highest | 42.2 MiB; 41.9 at the end |
| Highest use without idle file cache | 131 MiB, 13% of the limit |
| Store can't be written | 13.4 and 21.0 seconds |
| Health checks failed | 0 of 257, slowest 0.09 seconds |
| Slowest question | 0.46 seconds, of 358, all answered |
| Questions that wanted to save during a renewal's transaction | 43, of which 42 were answered unsaved, each without a link to a next page |

1.0.1 can't be run at this limit: it is killed. The program was built from a25b09b0e. Two things in it changed later: the next step that an unsaved answer offers, and how long a save waits when no copy is going in.

The second was checked with one more renewal, December 24, 2026 (job m5:4916, built from 5c6b74b36): 0 of 129 health checks failed, slowest 0.10 seconds; slowest question 0.48 seconds, of 188, all answered; the program's own memory 44.4 MiB at most; store can't be written for 15.8 seconds; the same stored rows, words and keys.

- **The rows are the same:** 788,492 rows, their words and 2,926,266 search keys match in content and order what 1.0.1 stores from the same files.
- **1.0.1 reads the same store throughout.** Its published program, in another container, searched GTR 146 times, 35 of them during a transaction. It gave the old copy's answer (429 tests) or the new one's (432), with no conflict or fault, in at most 0.09 seconds.
- **A real kill:** the server was killed 2.4 seconds into the transaction. The old copy's rows, words, keys and details were unchanged, and 1.0.1's next search gave the old answer. Three downloads were left. After the next start there were no downloads and no claims, and `/health` answered.

### The renewal of every source

An earlier live run (m5:4746, December 23, 2026) renewed all 14 copies that were due at half a processor and 1,024 MB, with the program's own memory at most 168 MiB, reached while gene names were renewed. Downloading and staging are as they were then; how a copy is put in place has changed since, and the runs above cover that for GTR, the largest. GenCC was turned off because it had answered 429 earlier that day.

### Where the memory went

Private memory in MiB on main's code, at half a processor, with a 4,096 MB limit so that it could finish. The two small files are GTR's own from November 23. The XML file is made up at the real size.

| Step | Test versions, 13 MB | Test relations, 47 MB | XML, 227 MB |
| --- | --- | --- | --- |
| Before the download | 7 | 588 | 1,107 |
| Highest while downloading and checking | 685 | 984 | 1,572 |
| Highest while parsing again | 694 | 980 | 1,355 |
| Highest while adding rows to the whole set | 618 | 1,182 | 1,357 |

**This disagrees with the cause above.** At 1,024 MB the program is killed on the test relations, before the XML download starts. The rows of the two small files, 60 MB together, are the main cost: 1,107 MiB. The XML adds its download, held twice for a moment, and almost nothing for its rows.

### Tests that changed

The review left four red tests. Their promises are all still tested:

- **A copy that another program published is never deleted:** `a_late_swap_spares_a_copy_that_another_program_published_since`. A swap that lost its claim changes nothing.
- **No download is left after a kill:** `a_start_removes_a_download_that_no_claim_names`, and the next test.
- **Nothing old is left when a source answers "unchanged":** `a_server_killed_while_it_puts_a_copy_in_place_leaves_the_old_copy_and_nothing_else` kills a real process inside the transaction, starts again and gets a 304.
- **A failed swap leaves no rows:** `a_swap_that_fails_leaves_no_new_rows`.

The first and last also pass on the code that swapped in one transaction before; they guard the promise. The review planted faults on purpose. Three got past the tests as handed over, so it made them stronger:

- **A copy that goes in in steps** is now caught by the killed process, which stops at the last step instead of among the rows, and by a swap that fails at the last step.
- **Removing a file that another program holds** is now caught by `a_start_removes_a_download_that_no_claim_names`.
- **A save that holds the readers' connection while it waits** is now caught by `readers_never_wait_for_the_turn_to_write_and_a_save_soon_gives_up`.

Each was seen caught, as were eleven other faults (jobs m5:4850 and m5:4852).

`a_save_waits_its_turn_when_no_copy_is_going_in` fails on the first version ("a save gave up its turn after 756 ms"). It checks the least time a save must have waited, so a slow machine can't fail it.

The second review found one wait that the new rule had made longer than in 1.0.1, and fixed it: before it asked the source, a question that found a stored reply it couldn't use waited 3 seconds for another program, to remove that reply. `removing_an_entry_never_waits_for_another_program` fails on the code as handed over ("a removal waited 3.2 seconds"). It also catches a read that waits to remove an entry, which no test did. `a_save_waits_only_briefly_while_this_process_puts_in_a_copy` now also starts a copy while a save waits its turn, for the same reason. `questions_are_answered_while_a_large_copy_is_put_in_place` had 2 seconds to spare once a question could wait 3, so its limit went from 5 to 20 seconds and its questions' own limit from 10 to 60.

Two older tests changed with the rule: `local_write_busy_keeps_the_checked_live_reply_and_deadline` used to expect a save to wait out the whole time limit, and now expects most of it to be left; and `publication` waits until both processes answer before it searches, because a save no longer waits for a process that is still starting.

### The landing check that failed

The first landing check (m5:4868) failed three `article_rights` tests. **None of the three is this ticket's.** The machine then ran jobs in a slow-disk mode, which it no longer does.

- `restricted_keeps_every_paper_and_persists_only_permitted_body_text` found no stored litsense reply. The licence check had run out of the question's 20 seconds, and a reply with an unfinished licence check is left unsaved on purpose. No save gave up. With 3 seconds added to each save, main and this ticket both fail it at that line, and at 2 seconds neither does (m5:4885).
- On the slow disk, 40 runs each (m5:4896): that test failed 8 times on main, 6 of them at that line, and never here. Three other tests failed only here. With fixed delays, main and this ticket fail those three at the same lines (m5:4901).
- In that same job, slow-disk rounds in turn gave 0 failing runs of 80 on main and 20 of 80 here. **That was the moment, not this ticket.** The second review ran both at once on the same slow disk, in 69 rounds (m5:4938): 188 of 540 runs failed on main and 167 of 540 here. Each version had failures in 32 rounds. Of the 69 rounds, this ticket had more failing runs in 8, main in 15, and 46 were equal. The failures are mostly the same tests at the same lines, because a licence check or a source ran out of time. No round took longer here than on main. For the same tests this ticket also asks the disk to flush less often: 635 times against 744.

### Files outside the list

- `cache.rs`, `cache_access.rs`, `cache_request.rs`, `bundle/first.rs`, `mcp/http.rs`, `mcp/typed/followups.rs`, and in `biomcp-query` the store, `source_snapshot.rs` and two article files: the waiting rule. `publish.rs` and `run.rs` there: the next step after an unsaved answer.
- `request.rs`, `request_body.rs`, `read.rs`, `bundle/native.rs` and `bundle/store.rs`: a download goes to a file, and a start removes what was left.
- The setting `hosted_bundle_start_delay_seconds` with its docs, because the tests that run the real server can't wait five minutes.
- The lists of test files in `sdlc/planning/architecture.md` and its check, and one line in `sdlc/planning/rust-standards.md`.

### Known limits

- While a large copy goes in, answers aren't saved, whichever program puts it in, so a search with more pages offers the same search again instead of a link, and `biomcp sync` in another process waits or reports that the store is busy.
- Two kinds of unsaved answer still name no next step, and the same call can simply be made again. The app forms, except the local one that takes command words, don't offer the call for `all` sections of an NCI trial card, and a hosted server doesn't offer a call that names a source it has turned off.
- An unsaved article search leaves out its marks for open access and for a licence that wasn't checked, as with 1.0.1.
- The first question to a source with no stored copy can wait for a renewal's transaction, up to its own time limit. The hosted image ships with copies.
- SQLite's log file grows to about 720 MB during GTR's swap and keeps that size for reuse, as with 1.0.1.

### Not proven here

- No test covers emptying SQLite's log straight after a swap. Without it the next save does that work and its question waits longer; no answer is wrong.
- GenCC's own renewal. It uses the single-file path, which the tests and the other sources cover.
- The five-minute wait at its real length. The runs set it to 5 seconds, and a test checks the default and that the wait holds.
- A disk that is really full. The test makes an insert fail.

## Defers

Whether a hosted server turns the setting on, and how often it renews each source.
