Synthetic: clinpgx

Authored replay rows exercise ClinPGx request selectors and paging. The gene-less example uses the public accession, rsID, drug and level identified in the source reach census. Other fields and rows are synthetic.

The HGNC replies reuse the captured NUDT15 and CYP2C9 rows from the trial variant-codon replay and the withdrawn-table header from the trial gene replay. The subset retains the capture timestamps. The NUDT15 ClinPGx row is an authored fixture. The KMT2B and KMT2D HGNC rows come from the HGNC complete set fetched on 2026-12-09. The ClinPGx replies for MLL2 and NOTAREALGENE are authored copies of the recorded no-match 404, without a fetch time or delay. The UniProt gene-name reply for NOTAREALGENE was recorded live on 2026-12-09.

ClinPGx matches drug names case-sensitively. The CPIC drug replies are authored: warfarin, in either case, carries the public ClinPGx accession PA451906, as CPIC's drug table records it, and the other names have no CPIC row. The ClinPGx drug no-match 404 was recorded from the public API on 2026-12-01 (job j51709). The Platinum compounds row is authored; its chemical accession is public.

The rs999999999 reply is an authored missing-endpoint 404. Its body is the one ClinPGx returns for an unknown API path. It has no acquisition timestamp or simulated delay.
