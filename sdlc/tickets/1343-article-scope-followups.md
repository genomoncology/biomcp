# 1343 — article-scope-followups

Status: COMPLETE.
Landed: 7703d7dd46724b4fa692b02b658ecd852f9ae1c1

Milestone: 10

## Outcome

The article sources' scope answers from 1287 are consistent and sourced on every route: the four PMC Open Access readers give the same answer for a record with a broken licence field; and each 1287 behaviour is shown through typed MCP as well as the CLI.

## Why

Found in the 1287 review (2026-12-01).

1. When PMC Open Access sends a record with a broken licence field, article text (`crates/biomcp-query/src/article/text.rs:201-207`) and the full-text section (`article/sections/fulltext.rs:71-77`) report `failed` `bad-reply`, while supplements (`supplement.rs:93-110`) and citation evidence (`evidence/text.rs:44-53`) report not-open with `partial`. PM decision (2026-12-01): a broken licence field is a malformed source reply, so all four readers report `failed` `bad-reply`, decided by one shared rule in the PMC adapter (`crates/biomcp-adapters/src/pmc_oa/mod.rs:73-80`).
2. (Moved into 1287 by PM decision 2026-12-01, after gate j51672: withheld references are read only from Semantic Scholar's own elided signal.)
3. None of 1287's new cases has a typed MCP step. 1284, 1286 and 1337 each added typed MCP cases for the same family; do the same here so CLI and typed MCP agreement is shown, not assumed.

## Proof

- Proof: a case with a broken licence field on each of the four readers gives the same `failed` `bad-reply`, failing on the old code for the two that differ; typed MCP steps on 1287's cases agree with the CLI. Semantic Scholar replies stay authored and labelled synthetic (noncommercial terms).

## Starts from

- Starts from: 1287's changes and cases, the files named above.

## Keeps

- Keeps: every 1287 case and assertion.

## Depends on

- Depends on: 1287.
