# 1610 — Read valid EU product PDFs instead of calling them damaged

Status: COMPLETE.
Landed: bb16ea1f0cc0aec220f01a41f019f444cb75560a

## Outcome

BioMCP reads the text of valid European product information PDFs, and calls a PDF damaged only when it is.

## Why

Found on 2026-12-19 rerunning 15 questions on main `043b82042` (records `fix19-*-r3`, case `cepheus-daratumumab`, MCP only), then reproduced live on that build.
- `get drug Darzalex label --source ema --find CEPHEUS` and the same for Enhertu say "the PDF structure is damaged". Both are valid, and poppler's `pdftotext` reads Darzalex whole (122 pages, about 292,000 characters). Keytruda reads.
- Darzalex: 87 of its streams give `/Length` as a reference to an object held in an object stream. PDF 1.5 and later allow this. `Lengths::of` in `crates/biomcp-adapters/src/pdf/scan.rs` refuses it as irregular.
- Enhertu: 96 streams, 12 object streams, none of those references. Its cause is not known yet.
- The three files are in `~/.local/share/agent-runs/ema-pdf-samples/`.

## Starts from

- `crates/biomcp-adapters/src/pdf/scan.rs`, `xref.rs`, `embedded.rs`, ticket 1068 and its four reviews, ticket 1605.

## Decisions

- PM decision 2026-12-19: fix the reader for the legal structures real publishers use, not for these two files. Find Enhertu's cause before changing code.
- Keep every bound ticket 1068 set: no unmeasured load, no time or memory blowup from a small hostile file, and the case where one length is read here and another by lopdf stays refused. A length in an object stream may be used only when the measuring resolves it to the same single definition lopdf will use.
- If a bound must change for a real file, give the measured cost.
- A refused file that is valid but uses something we do not support is called unsupported, not damaged.

## Proof

- Small synthetic PDFs, built in the test, for each structure now accepted, and for the hostile variant of each, still refused within the bounds.
- A live run over at least 100 current EMA product information PDFs across drug classes, one request at a time, comparing readable counts before and after, with the cause of each remaining refusal. Record the counts and the list of drugs in the handoff; keep the PDFs out of Git.
- The 164 FDA labels and letters of ticket 1068, or those still held, read the same text as before.

## Defers

- Scanned PDFs with no text.
