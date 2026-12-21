# 1263 — fable-high-quality-and-test-review

Status: COMPLETE.
Landed: f4b710d0f438caab5baad745e51f29efbd5ecfd6

Milestone: 10

## Outcome

A fresh Fable reviewer at high effort reads one pinned snapshot of main, taken after every ticket listed under "Depends on" has landed. It returns a weighed review of code quality and test trust, using `sdlc/planning/source-design.md` as its rubric, and it updates that document with what it finds. Each finding says whether it blocks 1.0. The owner tickets the blocking ones.

The review covers:

1. **Design rubric, source by source.** For every source, grade each step of `sdlc/planning/source-design.md`:
   - record types with counts, and a route or "no route" for each;
   - the share of records each join key misses;
   - the three outcomes;
   - scope rules versus outages;
   - fixed choices stated;
   - two routes agree;
   - fixtures drawn by class from the release;
   - deliberate limits stated;
   - next steps are real calls.

   Name the sources that fail a step, with the command that shows it.
2. **Update the design document.** Correct any step whose wording or named check the code contradicts. Add any lesson the review finds that the nine steps don't cover. For each step marked "no check", recommend a general check, or say why individual cases are enough, with the cost of each.
3. **Next steps on every surface.** For the CLI, typed MCP and compact MCP: every next step and error suggestion is a call that runs on that surface with real values. Sample every entity, and include refusal and error replies.
4. **Test trust.** Look for:
   - tests that assert a limiting behaviour as correct;
   - expected values copied from BioMCP's own recording rather than from the source release;
   - fixtures that cover only famous records;
   - timing tests that fail under load (the pattern of 1246, 1250 and 1257);
   - checks with growing exception lists or ceilings.

   Run the suspect tests under load through `pm job`, not only idle.
5. **Reply honesty.** Every reply status (`complete`, `partial`, `empty`, failure reasons) matches what was actually asked of each source, including stored-release and first-download paths.
6. **Code quality.** Duplicated mapping logic across sources, dead routes left by the reach fixes, and files at their size limits that will force the next change to raise a limit.
7. **Docs against code.** Help text, `docs/` and the typed catalog claim nothing the code doesn't do.

## Why

The source reach census and the CIViC benchmark found routes designed from BioMCP's commands outward rather than from each source's records inward, and tests that passed because they used famous records ([source reach census](../records/2026-11-27-source-reach-census.md), Lessons 1, 7 and 9). The fixes for those have landed, so the review checks whether the design process now holds across all sources, and whether the tests would catch the pattern if it came back.

## Depends on

- Depends on: 1252 (CIViC profile name matching), 1255 (next steps carry no placeholders), 1261 (a census section failure is an outage) and 1262 (all not-found is absent) have landed. If the review finds a blocking bug, its fix lands and the affected area is rechecked; there is no second full review.

## Evidence

- Record: [quality and test review, 2026-11-29](../records/2026-11-29-quality-and-test-review.md), on main at `f03a232ab0825d56a86647bbe5b50a4161111f9b`. One lead, twelve fresh sub-reviewers and a fresh weigher; about 80 `pm job` runs, with the suspect timing tests run under load on two machines.
- Verdict: ready after the listed fixes. Twelve findings block 1.0 after weighing (F1 to F7, F9 to F11, F13 and F16 in the record, F5 and F13 in part); the record gives the smallest fix for each, every other finding marked as not blocking, and five questions for the owner.
- Rubric: 68 source rows graded on the nine steps; one source meets all nine. The record names the sources that fail each step with the command that shows it.
- [Source and entity design](../planning/source-design.md) now corrects the checks named for steps 1, 2, 3, 7 and 9, adds steps 10 to 14, and recommends a check with its cost for every step that has none.
- No fix ticket was filed; the owner does that from the record.

## Proof

- Proof: the review record in `sdlc/records/`, with the snapshot commit, a verdict, a ranked table of findings that marks each as blocking or not, the rubric grade per source, and the updated `sdlc/planning/source-design.md` landed with it.

## Starts from

- Starts from: `sdlc/planning/source-design.md`, `sdlc/planning/architecture.md`, `sdlc/records/2026-11-27-source-reach-census.md`, `scripts/weekly_reach_census.py`, `tests/cases/reach/`, `crates/biomcp/tests/runner/`, and the adversarial project review method the PM provides.

## Keeps

- Keeps: read-only on code. The review changes only its record and the design document. It never judges clinical or biological correctness, and it names those questions for a clinical reviewer instead.

## Defers

- Defers: fixes. Each blocking finding becomes its own ticket; the rest become ideas with a trigger, or documentation.

## Changes

- Changes: `sdlc/records/` (the review record), `sdlc/planning/source-design.md`, this ticket.
