# 1634 — Error messages say what to type

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0.
Files: crates/biomcp-types/src/response/error/messages.rs, crates/biomcp-types/schemas/error.json, crates/biomcp/src/retired.rs, crates/biomcp/src/retired/drug.rs, crates/biomcp/src/output.rs, crates/biomcp/src/view/mod.rs, crates/biomcp/tests/runner/cli_errors.rs, crates/biomcp/tests/runner/cli_errors/polish.rs, tests/cases/local/refusals-drug-target.yaml, release/notes.md
After: biomcp-redux/1633
Depends on: 1633

## Outcome

An error in the terminal tells a person, in plain words, what is wrong and what to type instead, and never contradicts its own code.

## Evidence

Released 1.0.0, 2026-12-21:

- `biomcp get gene` prints "required option missing: add error.option with a value valid_values accepts". Those are fields of the JSON reply, not something to type.
- `biomcp search drug --target BRAF` has the code `usage.retired` and says "not yet supported". Version 0.9.3 accepted `--target`, so it was removed. The reply has no `next` command either.

## Decisions (PM, 2026-12-21)

- The terminal line and the Markdown view fill in the real option and accepted values: "get gene needs a gene symbol or ID, for example: biomcp get gene BRAF". JSON keeps its code, fields and exit codes.
- In JSON, change a message only where it is wrong. Every message sent with `usage.retired` says the option was removed and what to use now. For `--target`: "BioMCP 1.0 removed --target. Use get protein BRAF chembl to list drugs that act on a protein", with that command in `next`.
- A search for drugs by target is a feature for Ian to decide, not part of this ticket.

## Starts from

`crates/biomcp-types/src/response/error/messages.rs` (`ArgumentMissing`, `DrugTargetSearch`), `crates/biomcp/src/retired.rs`, `crates/biomcp/src/retired/drug.rs`, `crates/biomcp/src/output.rs`, `crates/biomcp/tests/runner/cli_errors/`.

## Keeps

Exit codes, error codes, and never repeating text that might hold a key.

## Proof

- Cases for both commands expect the new wording and fail today.
- A test over every message fails if a terminal line contains `error.option` or `valid_values`, or if a `usage.retired` message says "not yet supported".
- Every command an error suggests parses.
