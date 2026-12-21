# 1434 — label-history-refusals-and-limits

Status: COMPLETE.
Landed: 64822cfb1a8c124ef2f20764375d27d578de6fd5

## Outcome

Three drug label replies stop costing agents calls: (1) a label-history request that gives search text but no label section is answered with an error that names `label_section` as the missing option and a `next` step that is the same label-history call, never a switch to the current label; (2) giving `section_limit` on a label-history search does not change the search method, and when a requested limit is reduced the reply carries a notice that says so and why a page stopped early; (3) an `absent` reply for a human brand name carries the veterinary-label notice only when the name is known to be a veterinary product.

## Why

The [2026-12-09 spot check](../records/2026-12-09-terra-spot-check.md) (faults 1, 3 and 5) saw one agent lose five calls to (1), a second read oldest-first and miss the answer because of (2), and four withdrawn human oncology brands (Pepaxto, Exkivity, Truseltiq, Aliqopa) answered with a veterinary notice. No reply gave a wrong fact; each made the next call harder to choose. Ian, 2026-11-11: 1.0 is not published until agent tooling is right.

## Starts from

- Starts from: the `history` function in `crates/biomcp/src/grammar/conflicts.rs`, the usage messages in `crates/biomcp-types/src/response/error/messages.rs`, the label-history reader and its paging in `crates/biomcp-query/src/drug/`, and `crates/biomcp-query/src/route_scope.rs`. The exact calls and replies are in the record.

## Keeps

- Keeps: statuses stay honest (`partial` when versions remain unread); the reply with neither text nor section keeps its current clear message; the per-call time and size bounds are not raised.

## Proof

- Proof: saved-reply cases for the three calls quoted in the record (Opzelura history with `find` and no `label_section`; NDA022363 history for "myasthenia gravis" with `section_limit` 30; Pepaxto label `indications_and_usage`), each failing on main; the landing gate.