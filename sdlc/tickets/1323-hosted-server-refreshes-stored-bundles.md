# 1323 — hosted-server-refreshes-stored-bundles

Status: COMPLETE.
Landed: 5159e8ce221d0453446acab0508272a88aebad86

Milestone: 10

Depends on: 1275

## Outcome

In hosted mode the server refreshes its own stored bundles on a schedule, using the existing sync code, for an allow-list of hosted sources only: the eight bundles baked into the hosted image plus the WHO and other stored sources that hosted mode fetches on first read. Callers never trigger it and still can't sync. Readers keep reading the old snapshot while a refresh replaces it. When a refresh fails, the server keeps the last good copy, replies state that copy's date, and the failure is reported in a form hosting can alarm on. Sources hosted mode excludes (DDInter, WHO-PQ, WHO-IVD) are never fetched by the refresh. The interval is a configurable setting whose default comes from each source's refresh period.

## Why

The live hosted HGNC copy dates from 2026-11-03: hosted mode never refreshes a stored copy (`crates/biomcp-fetch/src/data_age.rs`, `past_refresh`: "A hosted server serves a pinned snapshot its callers cannot refresh"), and the baked image was never rebuilt. Ian asked about stale hosted data; the coordinator filed this for the 1.0 batch (2026-11-30).

## Proof

- Proof: Outside-in cases on a hosted store: (a) a bundle past its refresh period is refreshed by the server's schedule without any caller request and replies then carry the new date; (b) a refresh whose download fails leaves the previous copy readable, replies state its date, and the failure is reported in the server's alarmable form; (c) an excluded source (DDInter, WHO-PQ, WHO-IVD) is never fetched; (d) a caller's sync request is still refused; (e) a read during replacement gets a whole snapshot, old or new, never a mix.

## Starts from

- Starts from: 1275's kept-file rule (a file keeps its original download date and is reused only within the source's refresh period) in `crates/biomcp-fetch/src/bundle/` (`download.rs`, `download_part.rs`, `set.rs`); `crates/biomcp/src/command/sync.rs`; `crates/biomcp-fetch/src/data_age.rs`; hosted refusals in `crates/biomcp/src/command/mcp_policy.rs`; the hosted source exclusions in the source declarations.

## Keeps

- Keeps: callers can't sync in hosted mode and hosted replies offer no sync step; excluded sources stay unfetchable in hosted mode; every size and time limit; local (non-hosted) sync behavior unchanged.

## Defers

- Defers: turning the schedule on in the hosted deployment, the alarm itself and the hosting docs go to the hosting team after this lands (coordinator handles the handoff).

## Changes

- Changes: `crates/biomcp-fetch/src/bundle/`, `crates/biomcp/src/command/` (serve and sync), `docs/configuration.md`, sync and hosted cases.
