# 1514 — Unreadable publisher dates are kept as text in every adapter

Status: COMPLETE.
Landed: 9a345e2de38aec6f85145dcba6d535070080cb46

## Outcome

A publisher date BioMCP cannot read as a date is kept in the reply as the publisher wrote it, in every adapter, instead of being dropped, per the [vocabulary decision](../decisions/2026-12-13-unknown-publisher-vocabulary-values-are-kept-as-text.md).

## Starts from

The adapter sites that parse a publisher date as `PartialDate` and drop it on failure: about 30 files across PubMed, ClinicalTrials.gov, NCI, EMA, Europe PMC, UniProt, WHO, Purple Book, FDA and others including the four FDA drug recall date sites (the list from ticket 1513's classification, on its branch). BioData 0059's general publisher date value.

## Decisions

- PM decision 2026-12-13: each such field holds BioData's publisher date value: the parsed date when the text reads, the text with an unreadable status when it does not. A date BioMCP sorts, filters or compares with keeps the parsed date for that use and still keeps the text.
- Known dates serialise as today where BioData's value allows it; list every reply field whose JSON changes in the release notes.
- The schema changes ride one re-cut with ticket 1513 if both land together; otherwise this ticket re-cuts on top of 1513.

## Keeps

Every existing case expectation for readable dates; sorting and filtering by date; no check, limit or allow list loosened.

## Proof

A synthetic case per source family with an unreadable date that is kept as text; the audit test from 1513 catches a date dropped this way; schema generation with no drift, `make schema-release-exact` after the re-cut; the fast check.

## Defers

Nothing.

## Depends on

Depends on: 1513
BioData 0059 (the publisher date value).
Depends on: 1518 (the BioData 1.0 repin; build on its branch and land together)
