# 1359 — agent-reply-polish-1-0

Status: COMPLETE.
Landed: 079882d20befad764980c04c59e6dba4c27da12a

Milestone: 10

## Outcome

Each of these replies either works or names the exact fix:

1. The MCP help tool's description no longer tells agents to "use skill render", which is refused over MCP with `usage.mcp_unavailable`. Either the call works over MCP or the hint names a call that does.
2. CIViC evidence accepts `section_limit: 200`, which its own `valid_values` allows.
3. CIViC's explicit `direction: "NA"` is treated as a known value, not `value.unknown`, and doesn't mark the whole reply partial.
4. `get pathway <id> genes events` works, or says plainly that only one section is allowed and shows how to ask for both. It must not silently drop `events`.
5. Trial `distance: "100 mi"` is accepted, or the error shows the `100mi` form.
6. The GenCC title-prefix notice says that title-prefix matches can include descendant diseases, as distinct from ontology expansion.
7. A failed Europe PMC deadline and a PMC Open Access `bad-reply` say which side failed and why.
8. fda-safety-signals is no longer always `partial`. A quarter search such as "April - June 2023" finds rows that carry that quarter.
9. The PMA summary and `--find` refusal on a supplement points to the parent PMA.

## Why

Each of these cost 1–3 calls in the 1.0 qualification run. The skill-render hint alone wasted the first call of 24 Sol MCP runs. None changed a graded answer, but together they are much of the waste the persona review counted against efficiency.

## Proof

- Proof: regression witnesses on f7ac21c53, from the 1.0 qualification run (BioMCP-Eval branch ticket/0023-final-1-0-qualification-run; run record `sdlc/records/2026-12-02-final-1-0-run.md`; call logs at `records/<batch>/<case>/<arm>/1/1/record/calls-01-answer.jsonl` in the eval run data, call numbers 1-based) on candidate f7ac21c53:
  1. q10-r1-sol-o-run pn-1b call 2, and to-3 rerun call 2.
  2. q10-civic-luna-o-1-run civic-k009 calls 11–12.
  3. q10-civic-luna-o-7-run civic-k097 calls 7–8.
  4. q10-modes-sol-b-run cb-3 call 4.
  5. q10-r1-glm-o-run pn-1b calls 7–9.
  6. q10-r1-sol-o-run dx-1b call 8.
  7. q10-r2-sol-o-run predimed-citation-repair call 42, and ckd-ketoacidosis calls 7, 14 and 16.
  8. q10-r1-sol-o-run pv-3b calls 6–8 and 17.
  9. q10-r1-sol-o-run tb-2b calls 21 and 24.
- Proof: outside-in CLI and typed-MCP cases for each.
- Proof: focused checks and the landing gate through `pm job`.

## Starts from

- Starts from: the 0023 grades (faults 1, 6, 8, 9, 10, 11 and 12, and findings N3, N6 and N7). Each route's argument validation and error builder.

## Keeps

- Keeps: the catalog ceiling from 1356.

## Defers

- Defers: the drug label work (1357, 1358). Item 7 may land as a diagnosis plus a better message if the cause is upstream.

## Changes

- Changes: the help tool description, and the CIViC, pathway, trial, GenCC, Europe PMC, PMC OA, fda-safety-signals and PMA adapters, with their cases.
