# 1504 — A cache held by another BioMCP process says busy, retry shortly

Status: OPEN.

## Outcome

When BioMCP refuses because another BioMCP process holds the cache or its setup lock past the open limit, the error says so and tells the caller to retry shortly. It no longer tells them to check their local configuration. The wait for another process's cache setup comes out of the command's own time budget, not a separate fixed limit.

## Why

1503's review: several command-line calls started at once on a fresh install with a slow disk can see one process hold the setup lock past 5 s while it sets up. The others then get `local.failure` with "Check the local configuration, cache or recording before retrying", and only `local_error: "busy"` in the JSON hints at the real cause. An agent reading the message would look for a configuration problem that doesn't exist. The review also found that the first setup step reuses one lock wait for two transactions, so in the worst case it can wait about 10 s.

## Starts from

`crates/biomcp-fetch/src/cache.rs` (open limit, setup lock, first setup step), the error text for the `busy` local error in core's error envelope and CLI, and 1503's Report and tests.

## Keeps

`busy` returned only for a real holder (1503); ownership checks before any change; no transaction retried whole; the error schema's codes.

## Proof

A test where a second process meets a held setup lock: its message names the holder and says to retry, and its total wait stays inside the command's budget. The first setup step's worst-case wait is bounded once, not twice. The fast check.
