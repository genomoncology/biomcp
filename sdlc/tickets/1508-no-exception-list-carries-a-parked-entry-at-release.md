# 1508 — No exception list carries a parked entry at release

Status: COMPLETE.
Landed: 97036e4482f94862c5348a6dffe459e595f6366a

## Outcome

No exception list carries an entry at release apart from reasoned lines. The two `pending_audit` entries in `crates/biomcp/tests/ratchets/adapter_value_audit.json` get their real classes and reasons, and the class `pending_audit` is removed so it can't return. The live-only help example `get article PPR1295425 fulltext` (`tests/help-examples-live-only.json`) is re-recorded so it replays in the docs check, or replaced by an example that does. If the file is then empty, it and its reader are deleted.

## Why

The 1.0 adversarial review (2026-12-12, finding R3 (b) and (c), blocking): the plan promises the release has no allow-list entries, and "allow list" means every committed list, constant or class that excuses a check. On inspection both audit sites are legitimate: `ctgov/detail.rs` puts `deny_unknown_fields` on BioMCP's own cache struct, and `ctgov/raw.rs:63` refuses an absent array unless the total is 0. Part (a), the `biodata.statement/7` exception, is closed by BioData 1.1.1 and core's re-pin in 1495.

## Keeps

Every check as strict.

## Proof

The ratchets; `make docs-check` with the example replayed; the fast check.

## Report

- Audit: `ctgov/detail.rs` `deny_unknown_fields` on `Detail` is now `identity_refusal` (BioMCP's own cached trial snapshot, as the `fda_cdx/raw.rs` stored-row entry already is); `ctgov/raw.rs` `studies.unwrap_or_default()` is now `legitimate_absence` (the same `check` refuses an absent array unless `totalCount` is 0, as `gwas/raw.rs` is classed). `pending_audit` is no longer an accepted class; `check_inventory_mutations` now plants it on a checked-in entry and expects refusal. The two planted test entries that used it now use `migrated`, so they still fail for the reason they name.
- Help example: `tests/replies/help-examples/europepmc/` gains the Europe PMC `PPR1295425/fullTextXML` reply, the same request (same hash) captured live for `tests/cases/article/preprint/reader.yaml`; the core record was already saved from the 2026-12-08 recording. Docs-check now replays `get article PPR1295425 fulltext` and no longer lists it as live-only. `tests/help-examples-live-only.json`, its reader in `help_examples.rs` and its paragraph in `docs/development.md` are removed.
- Checked: one combined job (ratchets, `make docs-check`, `scripts/check_docs.py`, `make lint`) passed on dbb2cefc4 (m5 pueue 996).
