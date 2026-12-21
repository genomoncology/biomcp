# 1548 — Fall back to Windows bsdtar in release/install.sh when unzip is absent

Status: COMPLETE.
Landed: d6136df00e837306264694b6772c82c6a5253e54

## Outcome

`release/install.sh` installs Windows `.zip` releases cleanly in stock Git Bash on modern Windows (including GitHub Actions `windows-2022` with Git for Windows 2.56, which no longer ships `unzip.exe`) by falling back to Windows's built-in `System32/tar.exe` (`bsdtar`) when `unzip` is absent, while preserving all archive-member, regular-file, and checksum checks.

## Why

The five-platform `release.yml` rehearsal (`49698989110` on `33b73f7a4`) passed Linux x86_64, Linux ARM64, macOS ARM64, `source-checks`, and all 1,921 installed Windows cases (plus wheel, desktop-extension, and MCP Registry checks), then failed on the Windows `install-script` check with `unzip is required to install on Windows shells` because Git for Windows 2.56 (`C:\Program Files\Git\usr\bin`) does not include `unzip.exe`.

## Decisions

- PM decision (2026-12-15): Keep `unzip` first when available; when `unzip` is absent on `.zip` archives, fall back to Windows's built-in `System32/tar.exe` (`bsdtar`) or `bsdtar` on `PATH`, converting MSYS POSIX archive paths via `cygpath -w` when `cygpath` is present, stripping `\r`, verifying `archive_members` and regular-file mode (`-*`), and extracting only `biomcp.exe` to stdout via `-xOf` without extracting archive paths. Fail closed if neither `unzip` nor `bsdtar` is available.

## Starts from

- `release/install.sh`
- `release/test_installer.py`

## Keeps

All existing SHA-256 verification, HTTPS redirect checks, archive member allowlist, symlink/regular-file checks, version-banner verification, and POSIX `.tar.gz` behavior. Zero Rust or schema changes.

## Proof

`release/test_installer.py` proves `.zip` installation succeeds without `unzip` using the `bsdtar` fallback (and still rejects path traversal, symlinks, unexpected members, and truncated archives), `shellcheck` passes on `release/install.sh`, `handoff-check` passes, and a full five-platform `release.yml` rehearsal passes all five platforms plus `stage`, `staged-homebrew`, and `staged-payload`.

## Defers

None — blocks 1.0 Windows publication and real Windows Git Bash users.
