# 1522 — Docs say citation IDs are not a full bibliography

Status: COMPLETE.
Landed: 286df4268e15abaeb335d9d57f2aec92891a20c3

## Outcome

The assertion docs and release notes say plainly that BioMCP returns citation identifiers, not a full bibliography, and that a ClinVar citation the source gives without any identifier element (only text) is not returned.

## Why

The BioData 1.0 third re-review (2026-12-13): some real ClinVar citations carry no ID element, and the adapter omits them without saying so; a reader could take the references list as complete.

## Starts from

The variant assertion docs page and `release/notes.md` (the assertion detail entry from 1517 and 1520).

## Proof

`make docs-check`; the fast check.

## Defers

Keeping ID-less citation text as a value is a BioData idea for after 1.0.
