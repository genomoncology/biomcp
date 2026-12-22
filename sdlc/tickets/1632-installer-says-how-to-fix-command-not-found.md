# 1632 — Installer says how to fix "command not found"

Status: COMPLETE.
Landed: 343a9086d87b6d07aa72fcf640787eb2d6999ed6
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

## Report

`release/install.sh` ends with one new function, `explain_path`. It looks up `biomcp` on `PATH` after installing and compares files, so a trailing slash or a linked folder on `PATH` still counts as the install folder. It only prints; the tests check that the home folder stays empty. The existing lines and exit codes are unchanged.

What a person sees after the existing "Installed biomcp to FOLDER/biomcp" line (and the version line, when downloaded):

1. **Folder not on the path** (zsh shown):

   ```text

   /Users/you/.local/bin is not on your PATH, so your shell can't find this biomcp yet. Run this line:

     export PATH='/Users/you/.local/bin':"$PATH"

   To keep it, add the line to ~/.zshrc and open a new terminal.
   ```

   fish gets `set -gx PATH '/Users/you/.local/bin' $PATH` and `~/.config/fish/config.fish`. bash gets `~/.bashrc`, or `~/.bash_profile` on a Mac, where Terminal skips `.bashrc`. Any other shell gets the `export` line and "your shell's settings file".

2. **Folder on the path, and this copy runs:** nothing extra.

3. **Another copy comes first:** `A different biomcp on your PATH will run instead: /opt/old/biomcp`. If the folder is also off the path, this line comes first and the message in case 1 follows.

The shell comes from `SHELL`, the person's login shell. Someone who starts fish by hand from bash gets the bash line.

### Printed line run in real shells

Each shell first installed to a folder off the path, then ran the printed line and `biomcp version`, with a plain folder and one named `it's a $HOME café`.

| System | bash | zsh | fish |
| --- | --- | --- | --- |
| macOS 26.7.1 | 3.2.57 | 5.9 | 4.10.0, downloaded for the test |
| Linux (Debian 13 container) | 5.2.37 | 5.9 | 4.0.2 |

The accented name failed in fish with bash's own `%q` quoting, so the folder is in single quotes, which all three read the same way.

The build Mac has no fish of its own, so the ordinary test run there prints "proof unavailable: fish" and covers bash and zsh.

### Failing first

On the installer from `902857256`, the three new tests failed with 11 failures: no message off the path, no warning behind an older copy, and `biomcp: command not found` in bash and zsh. The two rows for a folder already on the path passed, as the ticket expects.

`site/scripts/installer.test.mjs` needed no change: it compares the served file with this one byte for byte.

### Checks

Run on the installer and tests from `9445b581d`:

- All installer tests pass on macOS and in the Linux container, 21 each with one skipped (it needs a pinned public download). The site copy test passes.
- `release.test_publication`, `release.test_workflow_contracts` and `release.test_gate`, which also read the installer: 30 of 32 pass. The other two fail the same way with the installer from main: `test_pypi_selection_requires_both_versions_and_separates_uploads` needs a newer Python than the build Mac's default 3.9, and `test_archive_bootstrap_preserves_tooling_and_product_identity` cannot open its archive in the quick-build folder, which is not a real clone.
- `check_docs.py` and the public scan pass.
- No handoff check ran. The PM cancelled it on December 22, 2026, before it started; the full check runs once on the merged batch.
