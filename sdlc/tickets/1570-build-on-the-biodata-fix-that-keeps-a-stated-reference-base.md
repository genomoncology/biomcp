# 1570 — Build on the BioData fix that keeps a stated reference base

Status: COMPLETE.
Landed: b05c4526275e5282856c10865430d9a4a111b064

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


## Report

- The pin moved in `Cargo.toml`, `Cargo.lock` and `deny.toml`. One line of product code followed it: `population_scope.rs` matches `NaEdit::Same(_)`.
- No reply changed. `variant/normalize-stated-base` runs 12 commands on BRAF `NM_004333.6:c.1799` (the reference base is T), and stdout is byte-identical on the old and new pins.
- BioMCP never read the stated base from the parsed value. It sends the caller's text to the service, and the service checks the base. So this ticket has no test that fails on the old pin; the case guards the behavior.

| Command | Right, `T=` | Wrong, `A=` | Missing, `=` |
|---|---|---|---|
| `variant normalize --source car` | resolved, CA1747710005 | rejected, `IncorrectReferenceAllele` | rejected, `HgvsParsingError` |
| `variant normalize --source variantvalidator` | resolved, `c.1799=` | rejected, `ReferenceMismatchError` | resolved, `c.1799=` |
| `variant normalize --source mutalyzer` | rejected, `ESYNTAXUC` | rejected, `ESYNTAXUC` | resolved, `c.1799=` |
| `get variant ... population` (CAR) | resolved | rejected, expected reference T | rejected, `HgvsParsingError` |

- Mutalyzer rejects any stated base before `=` as a syntax error, so its refusal says nothing about whether the base is right.
- `make schema-release-check` passed with all 329 schemas equal to the baseline. BioMCP publishes none of the nine BioData schemas that moved, so there was no recut.
