# 1508 — No exception list carries a parked entry at release

Status: OPEN.

## Outcome

No exception list carries an entry at release apart from reasoned lines. The two `pending_audit` entries in `crates/biomcp/tests/ratchets/adapter_value_audit.json` get their real classes and reasons, and the class `pending_audit` is removed so it can't return. The live-only help example `get article PPR1295425 fulltext` (`tests/help-examples-live-only.json`) is re-recorded so it replays in the docs check, or replaced by an example that does. If the file is then empty, it and its reader are deleted.

## Why

The 1.0 adversarial review (2026-12-12, finding R3 (b) and (c), blocking): the plan promises the release has no allow-list entries, and "allow list" means every committed list, constant or class that excuses a check. On inspection both audit sites are legitimate: `ctgov/detail.rs` puts `deny_unknown_fields` on BioMCP's own cache struct, and `ctgov/raw.rs:63` refuses an absent array unless the total is 0. Part (a), the `biodata.statement/7` exception, is closed by BioData 1.1.1 and core's re-pin in 1495.

## Keeps

Every check as strict.

## Proof

The ratchets; `make docs-check` with the example replayed; the fast check.
