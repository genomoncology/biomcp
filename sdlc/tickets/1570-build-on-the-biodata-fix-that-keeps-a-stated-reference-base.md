# 1570 — Build on the BioData fix that keeps a stated reference base

Status: OPEN.

## Outcome

BioMCP builds on BioData 3d2e7d1f61f7ff411d04c0342332f606bd8b9050, so a stated reference base such as the A in `c.123A=` survives parsing and reaches BioMCP's variant answers correctly.

## Why

Current main pins 266f36b100fe518b0b73fc44cf51e1150cc269c1, where `c.123A=`, `c.123T=` and `c.123=` all parse to the same value. A reader can then accept a wrong stated base. BioData ticket 0073 fixed it.

## Starts from

- The pin in `Cargo.toml`, `Cargo.lock` and `deny.toml`, which must match.
- BioData's `NaEdit::Same` now carries an optional nucleotide, and its schema versions moved.

## Proof

- Outside-in cases through the variant commands for a right stated base, a wrong stated base and no stated base. The wrong one must not be reported as a match or an unchanged placement.
- `make schema-release-check`, recutting the baseline only for the BioData changes.

## Defers

- Nothing.
