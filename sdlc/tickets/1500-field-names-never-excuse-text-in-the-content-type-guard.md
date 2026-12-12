# 1500 — Field names never excuse text in the content-type guard

Status: COMPLETE.
Landed: f4ee68d1c3aa503f5461d7aef95a0c51ac0ab042

## Outcome

The content-type guard's name rule excuses only numbers and flags. A string field on a BioMCP wrapper, including `Text`, `SourceText` and `Markdown`, passes only as a BioData type, through the request and local kinds, or with a `Type.field | REASON` line in `wrappers.txt`. The allowed word list keeps only number words, and aggregate wrappers get no name pass. This is section 5 of core's `sdlc/records/2026-12-12-allowed-name-audit.md`.

## Why

The guard decided by name and never checked the type, so 22 fields held publisher text without anyone stating a reason. Tightening the guard stops this from coming back.

## Starts from

`fields()` in `crates/biomcp/tests/ratchets/content_types.rs` and the constants above it; section 5's simulated effect, which is about 55 BioMCP-own string fields that each need one reason line. Lands last, after D1 to D3 and 1494.

## Keeps

Every numeric field that passes today. No reply change.

## Proof

The ratchets, with a proof test that a new `text` string field on a wrapper fails; the fast check.

## Report

- **Guard.** In `fields()` of `crates/biomcp/tests/ratchets/content_types.rs`, a plain field passes by its name only when its value is a number or a flag (`NUMBERS`, or `NonZero*`), its wrapper's kind is not `aggregate`, and its name is in `NUMBER_WORDS`: `offset total returned index count fetched acquired page next bytes limit next_offset truncated complete pool`. The text words (`hint notice note source_query path sha256 text url snapshot cursor query input`) are gone. A string, `Text`, `SourceText` or `Markdown` passes only on a `request` or `local` type in its places, as a named BioData type, or with a `Type.field | REASON` line. The failure says which rule applied. The optional `Vec<u8>` under `bytes` change was not made, so every numeric field that passed still passes.
- **Reason lines.** The tightened guard failed 62 fields on main (job m5:959). 56 now have a line in `wrappers.txt` saying what BioMCP computes or decides there: 52 strings (hints and notes BioMCP writes, request echoes, query expressions BioMCP sent, local paths, hashes, snapshot identities, URLs BioMCP built or fetched, and three opaque page cursors that BioMCP only sends back) and 4 numbers on aggregates (`ReceiptWindow.count`, `AdverseEventReceivedCount.count`, `DrugLevelCount.count`, `CellLineAssayCount.fetched`). The other six were D3's fields, which 1499 moved to BioData types (`SupplementCellText`, `SupplementUrl`, `SupplementFile`, `GeneMatch`, `VariantComponentNote`, and the JATS row now holds only offsets), so they need no line.
- **Judged case.** `ErrorDetail.url` repeats Semantic Scholar's open-access link for a refused PDF save. The PM ruled it BioMCP's own refusal locator, and section 5 of the audit record names it.
- **Proof.** `content_types_reject_text_whatever_its_field_name`: a new `text` or `markdown` String on a wrapper fails while its `total` passes, a reasoned line passes, a BioData type passes whatever its name, and a `count` on an aggregate fails.
- **Docs.** The guard's row in `sdlc/planning/architecture.md` states the new rule.
