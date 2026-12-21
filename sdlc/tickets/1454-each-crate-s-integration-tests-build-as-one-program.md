# 1454 — Each crate's integration tests build as one program

Status: COMPLETE.
Landed: 044516b3cde87038cd8585d7513654b084979b17

## Outcome

Each crate's integration tests build as one test program instead of one per file, so a check links a few programs instead of about 64.

## Why

Ian, 2026-12-10, through Jarvis: Rust links each `tests/*.rs` file as its own program and linking dominates build time across the shared machines (`skills/build-efficiency.md`). Core has about 64 such files across its crates.

## Starts from

- Starts from: the `tests/*.rs` files in each crate and the modules they share; how the Make targets and the case runner name test programs (`--test cases` and others); Relay's warm-cache work.

## Keeps

- Keeps: every test, its name and its filter; every Make target's command line still works or is updated with it.

## Proof

- Proof: the fast check and a full build of the test programs timed before and after on the same machine with the same core count (claim a saving only after measuring); the same test count before and after; the fast check.

- Starts from also: `repos/agents/skills/build-efficiency.md` and ThinkThen ticket 0957 (147 test programs to 19; the Rust stage 857 s to 475 s; test builds 170 s to 53 s).

## Done

- Each crate sets `autotests = false` and lists its programs. Every other `tests/*.rs` file stays where it was and becomes a `#[path]` module of its crate's program: `adapters`, `fetch`, `query`, `types` and `convert_example`. Test names gain the module prefix (`retries::x`), so a filter still selects the same tests by substring.
- Kept separate, for their own command lines: the core crate's `cases` and `tools` runners (`--other-source-value-proof`, `--proofs`) and `ratchets`; the adapter crate's `mapped_refusals` trial runner; and the query crate's `query_refusals` trial runner, which now also holds `collection_refusals`. These are libtest-mimic programs whose trial names (`family/case`) are not Rust paths.
- Shared fixtures load once per program (`support`, `early`, `timing` in fetch, `support` in the conversion example), because clippy refuses one file loaded twice.
- The tests that start their own executable as a child pass the new full names, and the persistence and bundle children must report one passed test, since a filter that matches nothing exits 0.
- `make stress` builds `fetch` and `query`. `scripts/cache_process_load.py` selects a module's tests by exact listed name, since `record::` would also match `bundle::set_record::`.
- A new structural check (ratchets `test_programs`) fails a crate whose `tests/*.rs` file is neither a listed program nor a module of one, a crate without `autotests = false`, or a second libtest program. A branch that adds a test file must add it to its crate's program.
- Test programs across the workspace: 69 before, 10 after.

## Proof

Same build host, 4 cores, every build from a fresh target folder, dependencies and libraries built first, then `cargo test --no-run` timed.

- Five changed crates, interleaved samples in one job (job 828; the host's load average was 13 to 37 throughout): before 79.4 s and 50.9 s wall, 214 and 214 CPU seconds; after 33.1 s and 46.2 s wall, 106 and 121 CPU seconds. Measured saving: about half the CPU time. The wall time falls too, but host load is too noisy to give a single number.
- Whole workspace (jobs 824 before, 825 after, run at the same time): 30.9 s and 32.2 s wall. The unchanged `cases` program sets the critical path, so this ticket claims no wall-time saving for the whole workspace build.
- Test counts, the sum of passed plus ignored over every `test result:` line: adapters 222 = 222, fetch 238 = 238, query 90 = 90, types (schema feature) 294 = 294, conversion example 75 = 75, ratchets 59 before and 60 after (the new structural proof). Nothing failed. The test run of fetch fell from 97 s to 62 s and of types from 62 s to 27 s.
- Clippy (workspace, all targets) passed, and so did `make stress` for `fetch/record` (21 tests, none from `bundle::set_record`) and `cache-process` (1 test).
