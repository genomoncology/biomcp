# 1636 — Clear the dependency alerts raised at 1.0

Status: OPEN.
Kind: bug.
Milestone: 1.0.1.
Found in: 1.0.0.

## Outcome

GitHub lists no dependency alert on the public repository that we haven't either fixed or explained.

## Evidence

GitHub raised 19 alerts on December 21, 2026, when 1.0.0 reached main.

| Where | Alerts | In what people install? |
| --- | --- | --- |
| `Cargo.lock`: `cookie` 0.18.2, through `ureq` and `cookie_store` | 1 medium | Yes. The flaw is in private cookie jars, and no BioMCP source file uses one |
| `site/package-lock.json`: `css-what` 7.0.0, `semver` 7.8.5 | 4 medium | No. They build the documentation |
| `tests/interop/package-lock.json`: `cross-spawn` 7.0.6 | 1 critical, 2 high | No. Tests only, and the flaws are on Windows |
| `tests/interop/package-lock.json`: old MCP SDKs, with their `zod` 3 and `@hono/node-server` 1 | 8 high, 3 medium | No. Tests only |

The old MCP SDKs are there on purpose: `tests/interop` checks that BioMCP still answers real clients from each earlier version of the protocol.

`make audit` runs `cargo deny`, which reads Rust packages only, so nothing here reported the npm ones.

## Decisions

- Update `cookie` to 0.18.3 or later. First check whether BioMCP needs `ureq`'s cookie support at all; if no source needs it, turn it off, which removes the package.
- Update `semver` to 7.8.6 or later, `css-what` to 8.1.0 or later and `cross-spawn` to 7.1.1 or later. `css-select` and `svgo` ask for `css-what` 7, so prefer newer versions of those two, and use an npm override only if none exists.
- Keep the old SDK versions. Before anyone calls their alerts acceptable, confirm that the test runs them only as clients, against a local BioMCP, with no credentials. If one runs as a server, change the test.
- Dismissing an alert on GitHub waits for Ian.
- The release's dependency check also reads both npm lock files, with a short list of accepted alerts, each with its reason. An alert not on that list fails the release.

## Starts from

`Cargo.toml`, `Cargo.lock`, `site/package.json`, `site/package-lock.json`, `tests/interop/package.json`, `tests/interop/package-lock.json`, `tests/interop/check.mjs`, `Makefile` (`audit`), `.github/workflows/release.yml`, `deny.toml`.

## Keeps

Every client version the interop test covers, the site's built pages, and every source reply.

## Proof

- The new npm check fails on today's lock files and names the 18 npm alerts. After the fix it passes with only the accepted ones listed.
- `make mcp-interop`, `make site-build` and `make audit` pass.
- Turning off cookies, if chosen, passes the live check of every source.
