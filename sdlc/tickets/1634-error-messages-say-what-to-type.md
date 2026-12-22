# 1634 — Error messages say what to type

Status: COMPLETE.
Landed: b3234f1519ba9991f7b5891b63d44c12c0f83a81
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

## Report

**The four commands**, as printed on standard error. Exit codes, error codes and the full JSON reply on standard output stay as they were.

| Command | 1.0.0 | Now |
| --- | --- | --- |
| `biomcp get gene` | `biomcp: usage.arguments: required option missing: add error.option with a value valid_values accepts Try biomcp help get gene.` | `biomcp: usage.arguments: get gene needs a gene symbol or ID, for example: biomcp get gene BRAF. Try biomcp help get gene.` |
| `biomcp search drug --target BRAF` | `biomcp: usage.retired: drug search filter --target is not yet supported; use get protein <ID> chembl to list ChEMBL mechanisms acting on a protein or set of proteins. Run biomcp help for accepted commands and options.` | `biomcp: usage.retired: BioMCP 1.0 removed --target. Use get protein BRAF chembl to list drugs that act on a protein. Try biomcp get protein BRAF chembl.` |
| `biomcp saved list` | `biomcp: usage.arguments: expected a supported command with checked arguments Try biomcp help saved.` | `biomcp: usage.arguments: biomcp saved list is not a command. The saved commands are show, changed, export, note, delete, list add, list remove. Try biomcp saved show.` |
| `biomcp get gene BRAF --disable-sources open` | `biomcp: disabled: Inspect the source outcomes before retrying.` | `biomcp: disabled: Every source this command needs is turned off: hgnc. Leave out --disable-sources, or change disable_sources in the config file.` |

**What changed**

- `crates/biomcp/src/plain.rs` holds the wording for the terminal line and the Markdown view. `summary` in `output.rs` calls it, and `view/mod.rs` calls it once.
- `crates/biomcp/src/saved_words.rs` names the wrong saved word and the commands. In JSON the reply keeps its code and message, and now also fills the existing `option` and `valid_values`. A word not shaped like a command is not repeated.
- `retired/next.rs` offers `get protein ID chembl` for `--target ID` and `gene drugs ID`.
- Eighteen messages sent with `usage.retired` said "not yet supported", "deferred" or "unproven", or named the wrong thing. New messages say what 1.0 removed and what to use. The old ones stay in the schema, so it only grew. The schema baseline was cut again for the added messages, as the schema script asks.

**Judgment calls for review**

- Other retired messages, such as `use: --since`, are not wrong, so JSON keeps them. The terminal line and Markdown view turn them into sentences: "BioMCP 1.0 removed this. Use --since."
- JSON messages are fixed text that never repeats input, so the `--target` message in JSON says `get protein <ID> chembl`. `next` holds the exact command, and the terminal line fills it in.
- A long list of values shows the first 20 and how many more. JSON has them all.
- The site's three examples of these errors, and the save-rules example, show the new lines, because the site build compares them with this build. They differ from what the published 1.0.0 prints until 1.0.1 is out.

**Proof**

- On main's code (902857256), the new checks failed: 12 of 12 `cli-errors/plain-*` checks, for example `printed: biomcp: disabled: Inspect the source outcomes before retrying.`
- `cli-errors/plain-*` compares whole lines. `cli-errors/wording-*` goes over every message. `cli-errors/suggests-*` runs every command a message gives, offline, and fails if it is refused.

**Checks on 36e917e3e**, through the quick fix loop. Only this section came after it.

- Passed: `cli-errors` (73), `retired` (13), `refusals` (65), `saved` (19), `guidance` (13), the structure ratchets (7), lint, format, and the check that saved schemas match the types.
- An earlier run of every case, before the last fixes, passed 2,092 of 2,094. One failure was a reply 2 bytes over its limit, fixed by a shorter message. The other, `drug/get-refusals`, ran out of network ports on the build machine and passes in the `refusals` run above.
- Not run: the handoff check. The PM cancelled it (m5:4323) because full checks now run once on several merged tickets. The compatibility check from 1654 has not run on this branch either, and the site build has not run as a whole.
- Ticket 1630 had not landed at handoff, so main needed no merge. Tickets 1638 and 1639 also change the schema baseline, so whoever lands second cuts it again.

**Changed in review**

- `biomcp saved` now names words only up to the first wrong one, and only words of letters and hyphens, at most 20 characters. Before, `saved KEY` and `saved set-key KEY` printed the key.
- `biomcp saved note`, and any other incomplete command with the same general message, now reads "the command is incomplete, or part of it is not accepted" instead of "expected a supported command with checked arguments". JSON is unchanged.
- Passed after the change: `cli-errors`, `saved` (20), `refusals` (65), `retired` (13), the structure ratchets (7), lint for the `biomcp` crate, and format.
