# 1355 — civic-map-combination-and-negative-statements

Status: COMPLETE.
Landed: 8122c808f5207a7447ebeb637c1a2c40eefb7269

Milestone: 10

## Outcome

Ordinary CIViC evidence and assertions, including combination therapies and Does Not Support records, map to the common statement, so a CIViC reply is `complete` unless a record truly carries something BioMCP cannot represent. The status of a CIViC reply tells an agent whether data is missing, not whether every record fit the common shape.

## Why

On main c010d5be4, `get variant "BRAF V600E" civic --drug trametinib --disease melanoma` returns `status: partial` because EID95, EID6178 and AID7 (dabrafenib plus trametinib, COMBINATION) are `statement_unmapped` with `value.unknown`. `get drug palbociclib civic --evidence-status submitted` is partial because EID7311, a single-therapy Does Not Support record, is unmapped. The native claims are present and correct, but most real CIViC queries now come back partial, and BioMCP's own guidance tells agents to treat partial as missing data. Ticket 1352 deferred expanding the common statement for combination therapies; the CIViC benchmark and persona runs both depend on CIViC replies, so 1.0 takes it now.

## Proof

- Proof: first, a census on the saved CIViC nightly release counting records that are unmapped, by cause (combination, substitutes, direction, kind and other).
- Proof: outside-in cases for the two commands above returning `complete` with the therapies and interaction type in the statement, and a case for a record that still cannot map staying partial with its cause named.
- Proof: the CIViC reach census and the nightly CIViC check still pass; focused checks through `pm job`.

## Starts from

- Starts from: ticket 1352, ticket 1292, the CIViC statement mapping and the common statement type.

## Keeps

- Keeps: native claims in every reply, partial for genuinely unrepresentable content, the reach census floor.

## Changes

- Changes: the CIViC statement mapping and, if needed, the common statement's therapy field.
