# 1364 — cli-error-streams-and-flag-names

Status: COMPLETE.
Landed: 84430a18d232fc2feffa30c2c06644d4f6347bf5

Milestone: 10

## Outcome

- A failed command keeps its error envelope on stdout and also writes one plain line to stderr naming the error code and the fix. `--format md` writes its error view to stderr only. This includes `skill`, which follows `--format` and the shared envelope, and exits 1 or 2 for an unknown skill name instead of 5. ([Decision](../decisions/2026-12-02-cli-errors-keep-the-envelope-on-stdout.md).)
- `--source_pacing` and the `--http_max_*` flags take dashed names. The underscore spellings are refused with a `next` that names the dashed flag.
- `-V` prints the version.

## Why

The pre-1.0 CLI guidelines review capped the grade at F because nothing reaches stderr ([record](../records/2026-12-02-cli-guidelines-review-before-1-0.md)). Flag renames are cheapest before 1.0, since renaming later breaks scripts.

## Proof

- Proof: outside-in CLI cases asserting stdout, stderr and exit code for a usage error, a config error, and a skill error, in JSON and Markdown.
- Proof: the old flag spellings are refused with the new names in `next`; the generated command reference and docs-check pass.

## Starts from

- Starts from: the CLI error writer, the `skill` command, the global flag definitions, and the review record.

## Keeps

- Keeps: the envelope schema, the exit-code table, and `-q` as `--query`, which agents already use.

## Defers

- Defers: input checks and message wording (1365).

## Changes

- Changes: the CLI entry and error writer, flag names, `skill`, docs, and cases.
