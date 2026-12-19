# brand-generic-parity

Recorded live on 2026-12-19 from MyChem.info, openFDA FAERS, and ClinicalTrials.gov via `scripts/fill_replays.py --replace`.

The ClinicalTrials.gov `--count-only` search replies were edited in one way: the registry's `nextPageToken` was removed, because the secret scan reads these random cursors as keys and this case asks only for counts (`--count-only`). Every other byte is as recorded.
