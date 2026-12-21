# 1636 — Clear the dependency alerts raised at 1.0

Status: COMPLETE.
Landed: f8e39da3895e693038a3ee3adf67b9d57b6365cd
Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0.

## Outcome

GitHub lists no dependency alert on the public repository that we haven't either fixed or explained.

## Evidence

GitHub raised 19 alerts on December 21, 2026, when 1.0.0 reached main.

| Where | Alerts | In what people install? |
| --- | --- | --- |
| `Cargo.lock`: `cookie` 0.18.2 | 1 medium | No. The lock file lists it as an optional part of `ureq` that BioMCP leaves off. `cargo tree -i cookie --target all -e all` finds nothing that builds it |
| `site/package-lock.json`: `css-what` 7.0.0, `semver` 7.8.5 | 4 medium | No. They build the documentation |
| `tests/interop/package-lock.json`: `cross-spawn` 7.0.6 | 1 critical, 2 high | No. Tests only, and the flaws are on Windows |
| `tests/interop/package-lock.json`: old MCP SDKs, with their `zod` 3 and `@hono/node-server` 1 | 8 high, 3 medium | No. Tests only |

The old MCP SDKs are there on purpose: `tests/interop` checks that BioMCP still answers real clients from each earlier version of the protocol.

`make audit` runs `cargo deny`, which reads Rust packages only, so nothing here reported the npm ones.

## Decisions

- Update the `cookie` entry to 0.18.3 or later, which clears the alert without changing the program.
- Update `semver` to 7.8.6 or later, `css-what` to 8.1.0 or later and `cross-spawn` to 7.1.1 or later. `css-select` and `svgo` ask for `css-what` 7, so prefer newer versions of those two, and use an npm override only if none exists.
- Keep the old SDK versions. Before anyone calls their alerts acceptable, confirm that the test runs them only as clients, against a local BioMCP, with no credentials. If one runs as a server, change the test.
- All 19 alerts were dismissed on GitHub on December 21 with their reasons, on Ian's word. The updates here still happen.
- The release's dependency check also reads both npm lock files, with a short list of accepted alerts, each with its reason. An alert not on that list fails the release.

## Starts from

`Cargo.toml`, `Cargo.lock`, `site/package.json`, `site/package-lock.json`, `tests/interop/package.json`, `tests/interop/package-lock.json`, `tests/interop/check.mjs`, `Makefile` (`audit`), `.github/workflows/release.yml`, `deny.toml`.

## Keeps

Every client version the interop test covers, the site's built pages, and every source reply.

## Proof

- The new npm check fails on today's lock files and names the 18 npm alerts. After the fix it passes with only the accepted ones listed.
- `make mcp-interop`, `make site-build` and `make audit` pass.
- `cargo tree -i cookie --target all -e all` still finds nothing.

## Where this stands

Update the four locked dependencies and add scripts/npm_audit.py to the release check. Makefile:149 checks only Rust, so both npm lock files went unchecked.
Remove the old package resolutions and keep each historical client.
Run the new check before and after, verify client isolation and the Rust feature tree, then build the site and run interop and audit.

tests/interop/check.mjs imports client and stdio transport only, with a local replay binary. tests/interop/check.py:86 lets the Node client inherit the invoking environment. Give it the same isolated environment as the replay server so no caller credentials reach the SDK.

Add scripts/test_npm_audit.py to the script tests to prove that new IDs, other locks and changed versions still fail. The release workflow already runs make audit. The latest svgo (4.1.0) still needs css-select 6 and css-what 7. Overriding only its subtree left css-select on the old parser, so one css-what override covers both.
