# 1546 — Fix Windows path assertions and Linux ETXTBSY race in runner tests

Status: COMPLETE.
Landed: f88bac16dbcceea94d91f9f97b3559587953990f

## Outcome

All five release-qualification platforms (Linux x86_64/ARM64, macOS Intel/ARM64, and Windows x86_64) pass the installed `cases` suite without Windows path-separator/escaping mismatches or transient Linux `ETXTBSY` spawn errors.

## Why

The 1.0 five-platform `release.yml` rehearsal on `51fe9e3bbae412946f364e6d05cd267125affad2` caught four test-only failures (zero product defects):

1. `store-clean/damaged-active-cache` (`crates/biomcp/tests/runner/store_clean.rs`): `active()` built the expected path via `env.root().join("cache/biomcp/cache-...")` with forward slashes, which did not equal the OS-native backslash path returned in `cache_path` on Windows.
2. `cli-errors/config-file-path` and `cli-errors/skill-install-path` (`crates/biomcp/tests/runner/cli_errors/polish.rs`): product stderr intentionally formats paths with `{path:?}` (which escapes backslashes on Windows), while the test asserted raw `stderr.contains(path)`.
3. `housekeeping/config-survives-symlink-upgrade` (`crates/biomcp/tests/runner/housekeeping_path.rs`): on multi-threaded Linux test runs, `fs::copy` of the executable immediately followed by spawning it can race with sibling threads calling `fork()` and fail with `Text file busy (os error 26)` (`ETXTBSY`).

## Decisions

- PM decision (2026-12-15): Fix all four issues strictly inside the three runner test files with zero product or schema changes:
  - Build `active()` with chained `.join("cache").join("biomcp").join(...)` so path separators match the platform natively.
  - Assert `format!("{:?}", Path::new(path))` (or `path` / Debug-escaped `path`) on stderr in `cli_errors/polish.rs` so Windows backslashes match `{path:?}` formatting.
  - In `housekeeping_path.rs`, prefer `fs::hard_link` (falling back to `fs::copy`) and retry transient `ErrorKind::ExecutableFileBusy` (`ETXTBSY`) on spawn.

## Starts from

- `crates/biomcp/tests/runner/store_clean.rs`
- `crates/biomcp/tests/runner/cli_errors/polish.rs`
- `crates/biomcp/tests/runner/housekeeping_path.rs`

## Keeps

All existing store cleanup, CLI error guidance, and symlink-upgrade assertions; zero changes to product code or schemas.

## Proof

`handoff-check` passes cleanly on the branch, and the five-platform `release.yml` rehearsal passes across Linux x86_64, Linux ARM64, macOS Intel, macOS ARM64, and Windows x86_64.

## Defers

None — blocks 1.0 Windows publication.
