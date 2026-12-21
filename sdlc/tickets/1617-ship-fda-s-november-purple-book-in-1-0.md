# 1617 — Ship FDA's November Purple Book in 1.0

Status: COMPLETE.
Landed: b353e538f6826122b26afb55adfa5f844b2e8c4b

## Outcome

BioMCP 1.0 ships FDA's newest monthly Purple Book roster, November 2026, in place of October 2026.

## Why

`release/qualification.md` asks for the newest month before each release. FDA published November; December is not out yet (checked December 20, 2026).

## Scope

- Replace `crates/biomcp-adapters/src/purple_book/seed.csv` with the same column projection of FDA's November file, keeping both sections and every row.
- Keep the projection as a script, so the next release repeats one command. Proof: it reproduces the October copy byte for byte from FDA's October file.
- Update the seed README and the cases that name the month.
- Say which records changed, and check that none changed by accident.

## Found while building

FDA's November file names no reference product for one new biosimilar, Pebrilzo (pertuzumab-qcay). BioMCP refused the whole file for that one blank, so anyone importing it by hand was refused too.

- A biosimilar row with a blank reference product is kept as FDA printed it.
- Its shared proper name finds it: `pertuzumab` lists Pebrilzo beside Poherdy.
- A search that finds its likely reference by name, such as `Perjeta`, says FDA names no reference product for Pebrilzo and that the search did not match it. BioMCP never states a link FDA did not make.

## Also in this change

Ian, 2026-12-20: "Take out fhir." The release notes, changelog and roadmap no longer mention it.
