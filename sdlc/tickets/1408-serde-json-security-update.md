# 1408 — serde-json-security-update

Status: COMPLETE.
Landed: c82c483e88f09a1e41d7b2984b47fb803cd7764e

Milestone: 10

## Outcome

The workspace builds with `serde_json` 1.0.157 or later, and the landing gate's dependency audit passes again.

## Why

On 2026-12-07 two advisories were published against `serde_json` before 1.0.157 (RUSTSEC-2026-0649 and RUSTSEC-2026-0650, both about `RawValue`). BioMCP enables the `raw_value` feature and parses replies from outside sources, so the advisories apply, and the audit now stops every landing.

## Proof

- Proof: `make landing-gate` passes; its dependency audit reports no advisory for `serde_json`. It fails at the audit on 4f3923aad.

## Starts from

- Starts from: `Cargo.toml` line 60 (`serde_json = { version = "1.0.154", ... }`), `Cargo.lock`, and `deny.toml`.

## Keeps

- Keeps: reply bytes and field order (`preserve_order`, `float_roundtrip`), every existing case, and no advisory ignored in `deny.toml`.

## Defers

- Defers: nothing. Hosting picks the fix up with its next core pin.

## Changes

- Changes: `Cargo.toml` and `Cargo.lock` only, unless the update changes a reply and a case shows it.
