# EMA approval flags, disease search, brand match and local fast path

Medicines rows taken unchanged from EMA's public JSON report on 2026-12-19 (`medicines-output-medicines_json-report_en.json`, timestamp `2026-12-19T06:06:22Z`, 2,778 records) and trimmed to five human medicines:

| Product number | Name | Active substance | Status | Key flags |
| --- | --- | --- | --- | --- |
| `EMEA/H/C/006770` | Beqalzi | sonrotoclax | Opinion (`Positive`) | `conditional_approval: Yes`, `orphan_medicine: No`, `prime_priority_medicine: No` |
| `EMEA/H/C/006363` | Romvimza | vimseltinib dihydrate | Authorised | `orphan_medicine: Yes`, `additional_monitoring: Yes` |
| `EMEA/H/C/004832` | Turalio | pexidartinib | Refused | `orphan_medicine: Yes`, `additional_monitoring: Yes` |
| `EMEA/H/C/006383` | Pimjetmi | pimicotinib hydrochloride | Opinion (`Negative`) | `orphan_medicine: Yes`, `prime_priority_medicine: Yes` |
| `EMEA/H/C/003820` | Keytruda | pembrolizumab | Authorised | all flags `No` |

Only `meta.total_records` is set to `5`. The referrals file keeps the one-row trimmed public referrals reply from `tests/replies/drug/ema-opinion-status/`. No MyChem or ChEMBL replies are stored here, so any exact-name EMA search that tries to wait on MyChem fails.
