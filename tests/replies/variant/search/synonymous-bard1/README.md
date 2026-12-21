# Retained synonymous ClinVar search reply

The unchanged public ESearch response was captured at 2026-10-30T03:26:32.776863+00:00. Its 425 bytes have SHA-256 `3a050797e7a46c78d46311ef4cc57903ef6aca29166de566ff38d77e91919039`. The recording stores the original bytes as text.

The original request was `https://eutils.ncbi.nlm.nih.gov/entrez/eutils/esearch.fcgi?db=clinvar&term=BARD1%5BGENE%5D+AND+%22p.Ala613%3D%22%5BVRNM%5D&retmode=json&retmax=50&tool=biomcp`. The replay uses the accepted canonical URL encoder with `%20` for spaces. The decoded request parameters match. The envelope supplies a synthetic zero delay and does not claim a new provider request or measured transport duration.

BioMCP recorded an EFetch reply for those same Variation IDs. The XML projection retains the Variation IDs, gene lists and HGVS lists. Its envelope retains the live request metadata and timing.
