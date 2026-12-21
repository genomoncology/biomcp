# 1426 — drug-names-never-usage-errors

Status: COMPLETE.
Landed: b739b91e8806a265c2520155eb3d1e2cdea87fc0

Milestone: 10

## Outcome

A plain drug name, code or class word never gets a usage error: `get drug RG7204`, `JNJ-54767414`, `statin`, `Excedrin PM` answer `absent` with what was tried, or `partial` with candidates, and the retry-by-other-names path still works. A typed name containing "with" (`Tylenol with Codeine`) splits into ingredients only when each part is itself an ingredient, so a brand is never called an ingredient. Search queries carry the resolved drug, not typed text, so a command that skips the resolver cannot compile, keeping one reviewed escape for exact-term searches. The Gavreto label case again proves one DailyMed lookup is shared across two product names (Cladribine and Mavenclad), or a separate case does.

## Why

The second 1420 review (Ian's ruling: no usage errors for a plain drug name; the 1420 outcome that a command cannot send an unchecked name) left these open; `sdlc/records/1420/resolver-design.md` "Second review".

## Proof

- Proof: saved-reply cases for each named input, failing on main; a compile-fail or lint test for a command that builds a drug search from typed text; the live sweep; `make landing-gate`.

## Starts from

- Starts from: `crates/biomcp-query/src/drug/resolve/named.rs` (`unresolved`) and the search query types in `biomcp-types`.
