# 1536 — Expand openfda-label find excerpts and attach section_offset pointers

Status: COMPLETE.
Landed: 10346a1261cd609ecf5b87b4d69e271e385ca3ab

## Outcome

`get drug ... label --find` returns richer default excerpt windows (e.g. up to 5 excerpts of ~600 chars instead of 2 × 300 chars) and includes each match's `section_offset` fragment index so callers can jump straight to the matching page without blind paging.

## Why

During the 1.0 persona review (`aa3b57a7`), 5 wasted calls occurred searching a long FDA drug label for a clinical trial name: `crates/biomcp-adapters/src/openfda_label/excerpts.rs` (`EXCERPTS = 2`) and `excerpt_text.rs` (`EXCERPT_CHARS = 300`) truncated the matching table mid-header and gave no `section_offset` pointer to read the surrounding fragment.

## Decisions

- Jarvis/Ian (2026-12-15): Scheduled for **1.0.1 (after BioMCP 1.0 ships)**.
- PM decision (2026-12-15): Raise default excerpt count/length (staying within the ~16 KiB reply budget) and include `section_offset` on each excerpt match so one follow-up call reads the exact table/fragment.

## Starts from

- `crates/biomcp-adapters/src/openfda_label/excerpts.rs`
- `crates/biomcp-adapters/src/openfda_label/excerpt_text.rs`

## Keeps

Existing `--find` matching semantics, byte-budget safety, and schema compatibility (bump schema major if adding a new field requires one).

## Proof

Outside-in replay test on a long FDA label fixture verifies `--find` returns >2 excerpts up to ~600 chars and includes the exact `section_offset` pointer to the matching fragment.

## Defers

Scheduled for **1.0.1 (after 1.0)**.
