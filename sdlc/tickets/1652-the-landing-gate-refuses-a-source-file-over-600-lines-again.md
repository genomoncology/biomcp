# 1652 — The landing gate refuses a source file over 600 lines again

Status: WITHDRAWN.

Reason: Set aside in [ideas](../ideas.md), December 22, 2026: a check on our own code; first in 1.1.

Small fix
Milestone: 1.0.1.
Files: crates/biomcp/tests/ratchets/source.rs, crates/biomcp/tests/ratchets/source_files.rs, crates/biomcp/tests/ratchets/proof.rs, crates/biomcp/tests/ratchets/file_size_ceilings.txt, sdlc/planning/rust-standards.md, sdlc/decisions/how-are-code-limits-enforced.md

## Outcome

The landing gate refuses any Rust file over 600 lines that isn't a test. The files already over are listed with their size and may only shrink.

## Why

Ian wants no giant files, and [the code limits](../decisions/how-are-code-limits-enforced.md) say so. The check was removed on December 15, 2026, in commit `f51d77b28`, which made the quick checks faster. Files have grown past the limit since.

## The files over it

Non-test files under `crates/*/src` on December 21, 2026:

| Lines | File |
| --- | --- |
| 863 | `crates/biomcp-types/src/drug/query.rs` |
| 809 | `crates/biomcp/src/grammar/errors.rs` |
| 747 | `crates/biomcp-query/src/drug/aliases/named_get.rs` |
| 730 | `crates/biomcp-query/src/drug/search_names.rs` |
| 665 | `crates/biomcp-types/src/drug/search.rs` |
| 637 | `crates/biomcp/src/grammar/reference.rs` |
| 629 | `crates/biomcp-types/src/query/article.rs` |
| 625 | `crates/biomcp-query/src/drug/label_choice.rs` |
| 616 | `crates/biomcp-fetch/src/lib.rs` |
| 612 | `crates/biomcp-fetch/src/request.rs` |
| 611 | `crates/biomcp-query/src/drug/resolve/named.rs` |
| 611 | `crates/biomcp-query/src/article/page.rs` |
| 609 | `crates/biomcp-fetch/src/cache.rs` |
| 603 | `crates/biomcp-query/src/drug.rs` |
| 602 | `crates/biomcp-query/src/article/text.rs` |
| 601 | `crates/biomcp/src/config.rs` |
| 601 | `crates/biomcp/src/command.rs` |

## Decisions

- Record each listed file's size again when this lands, because other tickets may have changed it.
- A listed file may not grow. One that shrinks lowers its number in the same change, and one that reaches 600 leaves the list. Nothing is ever added.
- Nobody splits a file just to pass. That happens when a ticket works in it.
- Tests are left out, wherever they sit. The 300-line adapter limit stays as it is.
- The check reads line counts only, so the quick checks stay quick.
- Update the two pages above to say that the check is back.

## Proof

Planted trees show four results: a new 601-line file is refused, a listed file one line longer is refused, a listed file at its number passes, and a 601-line test file passes. The first two pass today. The gate passes on main.
