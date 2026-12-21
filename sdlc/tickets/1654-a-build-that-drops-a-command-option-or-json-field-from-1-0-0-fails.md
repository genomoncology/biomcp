# 1654 — A build that drops a command, option or JSON field from 1.0.0 fails

Status: OPEN.

Kind: feature.
Initiative: 1-0-1
Milestone: 1.0.1. Land it first, so every other 1.0.1 ticket runs against it.
Files: tests/compatibility/1.0.0/, tests/compatibility/corrections.json, crates/biomcp/tests/runner/compatibility_1_0.rs, crates/biomcp/tests/runner/help_examples.rs, crates/biomcp/tests/runner/case_main.rs, scripts/check-paths.json, Makefile, release/qualification.md

## Outcome

A 1.0.x build that loses a command, an option or a JSON field that 1.0.0 had fails the landing gate and the release checks.

## Why

Ian, December 21, 2026: 1.1 is where breaking changes go. [A 1.0.x release makes none on purpose](../decisions/does-biomcp-keep-old-names-and-formats-working.md). Today only review would catch one:

- `schema-discovery/help-examples` runs the examples the new build publishes, so an example removed with its command is never missed.
- The schema comparison catches a removed field, but passes any reply whose major number was raised. Its baseline is also cut again at each release.

## Decisions

- Save 1.0.0's own record once, from its release commit 038d01be1, and never regenerate it: the 150 published examples (`site/src/data/help.json`), their saved source replies (`tests/replies/help-examples`), the command reference (`docs/reference/commands.md`) and the reply schemas.
- **Commands and options:** every command, option, short form and accepted value in 1.0.0's reference still exists in the new build.
- **Example calls:** run 1.0.0's examples against the new build with 1.0.0's saved source replies. Each exits as it did, and its JSON holds every field 1.0.0's reply held. Compare field names and value types, not values, order or wording. New fields pass.
- **Schemas:** compare with 1.0.0's, and fail on a raised major number too.
- **Correcting a wrong answer isn't a break.** `corrections.json` lists each one with the field or call, the ticket and the reason, and the release notes name it. An entry that no longer matches anything fails. It starts empty.
- If a fix needs a source reply that 1.0.0 never asked for, add that reply beside the saved ones. Never edit a saved one.
- Markdown isn't compared, because scripts rely on JSON.
- The check stays until 1.1, which starts a new record.

## Starts from

`crates/biomcp/tests/runner/help_examples.rs` already runs published examples from saved replies. `crates/biomcp-types/tests/schemas/compatibility.rs` compares schemas.

## Proof

- The check passes on 1.0.0's code and on main.
- Each of these planted changes fails, naming what is missing: a removed command, a removed option, a removed accepted value, a renamed JSON field, a raised major number. An added field and an added option pass.
- It runs without a network, in the landing gate for any change to the program and in `make full-suite`. `release/qualification.md` lists it.
