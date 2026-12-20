# 1619 — Fix what the last adversarial review found

Status: COMPLETE.
Landed: 4af710ebd172f58fa6ea36e3f66e3d2d60aaad00

## Outcome

1. A DailyMed label read for an application number is refused when the label names a different application. Today `drug/openfda_label/recovery.rs` adds the requested number to the label's own list, so the check in `drug/label_application.rs` always passes. The fix adds it only when the label names no application.
2. The research `search` tool returns FDA device approvals (PMA) with their exact lookup, supplement included. Today it looks for `/pma_number` while rows hold `/header/pma_number`, so it drops them.
3. `release/check_pypi.py` installs the old `biomcp-python==0.7.3` pin in its own environment and imports it, as `release/pypi.md` says.

Found by the adversarial review of df6305cec on 2026-12-20. Finding 1 blocks the release.

## Proof

- A recorded Abrysvo label changed to name another application returns no label text for BLA125769, on the CLI and over MCP. The unchanged recording still reads.
- A research search over the recorded PMA rows returns each one with its own supplement, and fetching a hit returns that supplement.
- `python3 release/check_pypi.py` passes on staged wheels.
