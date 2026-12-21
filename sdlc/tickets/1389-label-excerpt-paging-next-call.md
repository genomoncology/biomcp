# 1389 — label-excerpt-paging-next-call

Status: COMPLETE.
Landed: cde63e50ebf37337d7b94630a0df48059533db9e

Milestone: 10

## Outcome

When a current-label excerpt search with `section_offset` is refused or ends, its `next` is the call it describes: the same sections searched for the same text at the right offset, not `help get drug`.

## Why

In the 1.0 confirmation round, GLM's medical-science-liaison case (msl-3) call 10 searched the clinical studies section for KEYNOTE-189 with `section_offset: 1`. The refusal said its next call searched the same sections for the same text but offered only `help get drug`. Evidence: BioMCP-Eval `sdlc/records/2026-12-03-frozen-core-confirmation.md`.

## Proof

- Proof: on main, the recorded msl-3 call's `next` is `help get drug`; after the fix it is the matching excerpt call, CLI and typed MCP.
- Proof: `make handoff-check` through `pm job` on the handed-off revision.

## Changes

- Changes: the label excerpt paging `next` and its cases.
