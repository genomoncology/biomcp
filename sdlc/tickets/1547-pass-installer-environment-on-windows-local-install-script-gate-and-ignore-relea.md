# 1547 — Pass installer_environment on Windows local install-script gate and ignore .release-cache

Status: COMPLETE.
Landed: 8928ee78637cb9c059bd28069724ab3cb5736e10

## Outcome

The five-platform `release.yml` workflow passes end-to-end across all five platforms (including Windows `install-script` and warm-cache Linux `release-linux`), `stage`, `staged-homebrew`, and `staged-payload`.

## Why

The 1.0 five-platform `release.yml` rehearsal on `46bf8788277d5f590cc28ef186fa1290144d98d3` (`49680651184`) passed all 1,921 installed Windows cases, Linux x86_64, macOS arm64, and macOS Intel, but caught two release-tooling defects:

1. `release/gate.py:214` invoked `bash release/install.sh` for the local archive check without `env=installer_environment(root, bash)` (unlike the download check at line 223). On Windows Git Bash (`windows-2022`), `C:\Program Files\Git\usr\bin` is not in the default process `PATH`, so `release/install.sh` failed with `unzip is required to install on Windows shells`.
2. `.gitignore` did not ignore `/.release-cache/` and `.github/workflows/release.yml` did not pass `BIOMCP_BUILD_REVISION: ${{ github.sha }}` to `make release-linux` (unlike the macOS/Windows step above it). When `actions/cache` restored `.release-cache/` on a warm rehearsal, `release/source_revision.py` rejected the tree as dirty (`?? .release-cache/`).

## Decisions

- PM decision (2026-12-15): Fix both defects cleanly with zero product, schema, or `release/install.sh` changes:
  - Pass `env=installer_environment(root, bash)` to `subprocess.run` in `release/gate.py:214`.
  - Add `/.release-cache/` to `.gitignore` and pass `BIOMCP_BUILD_REVISION: ${{ github.sha }}` in `.github/workflows/release.yml`'s `make release-linux` step.

## Starts from

- `release/gate.py`
- `.gitignore`
- `.github/workflows/release.yml`

## Keeps

`release/install.sh` unchanged (byte-identical), all cold-build checks (`BIOMCP_RELEASE_COLD=1`), and all five-platform release contracts.

## Proof

Unit tests verify `gate.py` passes `installer_environment` to local `install.sh` and `release.yml` sets `BIOMCP_BUILD_REVISION` on Linux; `handoff-check` passes; and a full five-platform `release.yml` rehearsal passes all five platforms plus `stage`, `staged-homebrew`, and `staged-payload`.

## Defers

None — blocks 1.0 Windows publication and warm-cache release rehearsals.
