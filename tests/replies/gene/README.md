# Gene command recordings

The main HGNC records reuse the reviewed TSV slices in ../hgnc. The five single-ID MyGene.info POST identities were captured through the transport in the public adapter on 2026-10-24.

The main complete-set fixture also includes HPSE (HGNC:5164), fetched from https://rest.genenames.org/fetch/hgnc_id/HGNC:5164 with Accept: application/json on 2026-10-24. hpse-source.json retains that public reply. Its named fields are projected onto the existing TSV columns; lists use the published pipe separator, dates retain their date portion, and missing columns remain empty. No complete-set download was repeated. The HPA cases use newly captured single-10855 and joint-673/10855 MyGene requests through the shared transport.
