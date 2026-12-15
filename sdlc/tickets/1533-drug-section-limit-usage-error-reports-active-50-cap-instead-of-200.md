# 1533 — Make drug section_limit user-friendly across mixed sections and label-history

Status: COMPLETE.
Landed: 7b756769dbf17ffddef2403f2e0dff5d42693ece

## Outcome

Calling `get drug` with `section_limit` works predictably for both humans and AI agents:
1. When a call combines `label-history` with a held-page section such as `approvals` (for example `section: ["approvals", "label-history"]`, `section_limit: 200`), BioMCP no longer rejects the entire call just because `label-history` has a lower PDF cap; each section applies its own limit cleanly (or `label-history` uses its own PDF cap with a clear notice while `approvals` returns up to 200 rows).
2. Whenever `section_limit` truly exceeds the active cap for the requested section(s) (such as `section: ["label-history"]` with `section_limit: 100`), BioMCP returns a plain-English error with the **actual active range** (`valid_values: ["integer >= 1 <= 50"]`, or the active `label-history` cap) instead of contradicting itself with `valid_values: ["integer >= 1 <= 200"]`, and offers a ready-to-run `next` call clamped to the valid limit.
3. The tool schema description on `section_limit` clearly states the cap by section so callers pick a valid value on the first try.

## Why

During the 1.0 persona spot check on `aa3b57a7`, 10 of the 14 refused tool calls came from `drug get` calls passing `section_limit: 100` or `200` on `label-history` or `["approvals", "label-history"]`. Two UX defects combined to waste calls:
- `crates/biomcp-types/src/drug/query_validation.rs` enforces a single lowest-common cap (50) across the entire call whenever *any* requested section is outside `{Approvals, Interactions, Label, Regulatory, Xrefs, EssentialMedicines}` (even when the caller asked for `approvals` alongside `label-history`).
- When validation fails, it returns a bare `QueryInvalid::new(&["section_limit"])`, and the error formatter pulls the static schema bound (`1..=200`) from `crates/biomcp-types/src/drug/query.rs`, replying that `100` and `200` are invalid because `valid_values` is `["integer >= 1 <= 200"]` and pointing `next` to generic `help get drug` instead of a corrected call.

## Decisions

- Ian (2026-12-15): Scheduled for **after 1.0 (1.0.1)** — do not start or land before BioMCP 1.0 ships; make the fix as user-friendly as possible for agents and humans (both clearer UX on mixed sections and accurate, actionable errors).
- PM decision (2026-12-15): Keep `label-history`'s PDF opening bounded so it never blows the 15-second call time budget (never open 200 FDA label PDFs in one call).
- PM decision (2026-12-15): When `section` mixes held-page sections (200 cap, e.g. `approvals`) with `label-history` (lower cap), prefer letting the call succeed cleanly by applying each section's own cap (with a clear notice if `label-history` was capped lower than `section_limit`), OR if rejecting an out-of-range `section_limit` on a single section, report the exact active `valid_values` (`integer >= 1 <= 50`), explain the cap in plain English, and include a runnable `next` call with `section_limit` set to the active maximum.
- PM decision (2026-12-15): Also check whether the same static-bound vs active-cap mismatch exists in any other entity's query validation and fix it once structurally if found.

## Starts from

- `crates/biomcp-types/src/drug/query_validation.rs` (`validate_sections`, `section_limit`)
- `crates/biomcp-types/src/drug/query.rs` (`GetFields`)
- `crates/biomcp-types/src/response/error/messages.rs` (`ErrorMessage`)
- `crates/biomcp/src/grammar/conflicts.rs` (`drug`)
- `crates/biomcp/src/grammar/errors.rs`
- `crates/biomcp/src/command/sections.rs`

## Keeps

All existing held-page 200 caps, `label-history` PDF time/count safety bounds, CLI/MCP parity, and existing drug tests.

## Proof

1. Outside-in CLI and MCP case tests fail before the change and pass after, verifying:
   - `get drug NDA203214 approvals label-history --source drugsfda --label-section boxed_warning --find "major adverse cardiovascular" --section-limit 200` succeeds cleanly (or returns an accurate `50`-cap error with a ready-to-run `next` call, never `valid_values: ["integer >= 1 <= 200"]`).
   - `get drug NDA022363 label-history --source drugsfda --label-section adverse_reactions --find "myasthenia gravis" --section-limit 100` returns `status: "usage"` with `valid_values: ["integer >= 1 <= 50"]`, a plain-English cap explanation, and a runnable `next` call clamped to `50`.
   - `get drug NDA203214 approvals --source drugsfda --section-limit 201` still reports `valid_values: ["integer >= 1 <= 200"]`.
2. Updated schemas/docs pass `make docs-check` and the repo's fast check passes on the pushed branch.

## Defers

Scheduled for **1.0.1 (after 1.0)**; held until BioMCP 1.0 is published.
