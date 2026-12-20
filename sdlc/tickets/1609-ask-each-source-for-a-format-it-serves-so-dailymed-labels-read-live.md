# 1609 — Ask each source for a format it serves, so DailyMed labels read live

Status: COMPLETE.
Landed: 3ce66038a3ebc59fd63184c111c6dc9c34e53b3b

## Outcome

`get drug Abrysvo label` returns the DailyMed label from the real service, and a source that refuses our request headers fails a test or the nightly live check instead of reaching a release.

## Why

Found on 2026-12-19 rerunning 15 questions on main `043b82042` (records `fix19-*-r3`, case `rsv-maternal-gbs`, MCP only), then reproduced live on that build.
- Ticket 1600 landed today, but its DailyMed label read has never worked against DailyMed. Abrysvo, Arexvy, Penbraya and Prevnar 20 all return `failed` with DailyMed `rejected`.
- Cause: an XML read sends `Accept: application/xml`, and `/dailymed/services/v2/spls/{set}.xml` answers that with HTTP 406. Measured with curl on `be18292e-b1a2-4815-a0ed-003efaa6bea3`: `application/xml`, `text/xml` and both together return 406; `*/*` returns 200 with 390,454 bytes of `application/xml`.
- The recorded tests passed because the test server never looks at `Accept`.

## Starts from

- `crates/biomcp-fetch/src/wire_request.rs`, `crates/biomcp-fetch/src/destination.rs`, `crates/biomcp-adapters/src/dailymed.rs`, `crates/biomcp-adapters/src/dailymed/spl.rs`, `crates/biomcp/tests/runner/drug_label/dailymed_spl.rs`, `docs/development.md` on the nightly live check.

## Decisions

- PM decision 2026-12-19: state what a source accepts once, with the source or endpoint declaration, and send that. Do not special-case DailyMed inside the request code.
- Check every endpoint read as XML, text or PDF live, once each, for the same fault, and list the status each returned in the handoff. Fix any other that fails.
- The test server refuses a DailyMed label request the way DailyMed does, so the old header fails the test.
- The nightly live check reads one real vaccine label section from DailyMed. If other reads added by tickets 1587 to 1607 have no live check, add one cheap call for each new source or endpoint; reuse an existing call where it already covers the endpoint.

## Proof

- The old header fails the DailyMed cases, and the new one passes.
- With a release build, live: Abrysvo, Arexvy, Penbraya and Prevnar 20 labels by name, `--find Guillain` on Abrysvo and Arexvy, and section 6.2 of one. Put the commands and statuses in the handoff.
- A product openFDA carries makes no new request.

## Defers

- Label history for these products.
