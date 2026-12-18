# 1579 — Let a newcomer connect without a terminal

Status: COMPLETE.
Landed: 4285d18876b79c25d0ad7a2d79c740cc524524b3

## Outcome

Someone who has never used a terminal can connect BioMCP to Claude from the front page, and every setup guide explains the two tools they will see.

## Why

A new-user review on dc7a0b3e9, 2026-12-18, found `README.md`, the docs home and the Claude Desktop page all open with terminal steps, while the hosted address and the `.mcpb` download come later or not at all. `use-the-mcp.mdx` and `cursor.mdx` do not name `search_tools`. The drug safety guides never mention `fda-safety-signals`, `fda-dsc`, `fda-drug-recall` or `fda-withdrawn-approvals`. Full notes: /tmp/claude-1000/s/213529304313/scratchpad/reviews/newuser/report.md (copy what you need; it is temporary).

## Starts from

- README.md, `site/src/content/docs/index.mdx`, `getting-started/use-the-mcp.mdx`, the `mcp-clients` pages, `drugs-and-safety.mdx`, `drugs-and-safety/interactions.mdx`.

## Decisions

- PM decision 2026-12-18: put the no-terminal choice first on those entry pages. Name Apple silicon and Intel beside the download names. Show plain chat answers on `use-the-mcp.mdx`, not shell output.
- Say in two sentences what `search_tools` and `call_tool` do. Do not claim how a client handles approvals; that is untested.
- Add one table of the four FDA safety sources with one working command each. Say that a first DDInter read may need `biomcp sync ddinter`, and state its noncommercial terms.
- Use one install line across README and the docs home. List `jq` where a page needs it.
- The hosted service is not launched. Word it so the page is true on release day, and list in the report each line that depends on launch.

## Keeps

- Checked examples, page goals and the site build checks. No private project names.

## Proof

- The site build passes, and each new command was run on the built program.

## Defers

- The search pages, which have their own ticket. JSON `--help` in a terminal.

## Report

### Verified causes
- Confirmed all stated causes before editing: `README.md`, `site/src/content/docs/index.mdx`, and `site/src/content/docs/getting-started/mcp-clients/claude-desktop.mdx` opened with terminal steps; `README.md` used `uv tool install biomcp-cli` while `index.mdx` used `curl -fsSL https://biomcp.org/install.sh | bash`; `use-the-mcp.mdx`, `claude-desktop.mdx`, `cursor.mdx`, `claude-code.mdx`, `vs-code.mdx`, and `codex.mdx` did not explain `search_tools` and `call_tool`; `use-the-mcp.mdx` showed bash+`jq` output for every example; `drugs-and-safety.mdx` and its subpages omitted `fda-safety-signals`, `fda-dsc`, `fda-drug-recall`, and `fda-withdrawn-approvals`; `drugs-and-safety/interactions.mdx` omitted DDInter's `noncommercial` terms and first-read `biomcp sync ddinter` guidance; and multiple pages with `jq`-piped examples omitted `jq` from Requirements.
- Confirmed the exact `.mcpb` filenames built by `release/artifacts.py` and `release/workflow.py`: `biomcp-macosx_11_0_arm64.mcpb`, `biomcp-macosx_11_0_x86_64.mcpb`, and `biomcp-win_amd64.mcpb`.

