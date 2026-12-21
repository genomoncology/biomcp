# 1647 — The MCP registry entry names the hosted service

Status: COMPLETE.
Landed: d1e2fc574c73faac6f00f10f89d8c5a5fd73d2e9

## Outcome

The official MCP registry entry for BioMCP names the hosted service, so an app that reads the registry can connect without an install.

## Why

The entry lists only the local package. The owner approved adding `https://biomcp.org/mcp` on December 21, 2026. A published registry version cannot be edited, so it goes out with the next release.

## Decisions

- Add `"remotes": [{"type": "streamable-http", "url": "https://biomcp.org/mcp"}]` to `server.json`. The local package stays.
- Title: `BioMCP: biomedical research`. Description: `Search PubMed, ClinicalTrials.gov, ClinVar, openFDA and more: trials, drugs, genes, variants, papers`.
- The release step that writes versions into `server.json` keeps the remote.

## Proof

- The staged `server.json` passes the pinned registry schema, holds both the package and the remote, and the documentation check covers the remote's address. The check fails on main.
- After the release, the registry's reply for `io.github.genomoncology/biomcp` shows the remote.

## Report

- `server.json` adds the hosted service as its remote and takes the new title and description, which is exactly 100 characters, the registry's limit. The package is unchanged.
- The registry's published rules allow both in one entry: "The `remotes` property can coexist with the `packages` property in `server.json`" ([remote servers](https://github.com/modelcontextprotocol/registry/blob/main/docs/modelcontextprotocol-io/remote-servers.mdx)). The live registry already serves entries that hold both.
- `release/artifacts.py` needed no change, because it only adds versions. Its build test now requires the staged entry to equal `server.json` plus versions, so dropping the remote fails.
- `scripts/check_docs.py` requires one remote, `streamable-http`, at the address the site pages give in `<Address url="...">`. It fails if the pages disagree with each other.
- `release/published.py`, the check that runs after publication, now fails when the registry's reply lacks the remote. This was added so the second proof runs by itself.
- The new checks fail with main's `server.json`, `check_docs.py` and `published.py`, and pass here. The entry with versions added also passed the pinned 2025-12-11 schema in a one-time check; no repository test runs the full schema.
- Open until the next release: the registry's reply showing the remote. Its 1.0.0 entry has none.
