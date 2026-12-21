# 1386 — calamine-advisory-upgrade

Status: COMPLETE.
Landed: d992a400d50d5a7d0e2dd01360b0c2635974a35b

Milestone: 10

## Outcome

BioMCP depends on a calamine release that fixes [RUSTSEC-2026-0628](https://rustsec.org/advisories/RUSTSEC-2026-0628) (0.39.0 or later), and the landing gate's dependency audit passes on main again. Spreadsheet readers behave as before on every recorded source spreadsheet; a spreadsheet BioMCP won't read (an `.xls`, `.xlsb` or `.ods` reaching a reader that expects `.xlsx`) is refused with a clear error, never a panic.

## Why

Batch gate j53395 (1384 and 1385) failed its dependency audit on `calamine 0.38.0`, inherited from the frozen 1.0 core 8d3e38047: crafted `.xls`, `.xlsb` or `.ods` files can panic the legacy parsers or drive unbounded allocation. Every landing fails until the dependency moves, and 1.0 can't ship with a known advisory. BioMCP reads source spreadsheets in `crates/biomcp-adapters/src/sheet/`.

## Proof

- Proof: on main, `cargo deny check advisories` (the gate's audit step) fails on RUSTSEC-2026-0628; after the change it passes.
- Proof: the existing sheet cases and adapter tests pass unchanged; one case shows a non-xlsx file given to the sheet reader is refused without a panic (if the reader can receive one at all; if it can't, say why in the handoff).
- Proof: `make handoff-check` through `pm job` on the handed-off revision.

## Starts from

- Starts from: `Cargo.toml:77`, `crates/biomcp-adapters/Cargo.toml:18`, `crates/biomcp-adapters/src/sheet/preflight.rs`, `crates/biomcp-adapters/src/sheet/xlsx.rs`, `crates/biomcp/tests/ratchets/dependencies.rs`, `deny.toml`.

## Changes

- Changes: the calamine version, `Cargo.lock`, any API adjustments in the sheet adapter, and the dependency ratchet if it pins the version.
