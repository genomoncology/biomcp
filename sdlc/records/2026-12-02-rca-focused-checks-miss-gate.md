# Why BioMCP developers' focused checks pass and the landing gate then fails

Scope: BioMCP core, `make landing-gate` runs from 2026-12-01 08:20 to 2026-12-02 19:00 (jobs j51800 and later), read from `pm job show`, `pm job log` and `pm inbox --all`. Rules read: `sdlc/plan.md` on origin/main (line 25, "How this queue checks and lands work"), `AGENTS.md` line 5, `scripts/landing_gate.py`, the `Makefile`, and the shared skills `developer.md`, `reviewer.md` and `build-efficiency.md` in repos/agents.

## What keeps happening

36 gate runs finished in the window: 20 passed and 16 failed, which is 44%. The 16 failed runs used about 4.4 hours of 10-core gate time (15,690 s in total), plus the work of splitting batches and sending tickets back. In almost every failure, the failing check was one that the developer could have run on the ticket branch. It had not been run on the revision that reached the gate.

| Gate job | Ticket | Stage that failed | What failed | What the developer last ran | What would have caught it |
|---|---|---|---|---|---|
| j52498 | 1354 | changed-library-tests | `biomcp-types` diagnostic_contracts still asserted that the unversioned `GTR000006692` is refused | case filter `diagnostic/gtr`, ratchets, clippy, docs-check (j52455, j52486). No library tests. | `make changed-library-tests` |
| j52497 | 1355 | pre-job (ratchets) | `variant_civic.rs:175` was 280 characters long; the limit is 160 | Commit 598d7f84 added the line. The check after it (j52484) ran only fmt and a schema test. The last ratchets run was on an earlier revision. | `make ratchets` on the final revision |
| j52599 | 1359 | cases | `diagnostic/retry-pma-supplement.yaml` expected the old next-step suggestion | about 17 hand-picked case names in `scripts/agent_reply_proof_job.sh`. Its sibling `pma-parent-summary.yaml` was on the list; this case was not. The diff touched 17 source files across many commands. | full `make cases` |
| j52662 | 1359 | changed-library-tests | `source_declarations`: a new sync word and a missing dated citation | same script, with no library tests | `make changed-library-tests` |
| j52678 | 1359 | pre-job (ratchets) | `quotas.rs:191` over the width limit | the edit was made after the last ratchets run | `make ratchets` on the final revision |
| j52634 | 1357 | pre-job (compile) | `DrugId: Ord` missing in `currency.rs`, from merging 1358 into 1357 | nothing was built on the merge commit 6b2f1894 before the gate | any build on the merge commit |
| j52643 | 1357 | cases | `grammar/usage-names-the-cause.yaml` and its mcp-parity copy expected the old help text "Exact openFDA SPL fields"; 1358's drug-label cases also failed (next row) | `/drug/` filter and `mcp-parity/compact-typed-schemas` (j52627) | `git grep` for the old string in tests/ (already a rule in developer.md), or full `make cases` |
| j52668 (on 1358's tip 468e28bc) | 1358 | cases | `drug-identity/stale-fallback-keeps-rejected-record-problem`, plus `drug-label/` five-native-headings, published-sections, explicit-alias-native-union and alias-frozen-word-tier | `/drug/` filter, which reported 228 passed (j52618, j52639) | full `make cases`, or the filter `drug-` |
| j52674 | 1358 | changed-library-tests | `source_declarations` (DailyMed citation) and `drug_contracts` | not run | `make changed-library-tests` |
| j52360 | 1278 | cases | a new status-word check broke 15 or more cases across drug, variant, pathway, mcp, local and other folders | focused subset | full `make cases` |
| j52412 | 1311 | changed-library-tests | Complex Portal fixture missing for an adapter test | not run | `make changed-library-tests` |
| j52296 | 1307 | changed-library-tests | `biomcp-fetch` policy test expected a different rejection | not run | `make changed-library-tests` |
| j52381 | 1315 | changed-tool-proofs | `article-semantic-sections/checked-edge-boundaries` | not run | `make changed-tool-proofs` |
| j52215, j52280 | 1320, 1307 | pre-job (clippy on test code) | clippy errors in the case runner | (the plan's clippy rule of 2026-11-30 now covers this) | the existing rule |
| j52358 | 1278 | secrets | the scanner flagged a hashed fixture filename as an API key | secrets scan not run (about 30 s) | `make secrets` |
| j52311 | 1307 | pre-job (test-wait-check) | the check scanned `tests/interop/.venv`, which an earlier gate in the same reused job folder had left behind | not a change problem | environment: left-over state |

### Sorted by cause

- **Real product or expectation errors, caught by the gate but catchable earlier (13 runs):** j52498, j52497, j52599, j52662, j52678, j52634, j52643, j52674, j52360, j52412, j52296, j52381, plus 1358's five cases. These are what the checks exist to catch. The waste is that they were caught at the batch gate, not in the lane.
- **Already addressed (2 runs):** j52215 and j52280. The plan's clippy rule of 2026-11-30 now covers this kind of failure.
- **Check false positive (1 run):** j52358, the secrets scanner flagging a fixture hash.
- **Environmental (1 run):** j52311. A virtual environment left in a reused job folder was scanned. No gate failure in the window came from the proxy or the network.
- **Looks environmental but isn't:** 1358's five drug-label and drug-identity failures say `reason: "proxy"` and `wrong CONNECT destination ... hosts=["api.fda.gov"] ordinal=2`. These are synthetic-fixture cases. 1358 added a second upstream request (the DailyMed lookup, ruled in main 25ef57062), and the fixture proxy rejected a request it did not expect. The failures disappear on 1358's later revision (j52674's cases stage passed: 1,571 passed). So they were stale fixtures caused by the change, not network trouble. A developer who sees "proxy" in these replies should not treat it as a network failure.

## Verifying the `/drug/` filter

This is confirmed, with one correction. `drug-label` and `drug-identity` are not folders. They are group names that the case runner puts in front of each test name.

- A YAML case is named `group/path-under-tests/cases`, for example `drug-label/drug/label-controls.yaml`. `/drug/` matches these: j52639 ran 42 `drug-label/drug/...` cases.
- A case written in Rust (for example `crates/biomcp/tests/runner/drug_identity.rs` and `tests/support/synthetic_contracts.rs`) is named `group/name`, for example `drug-label/five-native-headings`. It has no path, so `/drug/` can never match it.
- j52639 on 1358's tip: "running 228 tests ... 228 passed; 1462 filtered out". The full gate list in j52643 has 63 drug-group cases written in Rust that `/drug/` skips: drug-name-search 24, drug-native-sources 13, drug-label 9, drug-ema 4, and 13 more across 9 other groups. That includes all five that failed.
- The filter also skips YAML cases about drug behavior that live outside `tests/cases/drug/`, such as `grammar/usage-names-the-cause.yaml`, which 1357 broke.

The "228 passed" report was true. It covered 13% of the cases (228 of 1,690), and neither the report nor its reviewer stated that scope.

## Testing the four suggested causes

1. **Case filters don't select what a change affects.** This explains 1358's five cases, 1357's grammar case, 1359's PMA case and 1278's many cases (4 of the 13). It does not explain 1354, 1355, 1311, 1307, 1315, or 1359's and 1358's library-test and width failures. Those were never case failures. It is a real cause, but not the common one.
2. **No cheap way to run "every case touched by my diff".** Partly true. No command maps changed source to cases. But the whole case stage is not expensive: 216 s (j52674) to 398 s (j52599) on 10 cores, for about 1,572 cases. For library tests and tool proofs the cheap diff-aware commands already exist (`make changed-library-tests`, `make changed-tool-proofs`, about 3 minutes and under 1 minute in the gate logs). No developer job in the window ran either one. So the commands were there and unused. What was missing is a rule that names them.
3. **The plan's check rule leaves the gate to the lander.** This explains every case. Plan line 25 says developers "exercise the changed behavior" and "keep the focused checks for affected crates, size limits, changed schemas and documentation", and that "each batch runs `make landing-gate` once". It names no command for "affected crates" or "size limits", and nothing says the checks must run on the final revision. Each developer therefore assembled a list of test names by hand, and how complete it was depended on guessing which tests a change reaches. 1355 and 1359 (j52678) ran the size check, edited afterward, and did not run it again. AGENTS.md line 5 says to "Run `make landing-gate` before landing code changes", which a developer reads as the lander's job.
4. **The shared skills.** They reinforce cause 3:
   - `build-efficiency.md` says "A ticket branch doesn't run the landing gate", and defines Development as "the targeted checks the change touches" without saying how to find them.
   - `developer.md` says "Run the repo's mechanical gates before you report" but does not say on which revision. Its line "run the routine suite through `pm job`" is undefined for BioMCP and conflicts with the rule above. Its line "search the tests for the old one" would have caught 1357's grammar case and 1354's contract test, but it relies on judgment and was not followed.
   - `reviewer.md` asks for "targeted checks and mechanical gates" with the same gap. No reviewer verdict reports the test scope.
   This part of the cause is in shared skills.

## Root cause

What a developer checks before handoff is chosen by hand, by test name, and nothing ties it to the gate. The gate decides what to run from the diff: every case, the library tests of changed crates, changed tool proofs, and ratchets on the exact revision. The developer decides by guessing names and filters, and often on an earlier revision. The plan (line 25) and the shared build-efficiency rule ("a ticket branch doesn't run the landing gate") send developers to a hand-picked focused set and leave the diff-aware stages to the batch. The repo already has those stages as cheap make targets, but no rule names them. Name filters make the gap invisible: `/drug/` reports "228 passed" while 1,462 cases go unrun, including 63 drug cases.

A second, smaller cause: a merged candidate went to the gate with no build at all (1357 merged with 1358, j52634).

## Fixes, smallest first

1. **Name the diff-aware commands in the plan's check rule** (PM edit to `sdlc/plan.md` line 25; the small fix to do now). Add: "Before handoff, on the exact revision you hand off, run `make ratchets changed-library-tests changed-tool-proofs` in one `pm job` and report that job's ID and commit." It costs about 5 minutes per handoff. It would have prevented 1354 (j52498), 1355 (j52497), 1359 (j52662, j52678), 1358 (j52674), 1311 (j52412), 1307 (j52296) and 1315 (j52381): 8 of the 16 failed runs.
2. **Run the whole case stage, not a filter** (same plan edit). Add `make cases` to that job. Name filters stay allowed while iterating but cannot be the evidence a report rests on. Add the line: "Case names are `group/path` for YAML and `group/name` for Rust cases; `/drug/` matches only the YAML files under tests/cases/drug/." It costs about 4 to 7 minutes on 10 cores, more on a 3-to-4-core lane booking. It would have prevented 1357 (j52643), 1358's five cases, 1359 (j52599) and 1278 (j52360): 3 more failed runs plus 1358's late discovery. With fix 1 that is 11 of 16.
3. **Make it one target.** Add `make handoff-check` that runs fmt, ratchets, clippy on the test targets, `changed-library-tests`, `changed-tool-proofs`, `cases` and `secrets` (the gate's own stage list minus script, release and interop tests), and prints the commit it checked. This is a small ticket: one Makefile target that reuses existing targets, with no new tool. It costs about 12 to 15 minutes of a 10-core job per handoff, against a failed batch gate of 11 to 45 minutes plus rework. It prevents the same cases as fixes 1 and 2 plus j52358. Later, `landing_gate.py` can use the same list so the two cannot drift.
4. **Make reports state the scope.** Developer and reviewer reports give the exact command, the commit and the runner's count line (for example "228 run, 1,462 filtered out"). This is a one-line plan edit. It prevents nothing by itself, but it makes a narrow check visible to the reviewer and the PM.
5. **Build every merge commit before it goes to the gate** (a plan line for the lander, and for a developer who merges another lane in). Run the fix-3 target, or at least `cargo build --all-targets`, on the merged revision. It would have prevented j52634, and it would have shown 1358's failures inside 1357 (j52643) before the batch.
6. **Make filters fail loudly.** This is a small ticket for `scripts/trials.py` or the case runner. For example, add a `--group drug-` selector that matches both kinds of case, and print the selected and filtered counts, so a filter that skips Rust cases is obvious. Do this only if fixes 1 to 3 still leave developers using filters as evidence.
7. **Environmental cleanup** (separate small tickets): exclude `tests/interop/.venv` (or any `.venv`) from `test-wait-check`, which covers j52311; allow fixture-hash filenames in the secrets rules, which covers j52358.

Fixes 1 and 2 are inside approved outcomes and touch only the plan. Fixes 3, 5 and 6 are tickets ordered first, because every lane pays for this cause now.

## Shared-skill reach: send to Jarvis

Part of the cause is in shared skills, so mail Jarvis (`pm send jarvis`) for the rules owner:

- `build-efficiency.md`: "A ticket branch doesn't run the landing gate" and "the targeted checks the change touches" should add that before handoff the developer runs the repo's declared diff-aware gate stages on the exact revision handed off. The full gate can stay batch-only.
- `developer.md`: "Run the repo's mechanical gates before you report" should say "on the revision you report, after your last edit". "Run the routine suite through pm job" needs a definition or a pointer to the repo's handoff target. The report should state each check's command, commit and selected-versus-filtered count.
- `reviewer.md`: the same "after your last fix" for the reviewer's own commits, and the verdict should name the commit its checks ran on.

The same pattern (hand-picked focused checks, gate failures at the batch) is likely in other Rust repos that batch-land through `pm`. Jarvis can check that in the weekly review.
