# 1467 — The commercial level never unlocks a source that bars commercial entities

Status: COMPLETE.
Landed: 6ca4e580fbe188927d3aa15a9983607c31251c7a

## Outcome

A hosted request at the `commercial` level never reaches AlphaGenome, even with the caller's AlphaGenome key; keyed sources whose key is itself a commercial licence, such as OncoKB, still unlock at `commercial`. Needed before any hosted level above restricted, not for 1.0 (hosted stays restricted, Ian 2026-12-10).

## Why

AlphaGenome's terms: the services "aren't available for any commercial entity, even if conducting non-commercial work" (hosting `sdlc/decisions/2026-11-03-hosted-source-terms-review.md:145`). The `commercial` level unlocks any licensed source whose key is present (`crates/biomcp/src/command/hosted_use.rs:74-84`; `docs/configuration.md:204`), so one hosting setting change would offer AlphaGenome to commercial users. Found in the fact check of Jarvis's restricted-mode note (Relay question 881).

## Starts from

- Starts from: `hosted_use.rs::disabled`; AlphaGenome's terms entry in `crates/biomcp-adapters/src/alphagenome/mod.rs`; `docs/configuration.md:204`. Hosting's key catalog mirrors the rule separately.

## Keeps

- Keeps: the restricted level unchanged; OncoKB unlocked at `commercial` with a key; `academic`, local CLI and stdio unchanged.

## Proof

- Proof: a hosted test where a `commercial` request carrying an AlphaGenome key reports AlphaGenome disabled (fails on main), and an OncoKB key still answering; `configuration.md` names the exception; the fast check.