# 1491 — Publisher release dates, registry versions, source timestamps and record IDs are BioData values

Status: COMPLETE.
Landed: 30e5855ef370713744fa1d27b639ad587237d5e2

## Outcome

Ticket C3 in core's `sdlc/records/2026-12-12-closing-classification.md` is done: every line that record assigns to C3 has left its pending list, and the pending list for C3 is empty. Each field holds the BioData value or record the record names, flattened so reply JSON is unchanged except where the record names a change. Reply schema majors rise only where `make schema-release-check` says so.

## Why

The 1.0 release has no one-off data models outside BioData (Ian, 2026-12-09: "There's no ancillary one-off data models that are not part of the biodata model ecosystem"), and the content-type guard must reach zero pending entries.

## Starts from

The record's C3 section (Outcome, Starts from, Touches) and its per-entry lines, and the PM decisions at its top. The BioData values come from the BioData closing ticket, which lands first; pin its tip while developing.

## Keeps

Every reply's JSON field names and values, except where the record names a change. Every existing case expectation. No check, limit or allow list loosened. A publisher value BioMCP doesn't recognise is kept as text. A `wrappers.txt` line only with its own reason.

## Proof

The content-type ratchet with this ticket's list at 0. `make schema-generate` leaves no diff. The cases of each touched family. The fast check.

## Decision

The PM chose BioData's small values that keep the publisher's text as written, not `SourceRelease` (closing record, PM decisions, 2026-12-12): `SourceRelease` would rename `data_date` to `updated` and turn `registry_version` into an object, and an unknown date form must be kept as text.

## Report

- `SyncResult.data_date`, both `SourceNotice` `data_date` fields and the three Purple Book `release_month` fields hold `biodata::SourceReleaseDate`, which keeps any text as written. BioMCP's bundle store keeps its own copy as plain text and converts it where it builds the sync reply.
- `RegistryVersion` is `biodata::SourceReleaseVersion`. The four adapters that read a registry version (Reactome, Cellosaurus, ChEMBL, OncoKB) convert the registry's text into it before reporting it.
- `SourceTimestampValue` and `SourceLocalTimestampValue` are BioData's, re-exported under their names; core's copies and their two wrapper lines are gone.
- `SourceRecord` flattens BioData's existing `PublisherRecord` (namespace, id and link), so the record's `url`, which Allele Registry and CIViC give, is BioData's too, not only its ID; the record named `Identifier<Text>` beside a core `url`, and the PM asked for a BioData identifier-with-link record if one existed (2026-12-12). `SourceRecord::unstated` builds the eleven records whose source states no authority.
- Reply JSON keys and values are unchanged. The site's shared BioData keys name the four new values.
- New case `source-age/ema-date-as-written`: an EMA feed timestamp in a day-first form (`24/10/2026 18:22`) is kept as written in `sync` and in the search notice, with no age claim. It passes before the change too, since the old field was plain text; it guards the new type against reformatting or refusing such a date.
- Pending list `z3_release` is empty at `max: 0`. No `wrappers.txt` field exception added.
