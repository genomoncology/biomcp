# 1565 — Polish SKILL.md, CLI syntax traps, and pretty-printed biomcp help

Status: COMPLETE.
Landed: a0a11c9bfff98f182e47aa29c75124c8dabfb5ee

## Problem

Forensic trace audits across 24 CLI + `SKILL.md` runs exposed 6 concrete `SKILL.md`, CLI, and `help` defects responsible for **86% (32 of 37)** of all CLI non-zero exits and **61% (86 of 140)** of all preventable raw-API bypasses:

1. **`SKILL.md` omissions and syntax traps:**
   - Completely omits `get drug <NAME> label-history`, `get drug <NAME> label --find` / `:14.2`, `variant population --detail`, and any `search trial` example (`--intervention`, `--sponsor`, `--phase`, `--status`, `--has-results`), and leaves `fda-withdrawn-approvals` at the bottom with an opaque `2026-09` filter.
   - Line 22 conflates `article text` and `get article ... text` (causing 11 failures passing `--find`/`--save` to `get article ... text` / `fulltext`).
   - Line 34 juxtaposes `summary` and `--supplement SNNN` on `fda-pma` (causing 6 failures combining them).
   - Line 17 implies multiple sections work on `get cell-line` (causing 6 failures).
   - Does not state that CLI output is JSON by default (causing 4 failures passing `--json`).
   - Unquoted `--coding c.532G>A` in examples invites shell redirection (`>A`).
2. **CLI ergonomics & contradictory errors:**
   - `get article <ID> text --find/--save` fails even though agents naturally combine `get article` with `--find`/`--save`.
   - `--json` fails as an unknown flag instead of succeeding as a no-op alias (or check CLI contract cleanly).
   - `article text ... --offset 14 --limit 1` fails recommending `valid_values: ["--offset"]`, then `--offset 14` fails for missing `--part`.
   - `get cell-line` rejects multiple sections with a generic `value not accepted` error instead of supporting multiple sections or giving a clear single-section error.
3. **`biomcp --help` / `biomcp help` outputs one minified single-line JSON blob (8.7–10.3 KB):** Piping `biomcp search drug --help | grep ...` or `| head -30` fails on a single giant line, and `--source <SRC> --help` ignores `--source`.

## Goal

1. Update `skills/SKILL.md` (staying strictly under the 4,600-byte gate and preserving all `check_front_map.py` / `tests/cases/local/*` contract phrases!) and its skill frontmatter description:
   - Clarify `article text ID --find/--save` vs `get article`, separate `fda-pma` `summary` vs `regulatory --supplement`, quote `--coding 'c.532G>A'`, add `label-history`, `label --find`/`:14.2`, `search trial`, `variant population --detail`, clearer `fda-withdrawn-approvals`, `"JSON by default"`, and mention FDA regulatory tables/labels in the skill description.
2. Fix the 4 CLI traps cleanly:
   - Accept `--find` / `--save` on `get article <ID> text` (and ensure `fulltext --save` gives an accurate `next` step).
   - Accept `--json` as a clean no-op flag (or verify against CLI grammar contracts).
   - Fix `article text --limit` refusal so `valid_values` / guidance accurately names `--part` alongside `--offset`.
   - Support multiple sections on `get cell-line` (or emit a clear, accurate single-section refusal if single-section is required by schema/contract).
3. Pretty-print `biomcp help` / `--help` JSON output (multi-line indented JSON) so standard shell `| grep` and `| head` work cleanly (check existing help byte-budget tests and update intentionally where indentation adds predictable whitespace, or verify whether compact vs pretty affects MCP `help` — keep MCP responses compact if appropriate while making CLI `help` greppable!).
4. Regenerate schemas/docs/RC baseline if needed (`make schema-release-check`), add focused outside-in CLI tests, and pass `relay ticket check --fast`.