### What changed
- **No-terminal entry and aligned install line:** Put the hosted connector (`https://biomcp.org/mcp`) and `.mcpb` desktop extension (naming Apple silicon, Intel, and Windows beside the filenames) first on `README.md`, `site/src/content/docs/index.mdx`, `site/src/content/docs/getting-started/mcp-clients/claude-desktop.mdx`, and under `Run your own server` on `site/src/content/docs/getting-started/use-the-mcp.mdx`. Aligned `README.md` (`<!--fact:install.script-->`) with `index.mdx` on `curl -fsSL https://biomcp.org/install.sh | bash`, renamed the `index.mdx` hero CTA to "Use with Claude or ChatGPT", and updated `.mcpb` platform names on `site/src/content/docs/getting-started/installation.mdx` and `site/src/content/docs/getting-started/mcp-clients.mdx`.
- **Two-tool explanation:** Explained in two sentences what `search_tools` and `call_tool` do (with no claims about client approval behavior) across `README.md`, `index.mdx`, `use-the-mcp.mdx`, `mcp-clients.mdx`, `claude-desktop.mdx`, `claude-code.mdx`, `cursor.mdx`, `vs-code.mdx`, `codex.mdx`, `chatgpt.mdx`, and `check-connection.mdx`.
- **Plain chat answers:** Replaced the shell+`jq` `<Example>` blocks in `Ask your first questions` and `Get better answers` on `use-the-mcp.mdx` with plain chat answers grounded in the recorded replies, and linked `Check that the server answers` for the optional terminal test.
- **FDA safety sources and DDInter:** Added a 4-row table for `fda-safety-signals`, `fda-dsc`, `fda-drug-recall`, and `fda-withdrawn-approvals` with one working command each on `site/src/content/docs/drugs-and-safety.mdx` (with a pointer from `adverse-events.mdx`). Updated `site/src/content/docs/drugs-and-safety/interactions.mdx` to note that a first DDInter read may time out and need `biomcp sync ddinter` first, and to state DDInter's `noncommercial` (CC BY-NC-SA 4.0) terms and commercial exclusion.
- **`jq` requirements:** Listed `jq` in Requirements (or before the shell exchange) on `drugs-and-safety.mdx`, `drugs-and-safety/interactions.mdx`, `drugs-and-safety/labels.mdx`, `drugs-and-safety/adverse-events.mdx`, `how-to/faers-reports.mdx`, `mcp-clients/check-connection.mdx`, `mcp-clients/chatgpt.mdx`, `mcp-clients/agent-skill.mdx`, and `mcp-clients/what-the-tool-can-change.mdx`.

### Lines that depend on launch
Hosted service (`https://biomcp.org/mcp`, `/connect`, `/account`, `/support`, `/terms`, `/privacy`), hosted installer (`https://biomcp.org/install.sh`), and published 1.0 `.mcpb` release assets (`releases/latest`):
- `README.md`: lines 7, 15, 74
- `site/src/content/docs/index.mdx`: lines 33, 35, 59 (`<InstallLine />`)
- `site/src/content/docs/getting-started/use-the-mcp.mdx`: lines 26–36, 61, 68–89, 97–103, 111 (`<InstallLine />`), 253
- `site/src/content/docs/getting-started/installation.mdx`: lines 13, 23 (`<InstallLine />`), 63
- `site/src/content/docs/getting-started/mcp-clients.mdx`: line 12
- `site/src/content/docs/getting-started/mcp-clients/claude-desktop.mdx`: lines 12, 18, 22–28, 32–38
- `site/src/content/docs/drugs-and-safety/interactions.mdx`: line 18 (hosted service leaves DDInter out)

### Proof and jobs
- Ran all four new FDA safety commands on the built binary from `542c08f6c`:
  - `biomcp search drug ocrelizumab --source fda-safety-signals --limit 2` -> `status: "complete"`, `returned: 2`
  - `biomcp search drug montelukast --source fda-dsc --limit 1` -> `status: "complete"`, `returned: 1`
  - `biomcp search drug Glucophage --source fda-drug-recall --limit 2` -> `status: "complete"`, `returned: 2`
  - `biomcp search drug tazemetostat --source fda-withdrawn-approvals` -> `status: "complete"`, `returned: 2`
- `make site-build` passed: 21 examples checked, `readme: 1 facts match`, 585 pages, 8,632 anchors, 137 redirects, 201 old addresses, installer tests 2/2.
- Inside `make docs-check`, `help-route-check`, `grammar::reference_contract`, `help-examples`, `readme/` cases, `reference_matches_grammar`, toolchain/tools checks, all 18 `RELEASE_TEST_SUITES`, `first-read-check`, `rights`, and all 18 `script-tests` passed; `release.test_security.Screening.test_audit_denies_an_unknown_git_source_after_successful_resolution` failed on the build host because `rustup` has no default toolchain configured when that test runs `cargo` without `RUSTUP_TOOLCHAIN`.
