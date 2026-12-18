# openFDA PMA search page with non-P-number record and absent supplement lookup

The replies were recorded from the public openFDA premarket approval endpoint (`/device/pma.json`) on 2026-12-18 without a key. Original response bytes are kept unchanged in sidecar `.bin` files. Source: https://open.fda.gov/license/ and https://open.fda.gov/terms/. No row or value is invented.

- `--decision-from 2026-11-01 --limit 50`: 50 of 187 native rows (`last_updated` `2026-12-07`). Forty-nine rows carry `P` PMA numbers (`P180040` first through `P230017` last). Row 34 (Pfizer Gelfoam Sterile Sponge, decision date `2026-12-02`) carries `"pma_number": "N18286"`, `"supplement_number": "S042"` — a legacy transitional NDA device stored in openFDA's PMA dataset. Before 1576 this single row caused the whole page to exit 4 with `reason: bad-reply`.
- `get diagnostic P170019 --source fda-pma --supplement S999`: openFDA returns 404 (`No matches found!`), testing guidance to list existing supplements with `get diagnostic P170019 supplements --source fda-pma`.

| Request | Status | Bytes | SHA-256 of body |
| --- | --- | --- | --- |
| `https://api.fda.gov/device/pma.json?limit=50&skip=0&sort=decision_date%3Adesc&search=decision_date%3A%5B2026-11-01%20TO%20%2A%5D` | 200 | 116,580 | `41e8bad486d2305b7d6786e5010e7e906e3c4c6ea2358fe8aa9c8b4315ba976d` |
| `https://api.fda.gov/device/pma.json?search=pma_number%3A%22P170019%22%20AND%20supplement_number%3A%22S999%22&limit=100&skip=0` | 404 | 80 | `57b1e7534d003e4246182162fd2469cdf038de39405056f44fc006715e5496da` |
