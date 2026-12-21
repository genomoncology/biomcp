# 1307 — one-cache-admission-policy

Status: COMPLETE.
Landed: 8da68e8a5f781133ef505923ab2b44573f365271

Milestone: 10

Depends on: 1280

## Outcome

The cache admission test is defined once with one policy.

## Why

Finding F24 (duplicated mapping) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- A cache admission test is written in 11 places with two policies. Pick the policy the docs state and record it in the ticket.

## Policy

[Keep pages whose every record was refused out of the cache](0496-cache-admission-refused-pages.md) defines page admission. A page that passes its request and protocol checks may enter the reply cache when the publisher returned zero native rows or at least one row has an accepted identity. A mixed page still returns its refusals. A page containing only refused rows is read again on the next call.

ChEMBL search, indications, mechanisms and cells, cBioPortal recurrence mutations, molecular profiles and sample lists, Cellosaurus candidates, MyChem pages, Monarch associations and SEER statistics already used this rule. GWAS association discovery, Monarch phenotype search and cBioPortal study samples, mutations and structural variants instead required every row to have an accepted identity. They now use the shared rule after their existing request checks. A Monarch page carrying a foreign ontology ID remains ineligible for caching even without a namespace field.

[Checked reply caching](0011-checked-reply-cache.md) owns transport status, storage and stale fallback. [Source snapshot reuse](0794-reuse-only-whole-source-snapshots.md) applies to saved query pools and keeps incomplete observations available by explicit ID only. Exact-record and source-specific scope checks still apply.

## Proof

- Proof: A unit test of the shared admission function; existing cases pass; the copies are gone.

## Starts from

- Starts from: find the copies with grep in `crates/biomcp-fetch/` and the adapters.

## Keeps

- Keeps: Cached data stays valid.

## Defers

- Defers: nothing.

## Changes

- Changes: cache admission call sites.
