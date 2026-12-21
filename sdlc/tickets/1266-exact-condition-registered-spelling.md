# 1266 — exact-condition-registered-spelling

Status: COMPLETE.
Landed: 3f3192ab006e8fa125203f35861aaebb5d780c9b

Milestone: 10

## Outcome

A trial-search next step that adds `--exact-condition` is offered only with a registered condition spelling taken from a returned row, never the caller's text as typed; help states that `--exact-condition` matches case-sensitively.

## Why

Finding F3 of the [quality and test review](../records/2026-11-29-quality-and-test-review.md) (blocks 1.0): a next step BioMCP offers returns a false zero.

## Evidence

- `biomcp search trial --condition "breast cancer" --exact-condition --count-only`: `complete`, 0; `"Breast Cancer"`: 13,680 (j50379). The registry's exact operator is case-sensitive.
- `search trial --condition "neuronal ceroid lipofuscinosis" --limit 1` offers the same text with `--exact-condition`, which finds 0 where the registered spelling finds 29.
- `tests/cases/trial/wider-zero.yaml` asserts that step and never runs it.
- The no-text-heuristics decision (`sdlc/decisions/2026-10-24-no-text-heuristics.md`) forbids retrying with altered text; do not fold case or rewrite the input.

## Proof

- Proof: Outside-in case on recorded replies that follows the offered `--exact-condition` step and gets a nonzero count; when no returned row carries a registered spelling, no such step is offered; help text says case-sensitive.

## Starts from

- Starts from: `crates/biomcp-query/src/trial/condition.rs`, `crates/biomcp-adapters/src/ctgov/filters.rs`, `tests/cases/trial/wider-zero.yaml`.

## Keeps

- Keeps: `--exact-condition` semantics when the caller passes it.

## Defers

- Defers: Nothing.

## Changes

- Changes: `crates/biomcp-query/src/trial/`, trial cases, help text.
