# 1327 — registry-description-length-check

Status: COMPLETE.
Landed: 8fa2db0dd882bc1df3d7537c2b2d37ac2fd07de6

Milestone: 10

Depends on: 1303

## Outcome

`make docs-check` fails when `server.json`'s `description` is longer than the MCP Registry schema allows (100 characters), so the package manifest can't drift past the registry's limit.

## Why

The 1303 review (2026-11-30) found nothing checks the registry description length; 1303 brought it to 72 characters by hand.

## Proof

- Proof: a script test that a 101-character description fails the docs check and the current one passes.

## Starts from

- Starts from: `scripts/check_docs.py`, `scripts/test_docs.py`, `server.json`, the MCP Registry server schema (2025-12-11) that `server.json` names.

## Keeps

- Keeps: every existing docs check; the limit is the registry's, not ours, and is not changed.

## Defers

- Defers: nothing.

## Changes

- Changes: `scripts/check_docs.py`, `scripts/test_docs.py`.
