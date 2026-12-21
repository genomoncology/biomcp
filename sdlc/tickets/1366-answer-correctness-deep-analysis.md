# 1366 — answer-correctness-deep-analysis

Status: COMPLETE. Report committed as sdlc/records/2026-12-02-answer-correctness-deep-analysis.md; findings ticketed 1372-1377

Milestone: 10

## Outcome

A deep analysis of core 56f25ca7e names every class of route by which BioMCP can return a wrong, stale or falsely complete answer, the source-wide mechanism that would prevent each, and which block 1.0. Findings become their own tickets.

## Why

Today's fixes (1353, 1355, 1357, 1358, 1359) found five such defects one at a time; Ian approved an Astra analysis on 2026-12-02 to find the class, not the instance.

## Proof

- Proof: the report, checked by the PM against a sample of its cited evidence, and committed under `sdlc/records/`.

## Starts from

- Starts from: core 56f25ca7e and the records it cites.

## Keeps

- Keeps: read-only. No product change in this ticket.

## Defers

- Defers: every fix, to its own ticket.

## Changes

- Changes: one record under `sdlc/records/`.
