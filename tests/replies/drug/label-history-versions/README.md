# label-history-versions replay

Captured 2026-12-18 from public openFDA Drugs@FDA and NLM DailyMed REST endpoints, combined with the synthetic Aimovig label PDFs from `tests/replies/drug/label-history-aimovig/` (see `tests/replies/drug/label-history-README.md`):

- `drugsfda/`: Aimovig (`BLA761077`) application record, name lookup for `Aimovig`, synthetic label PDFs, and `NDA050176` (discontinued Neosporin cream, with no label documents or SPL set IDs).
- `openfda-label/`: DailyMed SPL history for Aimovig (`b998ed05-94b0-47fd-b28f-cddd1e128fd8`) and empty DailyMed application lookup for `NDA050176`.
