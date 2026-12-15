# 1533 — Drug section_limit usage error reports active 50 cap instead of 200

Status: OPEN.

## Outcome

When `get drug` rejects `--section-limit` / `section_limit` above 50 because one or more requested sections are outside the 200-item held-page set (such as `label-history` or `["approvals", "label-history"]`), BioMCP returns a clear usage error stating the active cap (`50`) with `valid_values: ["integer >= 1 <= 50"]` instead of contradicting itself with the static schema range `integer >= 1 <= 200`.

## Why

During the 1.0 persona spot check on `aa3b57a7`, 10 of the 14 refused tool calls came from `drug get` calls passing `section_limit: 100` or `200` on `label-history` or `["approvals", "label-history"]`. `crates/biomcp-types/src/drug/query_validation.rs` enforces a cap of 50 whenever any requested section is outside `{Approvals, Interactions, Label, Regulatory, Xrefs, EssentialMedicines}` (and non-CIViC-claim calls), returning a bare `QueryInvalid::new(&["section_limit"])`. The error formatter then pulls the static schema bound (`1..=200`) from `crates/biomcp-types/src/drug/query.rs`, replying that `100` and `200` are invalid because `valid_values` is `["integer >= 1 <= 200"]`.

## Decisions

- Ian (2026-12-15): Scheduled for **after 1.0 (1.0.1)** — do not start or land before BioMCP 1.0 ships.
- PM decision (2026-12-15): Keep the cap of 50 for `label-history` and other non-held sections (raising `label-history` to 200 would open too many FDA label PDFs and exceed the call time budget). Fix the error message and reported `valid_values` so the caller sees the active cap (`1..=50`) and knows 200 applies only when every requested section is in the held-page list.
- PM decision (2026-12-15): Follow the existing `ErrorMessage` pattern (as `DrugFindLimit` uses in `crates/biomcp-types/src/response/error/messages.rs` and `crates/biomcp/src/grammar/conflicts.rs`), and ensure CLI and MCP both report `valid_values: ["integer >= 1 <= 50"]` when the 50 cap rejects the call while preserving `1..=200` when the 200 cap rejects values above 200.

## Starts from

- `crates/biomcp-types/src/drug/query_validation.rs` (`validate_sections`, `section_limit`)
- `crates/biomcp-types/src/drug/query.rs` (`GetFields`)
- `crates/biomcp-types/src/response/error/messages.rs` (`ErrorMessage`)
- `crates/biomcp/src/grammar/conflicts.rs` (`drug`)
- `crates/biomcp/src/grammar/errors.rs`

## Keeps

All existing section-limit caps (200 for held-page sections and CIViC claims, 50 for all other sections including `label-history` and mixed section lists), CLI/MCP error envelope schema, and all existing drug tests.

## Proof

1. Outside-in CLI and MCP case tests fail before the change and pass after, asserting:
   - `get drug NDA203214 approvals label-history --source drugsfda --section-limit 200` and `get drug NDA022363 label-history --source drugsfda --section-limit 100` return `status: "usage"` with `valid_values: ["integer >= 1 <= 50"]` and a message stating the 50 cap for the selected sections.
   - `get drug NDA203214 approvals --source drugsfda --section-limit 201` still reports `valid_values: ["integer >= 1 <= 200"]`.
2. `relay ticket check` (`make handoff-check`) passes on the pushed branch.

## Defers

Scheduled for **1.0.1 (after 1.0)**; held until BioMCP 1.0 is published.
