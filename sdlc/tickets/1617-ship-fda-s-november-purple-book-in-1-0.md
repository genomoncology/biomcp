# 1617 — Ship FDA's November Purple Book in 1.0

Status: OPEN.

## Outcome

BioMCP 1.0 ships FDA's newest monthly Purple Book roster, November 2026, in place of October 2026.

## Why

`release/qualification.md` asks for the newest month before each release. FDA published November; December is not out yet (checked December 20, 2026).

## Scope

- Replace `crates/biomcp-adapters/src/purple_book/seed.csv` with the same column projection of FDA's November file, keeping both sections and every row.
- Keep the projection as a script, so the next release repeats one command. Proof: it reproduces the October copy byte for byte from FDA's October file.
- Update the seed README and the cases that name the month.
- Say which records changed, and check that none changed by accident.
