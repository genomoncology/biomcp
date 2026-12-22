# 1654 — A build that drops a command, option or JSON field from 1.0.0 fails

Status: COMPLETE.
Landed: 2952aeb5661e3fa61ed8cefafeede760b8531fe2

Kind: feature.
Initiative: 1-0-1
Milestone: 1.0.1. Land it first, so every other 1.0.1 ticket runs against it.
Worth: A, because Ian said a 1.0.x release breaks nothing.
Files: tests/compatibility/1.0.0/, crates/biomcp-types/tests/schemas/release.rs, crates/biomcp-types/tests/schemas/compatibility.rs, crates/biomcp/tests/runner/compatibility_1_0.rs, crates/biomcp/tests/runner/case_main.rs, scripts/schema_release.py, scripts/check-paths.json, Makefile, release/qualification.md

## Outcome

A 1.0.x build that loses a command, an option or a JSON field that 1.0.0 had fails the landing gate and the release checks. So does one that would stop a copy of 1.0.0 on the same computer from working.

## Why

Ian, December 21, 2026: 1.1 is where breaking changes go. [A 1.0.x release makes none on purpose](../decisions/does-biomcp-keep-old-names-and-formats-working.md). Today only review would catch one. The schema comparison catches a removed field, but it passes any reply whose major number was raised, its baseline is cut again at each release, and it runs only for a release.

On the shared cache, seen on December 21, 2026: a build that knows query tables version 6 exits 5 after 1.0.0, which writes version 7, has used the same cache folder. 1.0.0 fails the same way when the file is marked version 8. Both versions use the same file, because the version went from 6 to 7 without a new file name. 1.0.0 is public and can't be changed.

## Decisions

This is the smallest check that keeps the promise.

- Save 1.0.0's reply schemas and its command reference (`docs/reference/commands.md`) once, from its release commit 038d01be1, and never regenerate them.
- **Schemas:** the existing comparison (`BIOMCP_SCHEMA_BASELINE`) runs against them in the landing gate, and there it also fails on a raised major number.
- **Commands and options:** every command, option, short form and listed value in 1.0.0's reference still exists in the new build's.
- **Cache:** 1.0.0 has cache version 10, query version 7 and the file `cache-1-5.sqlite`. A test fails if either number changes while the file name doesn't. Raising one means a new file name, and the existing transfer between file names (`crates/biomcp/src/paths.rs`) carries the downloaded source files over.
- **Correcting a wrong answer isn't a break.** None of today's 1.0.1 tickets removes a field, so there is no list of exceptions. The first ticket that needs one adds it, with Ian's yes.
- No replay of example calls. Add one if a break gets past these checks.
- The check stays until 1.1, which starts a new record.

## Proof

- The check passes on 1.0.0's code and on main.
- Each of these planted changes fails, naming what is missing: a removed command, a removed option, a removed listed value, a renamed JSON field, a raised major number, and a raised cache or query version with the old file name. An added field and an added option pass.
- It runs without a network, in the landing gate for any change to the program and in `make full-suite`. `release/qualification.md` lists it.

## Report

**What it is.** `make compatibility-check` compares this build with `tests/compatibility/1.0.0/`, copied byte for byte from commit 038d01be1. It is one stage that runs for every landing and handoff, whatever the paths, and in `make full-suite`. It needs no network once dependencies are built. `release/qualification.md` lists it.

- **JSON fields:** the existing comparison, with 1.0.0's schemas as the baseline, no reviews, and a new `--same-major` option that also refuses a raised major number. It covers command arguments too, such as the sources `--source` accepts. The comparison now names a removed field or value; before, it named only the place. It leaves out the wording of error messages, which 1634, 1638 and 1639 change. The release comparison still wants a review for that.
- **Commands and options:** a test compares the reference the program's own grammar prints with 1.0.0's.
- **Cache:** a test puts down a `cache-1-5.sqlite`, asks which file this build opens, and fails if it is that one while the versions aren't 10 and 7.

**Differences from the ticket's file list.** There is no `compatibility_1_0.rs` and no change to `case_main.rs`. The landing gate narrows the cases by path, so a check there needs an exception to run every time. A stage of its own doesn't. The Rust half is `crates/biomcp/src/grammar/compatibility.rs`. `scripts/check-paths.json` is unchanged, because a path no rule names, such as the saved records, already runs everything.

**For the first ticket that raises a cache version.** A new number in the file name isn't enough. `paths::cache` opens an older file when one exists, so a build with version 8 and the name `cache-1-6.sqlite` would still open 1.0.0's `cache-1-5.sqlite` and lock 1.0.0 out. The check catches that. That ticket must stop `paths::cache` from choosing the old file while still transferring from it.

**Also checked.** The reference's lists of argument and section names count as listed, so renaming a positional argument's label fails too.

**Cost.** The schema comparison took 28 seconds in the first run and up to 93 seconds when the machine was busy. Every landing runs it.

**Planted changes**, on commit 60d8b2526, each put back afterwards:

| Change | Result | What it said |
| --- | --- | --- |
| None, on this branch | passes | |
| 1.0.0's own code | passes | |
| `health` command removed | fails | `biomcp health` and its options |
| `key` command removed | fails | `biomcp key` and its options |
| `serve --saved-folder` renamed | fails | `biomcp serve --saved-folder` |
| `md` removed from `--format` | fails | `biomcp --format md`, and the same for each command |
| `icite` removed from the citation sources | fails | `removed values ["icite"]` at the `source` argument |
| Grant page `hint` renamed in JSON | fails | `grant-page: removed /result/hint` |
| `biomcp.grant-page/2` raised to 3 | fails | `biomcp.grant-page/2 became biomcp.grant-page/3` |
| Cache version 11, same file | fails | versions (11, 7), 1.0.0 reads only (10, 7) |
| Query version 8, same file | fails | versions (10, 8), 1.0.0 reads only (10, 7) |
| Query version 8, new file name | passes | |
| JSON field added | passes | schema comparison only |
| Option added | passes | |
| Error message added and another reworded | passes | refused until review fixed it |

These ran as two jobs, named in the handoff. The first is marked failed because its added-field step used a Python too old to run the script. The second reran that step and passed.
