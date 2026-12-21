# 1368 — drug-label-friction-after-regrade

Status: COMPLETE.
Landed: 65d4d4c05867117aa921259b059e793b76eb30d7

Milestone: 10

## Outcome

Each of these calls works, or is refused with a runnable `next` that names the option the caller gave:

1. Label history accepts `decision_from` and `decision_to` over typed MCP, as 1357 made it do on the CLI path the reviewer checked.
2. Label history accepts `section_limit` without `find`, or the refusal says plainly that it needs `find` and offers the call with it. The old misleading message is gone.
3. A label get can project its own identity fields with `fields`.
4. A plain label get asked for every version points to label history.
5. A drug get takes several IDs in one call, or the refusal says it takes one and offers the per-ID calls.
6. A label section given without naming the label section is accepted when unambiguous, or refused with the corrected call.
7. An openFDA name search whose own results are complete isn't marked partial only because the name-expansion sources timed out. The timeout is reported as a notice.

## Why

After 1357–1359, the regrade lifted pharmacovigilance from B+ to A-, but only just. About 10 of Sol's 58 pv-2 calls are BioMCP friction, and GLM still hits its $1 cap. BioMCP-Eval `sdlc/records/2026-12-02-final-1-0-persona-review.md`, section "Regrade after 1357–1359".

## Proof

- Proof: regression witnesses on 56f25ca7e, from the q11 call logs (BioMCP-Eval branch ticket/0023-q11-rerun; call numbers are 1-based):
  - Item 1: q11 pv-2 Sol arm-o call 42; pv-3b arm-o calls 10–11.
  - Item 2: pv-3b arm-o calls 14–15.
  - Item 3: pv-2 Sol arm-o calls 27–33.
  - Item 4: pv-2 Sol arm-o call 43.
  - Item 5: pv-2 GLM arm-o call 14.
  - Item 6: ra-3 GLM arm-o calls 17–18.
- Proof: outside-in CLI and typed-MCP cases for each item, then the plan's handoff check.

## Starts from

- Starts from: the drug label and label-history routes after 1357 and 1358, the typed drug tool schema, and the openFDA name search.

## Keeps

- Keeps: the catalog ceiling of 101,108 bytes.

## Defers

- Defers: nothing.

## Changes

- Changes: the drug routes, the typed drug schema, and the cases.
