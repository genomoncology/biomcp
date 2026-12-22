# 1654 — A build that drops a command, option or JSON field from 1.0.0 fails

Status: OPEN.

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
