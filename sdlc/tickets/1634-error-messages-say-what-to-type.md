# 1634 — Error messages say what to type

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Worth: B, because the newcomer could not tell what to type from the error.
Reported by: [the newcomer test of the released 1.0.0](../records/2026-12-21-newcomer-test-of-1-0-0.md), concerns 3 and 5. The terminal line: the test runs Ian commissioned, sent on December 21, 2026, and checked again on the released 1.0.0.
Found in: 1.0.0.
Files: crates/biomcp-types/src/response/error/messages.rs, crates/biomcp-types/schemas/error.json, crates/biomcp/src/retired.rs, crates/biomcp/src/retired/drug.rs, crates/biomcp/src/output.rs, crates/biomcp/src/view/mod.rs, crates/biomcp/src/saved.rs, crates/biomcp/src/command/saved.rs, crates/biomcp/tests/runner/cli_errors.rs, crates/biomcp/tests/runner/cli_errors/polish.rs, tests/cases/local/refusals-drug-target.yaml, release/notes.md
After: 1633
Depends on: 1633

## Outcome

An error in the terminal tells a person, in plain words and whole sentences, what is wrong and what to type instead, and never contradicts its own code.

## Evidence

Released 1.0.0, 2026-12-21:

- `biomcp get gene` prints "required option missing: add error.option with a value valid_values accepts". Those are fields of the JSON reply, not something to type.
- `biomcp search drug --target BRAF` has the code `usage.retired` and says "not yet supported". Version 0.9.3 accepted `--target`, so it was removed. The reply has no `next` command either.
- `biomcp saved list` prints "expected a supported command with checked arguments Try biomcp help saved." Two sentences run together, and it names neither the wrong word nor the commands that exist. `summary` in `crates/biomcp/src/output.rs` joins the message and the advice with only a space.
- `biomcp get gene BRAF --disable-sources open` prints "biomcp: disabled: Inspect the source outcomes before retrying." The caller turned the source off, so a retry can't help.

## Decisions (PM, 2026-12-21)

- The terminal line and the Markdown view fill in the real option and accepted values: "get gene needs a gene symbol or ID, for example: biomcp get gene BRAF". JSON keeps its code, fields and exit codes.
- In JSON, change a message only where it is wrong. Every message sent with `usage.retired` says the option was removed and what to use now. For `--target`: "BioMCP 1.0 removed --target. Use get protein BRAF chembl to list drugs that act on a protein", with that command in `next`.
- The terminal line puts a full stop after a message that lacks end punctuation.
- When every source a command needed was turned off, the line names the sources and says to leave out `--disable-sources` or change `disable_sources` in the config file.
- `biomcp saved` and `biomcp saved WORD` name the wrong word and list the commands. `saved list` suggests `biomcp saved show`.
- A search for drugs by target is a feature for Ian to decide, not part of this ticket.

## Starts from

`crates/biomcp-types/src/response/error/messages.rs` (`ArgumentMissing`, `DrugTargetSearch`), `crates/biomcp/src/retired.rs`, `crates/biomcp/src/retired/drug.rs`, `crates/biomcp/src/output.rs`, `crates/biomcp/tests/runner/cli_errors/`.

## Keeps

Exit codes, error codes, one line on standard error ([decision](../decisions/where-does-a-failed-command-report.md)), and never repeating text that might hold a key.

## Proof

- Cases for the four commands expect the new wording and fail today.
- A test over every message fails if a terminal line contains `error.option` or `valid_values`, or if a `usage.retired` message says "not yet supported".
- Every command an error suggests parses.
