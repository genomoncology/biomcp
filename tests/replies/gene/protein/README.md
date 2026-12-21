# Protein case recordings

Job j9066 captured the UniProt accession requests for CDKN2A and TP53 and the missing MyGene CDKN2A identity through shared transport on 2026-10-24. Those captures are no longer kept here, because no case or test read them; the edited fixture below derives from them.

The first capture attempt failed before saving a reply because UniProt served two gzip layers with one Content-Encoding header. A bounded wire probe on the build machine confirmed that one decompression left gzip magic and a second exposed JSON. An identity-encoding request returned plain JSON. The endpoint now declares identity encoding; other endpoints retain their existing behavior. No repeated decompression is implemented.

The synthetic-optional directory is an edited fixture, not an observed provider failure. Its UniProt reply is that capture with no delay and with invalid values added to optional function and subcellular location fields. The adapter contract test edits it further in an isolated temporary directory.
