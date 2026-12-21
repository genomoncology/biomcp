# 1376 — currency-check-on-every-current-route

Status: COMPLETE.
Landed: 872beb3dffcae0fbd3703337f0f484de60ce03c3

Milestone: 10

## Outcome

One record-currency check runs on every way BioMCP returns a supposedly current record. It uses the publisher's active-set, replacement or withdrawal field and compares the revision of the bytes actually returned, not set membership alone. It keeps three distinct outcomes: a historical set, an older version of an active set, and currency unchecked. The same result appears in search headers, named gets and ID gets.

1. Drug label search: `search drug --indication Gavreto --source openfda-label` names both versions when openFDA serves version 8 of set 16edd46e and DailyMed lists version 9, in the search header and on the row. The name, index, mechanism and application-type search branches run the same check; none depends on the free-text fallback flag.
2. When DailyMed can't be checked, the search says currency wasn't checked. A publisher dataset date alone is never presented as currency.
3. Monarch `get disease … genes/phenotypes` and `get phenotype … diseases/genes` check entity retirement on nonempty association pages too, not only when the native total is zero.

## Why

Mechanism 5 of the [answer-correctness deep analysis](../records/2026-12-02-answer-correctness-deep-analysis.md), ranked fifth (1 live scenario for 5 units). **The analysis marks it as blocking 1.0 and says to verify Gavreto first**, because the mismatch is live and the check is small. On December 2 openFDA's label search returned Gavreto set 16edd46e at version 8 with dataset date 2026-12-02, while DailyMed listed version 9, published November 23: a nine-day-old newer revision the reply didn't mention. 1358 already names both versions on gets; this ticket extends that to search headers and every route. The analysis's evidence lines: `crates/biomcp-query/src/drug/openfda_label/search.rs:69–76`, `crates/biomcp-query/src/drug/openfda_label/currency.rs:24–51,120–147` and `crates/biomcp-adapters/src/dailymed.rs:69–94`.

The analysis leaves one product question open: how the default interface describes currency on routes with no authority for a current revision. This ticket follows its recommendation, which fits the existing source-fidelity decision: completeness stays relative to the requested lookup or page, a known newer revision is always disclosed, and a route that advertises current data says when currency is unchecked. Making every unqualified get a current-record guarantee would change what the product promises and is Ian's call.

## Proof

- Proof: regression witness on 56f25ca7e: `biomcp --format json --replay tests/replies/drug/label-currency-page search drug --indication Gavreto --source openfda-label --limit 1` gives `complete`, set 16edd46e version 8, and only the notice "Publisher dataset date: 2026-12-02". The analysis ran this on the f7ac21c53 candidate and traced the same path at 56f25ca7e (the scoped branch never sets the fallback flag, and flagged searches compare membership as a Boolean).
- Proof: outside-in CLI and typed-MCP cases from real saved openFDA and DailyMed replies: a known newer DailyMed revision on search, a current set with no warning, and DailyMed unavailable giving "currency not checked". A Monarch case with a retired entity and a nonempty association page.
- Proof: the plan's handoff check, `make ratchets changed-library-tests changed-tool-proofs cases` through `pm job` on the handed-off revision.

## Starts from

- Starts from: `crates/biomcp-adapters/src/openfda_label/search.rs:27,55,62,65`, `crates/biomcp-query/src/drug/openfda_label/search.rs:69,72,76`, `crates/biomcp-query/src/drug/openfda_label/currency.rs:24–51,120–147`, `crates/biomcp-adapters/src/dailymed.rs:69–94`; taught at `docs/cautions.md:347,349,363`. Monarch: `crates/biomcp-query/src/disease/monarch.rs:33–69`, `crates/biomcp-query/src/phenotype/associations.rs:15–41,72–74`. Control: GTR's explicit non-current notice.

## Keeps

- Keeps: 1358's get behavior and its Gavreto, Exkivity and history cases; archive and historical queries, which aren't treated as current queries; one DailyMed listing reused per reply rather than a call per row where the listing is versioned.

## Defers

- Defers: other publishers until a conflict is observed there; each costs a binding and a publisher-specific test, and its benefit is unknown.

## Changes

- Changes: the openFDA label search and currency check, the DailyMed adapter, the Monarch lifecycle check, and their cases.
