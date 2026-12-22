# 1641 — The one-line error in a terminal reads as sentences and gives the real reason

Status: WITHDRAWN.

Reason: Joined into 1634.
Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0.
Files: crates/biomcp/src/output.rs, crates/biomcp-types/src/response/error/messages.rs, crates/biomcp-types/schemas/error.json, crates/biomcp/src/exit.rs, crates/biomcp/src/saved.rs, crates/biomcp/src/command/saved.rs, crates/biomcp/tests/runner/cli_errors.rs, crates/biomcp/tests/runner/cli_errors/polish.rs, docs/reference/commands.md, site/src/content/docs/reference/error-codes.md, site/src/content/docs/reference/commands/help-exit.md, site/src/data/help.json, release/notes.md
After: 1634
Depends on: 1634

## Outcome

The one-line error a terminal shows reads as sentences, gives the real reason and suggests something that can work.

1634 rewrites the message texts. This ticket covers how the line is put together, and one message 1634 doesn't name.

## Evidence

Released 1.0.0 (commit e543b6b78), 2026-12-21. The code is the same on main bc81c1987.

| Command | Line on standard error | Problem |
| --- | --- | --- |
| `biomcp saved list` | "expected a supported command with checked arguments Try biomcp help saved." | No full stop between the two sentences. Any message without its own full stop does this, `local.failure` included |
| `biomcp get gene BRAF --disable-sources open` | "biomcp: disabled: Inspect the source outcomes before retrying." | The caller turned the source off, so a retry can't help, and the line doesn't name the source or the setting |
| `biomcp get gene zzzznotagene` | "biomcp: result.absent: …" | `biomcp help exit` lists the error codes, and neither `result.absent` nor `disabled` is there |
| `biomcp saved list`, `biomcp saved` | "expected a supported command with checked arguments" | Doesn't name the word that was wrong or the commands that exist. `biomcp variant` does list its commands |

## Cause

The first three are in `summary` in `crates/biomcp/src/output.rs`. It joins message and advice with a space, and uses a source's `reason` as if it were an error code. The last is the general `Arguments` message in `crates/biomcp-types/src/response/error/messages.rs`, reached from the `saved` commands.

## Decisions (PM, 2026-12-21)

- Put a full stop after a message that lacks end punctuation.
- When every source a command needed was turned off, the line names the sources and says to leave out `--disable-sources` or change `disable_sources` in the config file.
- `help exit` and the exit codes page list every code this line can start with.
- `biomcp saved` and `biomcp saved WORD` name the wrong word and list the commands. `saved list` alone suggests `biomcp saved show`, which lists saved searches and lists.

## Keeps

Exit codes, the JSON replies' fields, one line on standard error ([decision](../decisions/where-does-a-failed-command-report.md)), and never repeating text that might hold a key.

## Proof

- Cases for the four commands expect the new lines. They fail today.
- A test over every message checks that the finished line has end punctuation before its advice.
- A test compares the codes `summary` can print with the list in `help exit`.
