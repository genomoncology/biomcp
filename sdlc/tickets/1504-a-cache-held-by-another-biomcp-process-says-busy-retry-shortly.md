# 1504 — A cache held by another BioMCP process says busy, retry shortly

Status: COMPLETE.
Landed: 5c8a1afe46ab980ed58fafbb546ebc293161145a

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

## Report

### What changed

- **Message.** When opening the cache returns `busy`, the error envelope's message is now "another BioMCP process is using the cache. Retry shortly." (`ErrorMessage::CacheBusy`, set in `crates/biomcp/src/command/local.rs`). The CLI's stderr line is `biomcp: local.failure: another BioMCP process is using the cache. Retry shortly.`, without the old advice to check the local configuration (`crates/biomcp/src/output.rs`). MCP replies carry the same envelope. The code (`local.failure`), exit code 5, `local_error: "busy"` and the envelope's shape are unchanged. The error schema lists each fixed message in its `message` pattern, so `crates/biomcp-types/schemas/error.json` gains this one alternative; nothing else in any schema changes.
- **Budget.** The open's wait for another process is now the command budget (`command_timeout_seconds`, 20 s by default), not a fixed 5 s (`FetchConfig::cache_wait`, set in `crates/biomcp/src/config.rs`). A transport opened for one command (`crates/biomcp/src/command/transport.rs`) takes the time its open spent before it could start its own setup out of every deadline it starts (`Fetch::charging_cache_wait`, `bounded_budget` in `crates/biomcp-fetch/src/lib.rs`). A server's transport outlives its open, so it waits within the same budget but charges nothing. Only the wait for another process is charged, measured from the start of the open to the moment the setup lock is held; the open's own setup writes are not, so a slow disk does not shrink the command's time (1503). Case caches keep the fixed 5 s wait.
- **One bound.** The first setup step's read transaction and write transaction each waited up to the whole remaining limit, about 10 s at worst. The write now waits only for what the read left (`Cache::initialize` in `crates/biomcp-fetch/src/cache/schema.rs`).
- Docs: the local failure troubleshooting page has a section for the new message; `docs/configuration.md` says the cache wait comes out of `command_timeout_seconds`.

### Proof

- `cache-resilience/held-cache-setup-says-busy-retry-shortly` (`crates/biomcp/tests/runner/cache_contention/held_setup.rs`): the test holds the cache's setup lock, and a second process, the CLI and then a stdio MCP server, meets it. Both reply `local.failure` with the new message and `local_error: "busy"`, the CLI's stderr is the one retry line, and the CLI reply passes the error schema. Red at `3f5340035` (job m5:968): the old message and advice, after 8 s against a one-second budget.
- `a_held_setup_lock_past_the_command_budget_is_busy_at_once` (`crates/biomcp-fetch/tests/cache.rs`): with the budget spent and the setup lock held, `Fetch::open` returns `busy` without waiting, in 1503's zero-deadline style.
- `the_wait_for_another_process_setup_comes_out_of_the_command_budget`: the holder lets go 200 ms after the open has created the cache file, and the open's clock started before that, so the open waited at least 200 ms on any machine; the command deadline it then starts has at most the budget less 200 ms left. No upper time limit is asserted.
- The single bound for the first setup step has no timing test: forcing both transactions to wait needs a holder that lets go at a chosen moment. It is checked by reading the code.
- Job m5:970 at `0931717d8`: format, the test-wait audit, the docs check, Clippy on the fetch, types and core crates with all targets, the error schema generation check, the fetch cache tests (inner 13, integration 39), the `cache-resilience/` trials (22) and the ratchets all passed.

### Review fix

An MCP server that started while another process held the cache reopens it inside each call (`Recovery::snapshot` in `crates/biomcp/src/mcp.rs`), one call at a time. With the open's wait now the whole command budget, each queued call waited its turn and then a full budget of its own, so the fifth of five calls answered after five budgets. The reopen now waits only for what is left of the calling call, read after its turn at the reopen lock (`config::fetch_within`), and the call that reopened pays for that wait in its deadlines. `key check` opens a transport for one command too, and now charges its wait the same way. Test: `cache-resilience/held-cache-setup-keeps-each-mcp-call-in-its-budget` sends five calls to such a server with a 2 s budget; they must all answer within one budget plus a machine-scaled margin, where the change before this fix takes about 10 s.
