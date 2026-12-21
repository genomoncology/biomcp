# 1632 — Installer says how to fix "command not found"

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0.
Files: release/install.sh, release/test_installer.py, site/scripts/installer.test.mjs, release/notes.md

## Outcome

When the install folder isn't on the person's path, the installer ends by saying so and gives the one line that fixes it.

## Evidence

The released 1.0.0 `install.sh` ends with "Installed biomcp to FOLDER/biomcp" and the version. It never compares that folder with `PATH`, so the next command can fail with no explanation.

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
