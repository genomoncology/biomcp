# gnomAD constraint release fallback

HGNC published-file fixtures are reused from `release-selection` with TP53 and BCR. The gnomAD GraphQL recordings hold the live constraint replies for TP53 alone (`1f31a0...`, reused from `gene/constraint`) and for TP53 and BCR together (`956d6f...`, captured from `https://gnomad.broadinstitute.org/api` on 2026-12-19). No versioned constraint table is stored in this replay so explicit `--constraint-release` reads exercise the live-read fallback in `next`.
