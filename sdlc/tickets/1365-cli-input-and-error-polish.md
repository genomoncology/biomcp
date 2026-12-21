# 1365 — cli-input-and-error-polish

Status: COMPLETE.
Landed: 0daab1884178cd3584b9ca906ef21e0c00c0c892

Milestone: 10

## Outcome

- `get gene BRAF bogussection` keeps 1073's batch rule: space-separated IDs still work, and a word near no section is read as an ID. (PM ruling 2026-12-02: requiring commas would break the batch form 1073 kept, and 1073's collision check shows real symbols collide with section names.) The word-as-ID reply must not be `partial` only because that ID is absent, as 1073 requires. Its absent notice says that if the word was meant as a section, these are the entity's sections, and gives the help call. Inputs that look like flags (a leading `-`) and a bare `-` are refused before any network call.
- Errors name the path, the value and the fix:
  - a missing or broken config file names its path;
  - empty input to `key set` says what's missing;
  - a failed `skill install` names the path;
  - an unknown command repeats the mistyped word and suggests the nearest one.
- Bare `biomcp` prints a short usage line and the help pointer, not the 7 KB catalog.
- The retired-command suggestions are correct; for example, `cache clear` points to `store clean`.
- A slow first-time download prints one notice on stderr, and so does `serve` waiting on a terminal.

## Why

These are the polish findings of the pre-1.0 CLI guidelines review ([record](../records/2026-12-02-cli-guidelines-review-before-1-0.md)). The section-as-gene case also returns a wrong `partial` result.

## Proof

- Proof: an outside-in CLI case for each bullet, with a witness on the current code.

## Starts from

- Starts from: argument parsing for get, the config loader, `key set`, `skill install`, the root command, the retired-command table, and the first-read path.

## Keeps

- Keeps: help never touching the network; quiet piping into `head`.

## Defers

- Defers: shell completions and a man page, which are not 1.0 work.

## Changes

- Changes: the CLI parsing, messages and cases.
