# 1325 — one-unread-lookup-rule

Status: COMPLETE.
Landed: 941186bcaabdbc69a9b8b7146774cea12831a649

Milestone: 10

Depends on: 1273

## Outcome

One shared check decides whether a lookup that found nothing counts as unread (failed) or as a real miss, and both the drug name-evidence path and the record-read status rollup use it; an empty read beside a stale or syncing lookup gives the same status on every entity and route.

## Why

The 1273 review (2026-11-30) found the rule in two places that disagree: `crates/biomcp-query/src/drug/name_evidence.rs:72` (`unread`, tickets 1059 and 1087) treats a stale or syncing name lookup as failed, while `crates/biomcp-query/src/status.rs` (`settle_get`, ticket 1273) counts only rows in the failed state. An empty WHO eEML read beside a stale MyChem lookup says `absent`, while a plain drug get in the same state says `failed`.

## Proof

- Proof: outside-in case on recorded replies: an empty record read beside a stale or syncing lookup returns the same status through the WHO eEML route and a plain `get drug`, on the CLI and MCP typed; a source the caller turned off still gives `absent` (1273's case step stays green).

## Starts from

- Starts from: `crates/biomcp-query/src/drug/name_evidence.rs` (`unread`), `crates/biomcp-query/src/status.rs` (`settle_get`), `docs/cautions.md`, `tests/cases/drug/who-eml-failed-lookup.yaml`.

## Keeps

- Keeps: all-not-found stays `absent` exit 1 (1262); disabled, no-key and out-of-scope sources never turn a miss into `failed` (1273); searches unchanged.

## Defers

- Defers: nothing.

## Changes

- Changes: `crates/biomcp-query/src/status.rs`, `crates/biomcp-query/src/drug/name_evidence.rs`, drug and status cases, `docs/cautions.md` if the rule's wording changes.
