# 1563 — Preserve LitSense hits on PubMed hydration timeout and fix Boolean article query expansion and strict_pubmed

Status: COMPLETE.
Landed: db3cfbb67e8ca231722e183efb93aef8bad24486

## Problem

Full 12-case held-out Round-2 Gemini 4 Neon evaluations on `6759cf819` uncovered one P1 article bug and two related P2 article-search bugs:

1. **[P1] Single-source `litsense` discards all matched hits and hard-fails when internal PubMed title hydration hits `deadline-exceeded`:** In `crates/biomcp-query/src/article/page.rs:126-135`, when `search article --source litsense` receives valid LitSense hits (e.g. 56 matched sentences/PMIDs) and the secondary PubMed title-enrichment step times out, the entire search returns `status: "failed"` (`isError: true`) and drops all 56 LitSense hits instead of returning `status: "partial"` with the LitSense items intact and noting that PubMed title hydration failed.
2. **[P2] Free-text Boolean `search article --query "..."` fires synchronous `mychem` drug-name expansion on raw multi-clause queries:** `crates/biomcp-types/src/query/article.rs:412-414` + `crates/biomcp-query/src/drug/search_names.rs:540-566` treat raw multi-clause Boolean strings (containing quotes, parentheses, `OR`/`AND`, or many words) as drug-name lookup candidates, burning up to 8 s (~40% of the article search deadline) in `mychem` before querying PubMed/Europe PMC/LitSense.
3. **[P2] PubMed `strict_pubmed()` `disambiguate` followup appends `[Title/Abstract]` to Boolean operators and stop words:** In `crates/biomcp-types/src/query/article.rs:536-561`, building the `disambiguate` suggestion naively appends `[Title/Abstract]` to tokens like `OR` and `of` (producing invalid PubMed syntax such as `OR[Title/Abstract]` and `of[Title/Abstract]`).

## Goal

1. Preserve matched LitSense hits in `crates/biomcp-query/src/article/page.rs` when optional PubMed title hydration fails or times out: return `status: "partial"` with the LitSense results intact and record the failed PubMed hydration source/notice cleanly instead of discarding all hits and returning `status: "failed"`.
2. Skip synchronous `mychem` drug-name expansion on multi-clause / Boolean / quoted / long free-text `search article --query` inputs (only expand genuine short drug-like query terms or explicit `--drug`), preserving valid single-drug query expansion while avoiding wasted 8 s delays on Boolean literature queries.
3. Fix `strict_pubmed()` in `crates/biomcp-types/src/query/article.rs` so Boolean operators (`AND`, `OR`, `NOT`), quoted phrases, parentheses, already-fielded terms (`[...]`), and short connectors are never corrupted into `OR[Title/Abstract]` / `of[Title/Abstract]`.
4. Add focused outside-in tests for all three fixes (including replay proof that LitSense hits survive a PubMed hydration timeout as `status: "partial"` with zero dropped hits) and pass `relay ticket check --fast`.
