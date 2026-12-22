# 1632 — Installer says how to fix "command not found"

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Worth: B, because a newcomer who followed the install page got "command not found" at the next step.
Reported by: [the newcomer test of the released 1.0.0](../records/2026-12-21-newcomer-test-of-1-0-0.md), concern 1. A second newcomer, on December 22, 2026, was stopped by it (below).
Found in: 1.0.0.
Files: release/install.sh, release/test_installer.py, site/scripts/installer.test.mjs, release/notes.md

## Outcome

When the install folder isn't on the person's path, the installer ends by saying so and gives the one line that fixes it.

## Evidence

The released 1.0.0 `install.sh` ends with "Installed biomcp to FOLDER/biomcp" and the version. It never compares that folder with `PATH`, so the next command can fail with no explanation.

On December 22, 2026, an agent that knew only the website installed 1.0.0 as the install page says and ran `biomcp version`, the page's next step. It got `biomcp: command not found`. The page's own fix, further down, solved it. The installer had not mentioned `PATH`.

## Decisions

- PM decision 2026-12-21: print the line for the person's shell (bash, zsh or fish) and say to add it to the shell's settings and open a new terminal. Never edit their files.
- Print nothing extra when the folder is already on the path.
- Also say when a different `biomcp` earlier on the path will run instead.

## Starts from

`release/install.sh` (the last lines), `release/test_installer.py`, `site/scripts/installer.test.mjs`.

## Keeps

Download checks, exit codes and existing output lines. biomcp.org serves this file byte for byte with the release, so it goes live only with 1.0.1.

## Proof

- Installer tests with the folder off the path, on it, and behind an older copy give the message, nothing extra, and the warning. The first and third fail today.
- Running the printed line in bash, zsh and fish makes `biomcp version` work.
