# 1613 — Move the biomcp-python package to 1.0 without breaking old clients

Status: OPEN.

## Outcome

`pip install biomcp-python` gives the same BioMCP 1.0 as `biomcp-cli`, and a client set up for the old package keeps working or gets one clear message saying what to change.

## Why

- Ian, 2026-12-20: both PyPI packages must point at the new version; leaving `biomcp-python` on the old one was a mistake.
- `biomcp-python` is still the old Python program, 0.7.3, and the release plan does not mention it. It has about 29,600 downloads a month against 4,400 for `biomcp-cli` (Jarvis, 2026-12-20).
- Anyone without a pinned version moves to 1.0 without choosing to.

## Checked on 2026-12-20

- The 0.7.3 wheel installs one command, `biomcp`, and the package `biomcp` for `import biomcp`.
- Its documentation tells every client to start `biomcp run` (for example `uv run --with biomcp-python biomcp run`). It also gives `biomcp run --mode stdio`, `--mode worker` (port 8000, `/sse`) and `--mode streamable_http` with `--host` and `--port`.
- BioMCP 1.0 answers `biomcp run` with "unknown command" and exits, so every one of those clients would stop working.
- 1.0 starts with `biomcp serve`, or `biomcp serve --http`.
- Old commands such as `biomcp article search` are the reverse of 1.0's `biomcp search article`.

## Decisions

- PM, 2026-12-20: `biomcp-python` 1.0 is a thin package that requires the same version of `biomcp-cli` and holds no second copy of the program. Two packages must not both own the `biomcp` command file; prove that installing, upgrading from 0.7.3 and removing either one leaves a working or cleanly absent command.
- `biomcp run` and `biomcp run --mode stdio` start the same server as `biomcp serve`. The client lists the new tools itself. Nothing but protocol goes to standard output.
- `biomcp run` in either HTTP mode does not start. It says in one message that 1.0 uses `biomcp serve --http` and gives the matching address options.
- The old Python commands (`article search` and the rest) name their 1.0 form through the existing retired-command replies.
- `import biomcp` from the new package fails with one message: the Python library ended with 0.7.3, pin `biomcp-python==0.7.3` to keep it, or use the command line or MCP. Check first that nothing in `biomcp-cli` claims that import name.
- The package page says what the package is and how to move. It promises no SDK.

## Build

- The package, its version taken from Cargo like the other channels, in the release producer, staging, publication order (after `biomcp-cli`), installed checks and promotion.
- `sdlc/planning/release.md`, `docs/upgrade.md`, the installation page, and the release qualification list.
- The exact steps Ian takes on PyPI for publishing rights and trusted publishing, in `release/`, checked against what `biomcp-cli` uses.

## Proof

- From an environment holding the real 0.7.3 package, upgrade to the built package: `biomcp run` answers an MCP start and lists tools; each HTTP mode and `import biomcp` gives its message.
- `uv run --with` the built package `biomcp run` works, as the old documentation shows.
- A fresh install, on Linux and macOS at least.

## Limits

- Publish nothing and change nothing on PyPI. Ian approves both.
