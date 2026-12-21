# 1303 — docs-claims-match-code

Status: COMPLETE.
Landed: 2a6e32ad3db41bc7e047c0e13e04c304e0e92fac

Milestone: 10

## Outcome

The docs, tool descriptions and package manifests claim only what the code does, and fresh-install docs note the first-read sync beside each example that needs one.

## Why

Findings F23 and F17 (fresh installs) of the [quality and test review](../records/2026-11-29-quality-and-test-review.md); ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- The `variant` tool description and `skills/SKILL.md` say a name like BRAF V600E must not go in `query`; it works.
- `sdlc/planning/upgrade.md`, linked from the README, lists four options as dropped that 1.0 has.
- `docs/configuration.md` says the `biomcp` tool keeps the complete command-line grammar; `version`, `skill`, `mcp-config`, `source list` and `saved` are refused there, some with a misleading message: fix the messages and the claim.
- `manifest.json` and `server.json` say "read-only"; three tools carry `readOnlyHint: false` and stdio allows `store clean`, saves and `sync`.
- `help study` says study covers GWAS studies; `get study GCST000035` is `absent` (see 1302).
- `docs/configuration.md` has no table of config keys; `ncbi_email` appears only in the release notes.
- `docs/reference/commands.md` shows `Usage:`/`Options:` blocks while `biomcp --help` prints JSON; say so.
- On MCP surfaces six error messages give command-line syntax (ticket 1255 kept bracketed fill-ins): add a docs note.
- F17: four documented examples fail or come back partial on an empty store (typed GTR example, constraint v4.0 in the skill, `get disease ORPHA:699029`, `get gene ODC1 gencc`): note the first-read sync beside each.

## Proof

- Proof: `make docs-check` passes; a check (or extended existing check) that fails when manifest read-only claims disagree with tool hints; each claim above corrected.

## Starts from

- Starts from: the named docs, `manifest.json`, `server.json`, tool descriptions, `skills/SKILL.md`.

## Keeps

- Keeps: Public text names no private projects.

## Defers

- Defers: nothing.

## Changes

- Changes: `docs/`, `skills/`, `manifest.json`, `server.json`, tool descriptions.
