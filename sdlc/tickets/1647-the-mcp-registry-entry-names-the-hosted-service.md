# 1647 — The MCP registry entry names the hosted service

Status: OPEN.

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
