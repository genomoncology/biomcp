# 1571 — List FDA approvals by date without a drug name

Status: COMPLETE.
Landed: 0a26f5c1f09e94f705fa41eda142ce9516595a74

## Outcome

`biomcp search drug --source drugsfda --approved-from D --approved-to D` works without a drug or company name and lists original approvals in that window, newest first, separating new molecular entities and biologics from other applications.

## Why

"What did FDA approve this month?" is a common first question. On 10cdc3347 the command refuses with `Drugs@FDA search requires a drug name or --applicant`, though it accepts the date range and the data is there.

## Decisions

- PM decision 2026-12-18: require at least one bound on the date when no name or applicant is given. Keep the normal page size and paging.
- PM decision 2026-12-18: rows carry the application type and FDA's submission class as published, so a caller can tell a new molecular entity from a generic. Add a filter for NDA, BLA or ANDA if the source needs no extra request.

## Starts from

- The Drugs@FDA search in `crates/biomcp-query/src/drug/drugsfda/` and the argument refusal naming `--applicant`.

## Proof

- A recorded window containing WELGEMDA (NDA220905, 2026-11-23) returns it, and a window with no approvals returns an honest empty page.
- The typed `drug` tool accepts the same search, and the refusal with no name, applicant or date still names all valid choices.

## Defers

- New uses of already approved drugs, which are supplements.

## Report

- `search drug --source drugsfda` takes `--approved-from`, `--approved-to` or both with no name or applicant. openFDA cannot filter on the original approval alone, so BioMCP asks for applications with any submission dated in the window, 250 per read, and keeps those whose earliest approved original submission falls in it, newest first. The 3,000-application bound from 0900 stays: all of 2026 so far matches 3,359 and is refused as `too-large` with how to narrow it; with `--application-type nda,bla` it matches 967 and answers in about 2 seconds.
- Reads are 250 rows because 500 NDAs and BLAs dated in 2026 measured 8.22 MB, just under the 8 MiB body bound.
- `--application-type`, until now for labels only, also filters Drugs@FDA and needs no extra request.
- Every search with an approval window now returns `original_submission` per row: the submission as the approvals section shows it, without documents, with review priority and FDA's class code and description. BioData's `original_approval` has no class field, and the content ratchet keeps publisher text out of BioMCP's own types. Rows grow by about 430 bytes, so two byte ceilings in `sponsor-original-approval.yaml` rose.
- The application type is the prefix of each row's `id`; there is no separate field.
- A notice counts, over the whole window, NDAs of class Type 1 (new molecular entities), BLAs (biosimilars included) and the rest.
- `--application-type` now fits two sources, so a search that gives it with neither source is refused naming both, and no longer offers the label search as the one corrected call.
- The refusal has a new message. The old text stays valid in `biomcp.error/5`, which only grows, and the schema baseline is re-cut as in 1562.
- Live on 2026-12-18 (dataset date 2026-12-16), 2026-11-15 to 2026-12-18: 70 approvals, 9 new molecular entities, 5 biologics and 56 others, equal to a count made separately from openFDA's reply.
