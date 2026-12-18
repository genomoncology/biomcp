# 1571 — List FDA approvals by date without a drug name

Status: OPEN.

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
