# 1640 — Two BioMCP versions can share a computer without a cache error

Status: WITHDRAWN.

Reason: Set aside in [ideas](../ideas.md), December 22, 2026: no released version can cause it, and 1654 guards it.
Kind: bug.
Milestone: 1.0.1. Land it before anything in 1.0.1 raises a cache version number.
Found in: 1.0.0.
Files: crates/biomcp-fetch/src/cache.rs, crates/biomcp-fetch/src/cache/schema.rs, crates/biomcp-query/src/store/mod.rs, crates/biomcp/src/paths.rs, crates/biomcp/src/command/local.rs, crates/biomcp-types/src/response/error/messages.rs, crates/biomcp-types/schemas/error.json, crates/biomcp/tests/runner/store_coexistence.rs, site/src/content/docs/troubleshooting/local-failure.mdx, release/notes.md

## Outcome

Two BioMCP versions on one computer keep working. If a cache was written by a newer BioMCP, the error says exactly that and what to do.

## Evidence

An older program stops working once a newer one has used the shared cache folder. Seen 2026-12-21 with two real builds, using an empty cache folder:

1. Released 1.0.0 (commit e543b6b78) runs `search trial --condition melanoma --limit 2`. It works, and marks the cache's query tables version 7.
2. A build from December 9 (cc7514d4c, which also calls itself 1.0.0 and knows version 6) runs `get gene BRAF`. It exits 5: "local configuration, cache or recording failed", `local_error` `version`.

Released 1.0.0 fails the same way when the file is marked version 8, as a later release would mark it. `get gene`, `health`, `health --offline` and `store clean` all fail. The reply has no path, no cause and no `next`.

The other direction works: a newer program clears the older tables and carries on. So upgrading is safe. The trouble comes when two copies share a computer, such as the Claude Desktop extension and the command line, and one is updated first.

The [local.failure page](../../site/src/content/docs/troubleshooting/local-failure.mdx) doesn't list this cause, and its check, `biomcp --offline health`, fails in this state too.

## Cause

- `needs_setup` in `crates/biomcp-fetch/src/cache/schema.rs` returns `CacheError::Version` for any newer table version, and both versions use the same file, `cache-1-5.sqlite`. The query version went from 6 to 7 without a new file name.
- `startup` in `crates/biomcp/src/command/local.rs` gives that error the general message. Only a damaged or busy cache gets its own.
- `startup_for_action` in the same file lets `store clean` run without the cache only when the file is damaged.

## Decisions (PM, 2026-12-21)

- 1.0.0 is public and can't be changed. From now on, raising `VERSION` in `crates/biomcp-fetch/src/cache.rs` or `crates/biomcp-query/src/store/mod.rs` also changes the cache file's name, so 1.0.0 keeps its own file. The existing transfer between file names (`crates/biomcp/src/paths.rs`) carries the downloaded source files over.
- The message says a newer BioMCP wrote this cache, and to update this copy or set `XDG_CACHE_HOME` to another folder. It gives the path on the command line, but not over MCP, as for a damaged file.
- `store clean` runs in this state, cleans what it safely can and says it left the newer file alone. It never deletes or changes that file.
- Add the cause and the fix to the local.failure page.

## Keeps

An older cache is still rebuilt with its notice, and damaged and busy caches still answer as today. A newer file is never changed.

## Proof

- A runner test marks each table owner's version one higher and runs `get gene`, `health --offline` and `store clean`. The first two give the new message, `store clean` exits 0, and the file's bytes don't change. It fails today.
- A test holds the released numbers (cache 10, query 7, file `cache-1-5.sqlite`) and fails if either number changes while the file name doesn't.
