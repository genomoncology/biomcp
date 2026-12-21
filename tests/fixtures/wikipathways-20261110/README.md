# WikiPathways human gene census

The fixture covers the 1,131 human pathway files in WikiPathways release 20261110. WikiPathways data is distributed under its [CC0 waiver](https://sandbox.wikipathways.org/terms.html).

- `pathways.jsonl` keeps one tuple per pathway. The GPML projection retains the header, DataNode types and IDs, and native cross-references. [Human GPML archive](https://data.wikipathways.org/20261110/gpml/wikipathways-20261110-gpml-Homo_sapiens.zip)
- The JSON projection keeps the pathway identity, organism, revision and every entity ID with the fields the gene route decodes. Valid `type` arrays retain their Entrez Gene entries. Missing or malformed fields retain their original shapes. Each export matches the GPML revision. Seven paths use matching versions from asset history, listed below. [Asset snapshot](https://github.com/wikipathways/wikipathways-assets/tree/243d2e81f3854542b50679f233f182c8027e53e0)
- For WP5098, the fixture uses the GPML and projected JSON from the same source exchanges as the CLI case under `tests/replies/pathway/empty-relations`. Both retain the two entity IDs that cannot supply cross-references.
- `gmt.tsv` keeps the pathway IDs and deduplicated NCBI Gene IDs from the [human GMT](https://data.wikipathways.org/20261110/gmt/wikipathways-20261110-gmt-Homo_sapiens.gmt), independent of the RDF cross-references.
- `hgnc.tsv` keeps the HGNC fields used to resolve and compare genes. It holds rows matching the GPML references, RDF cross-references or GMT IDs, from the [HGNC complete set](https://storage.googleapis.com/public-download-files/hgnc/tsv/tsv/hgnc_complete_set.txt) captured on 2026-11-27. [HGNC terms](https://www.genenames.org/about/terms-of-use/)

| Original download | SHA-256 |
| --- | --- |
| GPML | `400d67f51f951681ab601503380f48eabdb5582fb23a8b4e7a0695ecc7a2b925` |
| GMT | `c41856b2ee245cfbd0b394f5f0be1db9bb6dbebabdd03eaa8de6c8bf2b6315d7` |
| HGNC | `46b83736ec351f15e22331575dce2f08416c5233765b26a08c65e6b42e56b651` |

| Pathway | Matching asset commit |
| --- | --- |
| WP619 | [`82045b0b6668102bec9ecb0519bd02a60989e266`](https://github.com/wikipathways/wikipathways-assets/blob/82045b0b6668102bec9ecb0519bd02a60989e266/pathways/WP619/WP619.json) |
| WP1584 | [`035f8b58d9561f6dbaae447d2e715e83d7db212c`](https://github.com/wikipathways/wikipathways-assets/blob/035f8b58d9561f6dbaae447d2e715e83d7db212c/pathways/WP1584/WP1584.json) |
| WP2113 | [`20428a1a2bbf8d413f07e4b3718b68c2464ae83f`](https://github.com/wikipathways/wikipathways-assets/blob/20428a1a2bbf8d413f07e4b3718b68c2464ae83f/pathways/WP2113/WP2113.json) |
| WP4204 | [`2ecb96405f6797b12213bb85a795805f200eadda`](https://github.com/wikipathways/wikipathways-assets/blob/2ecb96405f6797b12213bb85a795805f200eadda/pathways/WP4204/WP4204.json) |
| WP4786 | [`2441d37ec2eba8dfd3d073cf22e227745a147743`](https://github.com/wikipathways/wikipathways-assets/blob/2441d37ec2eba8dfd3d073cf22e227745a147743/pathways/WP4786/WP4786.json) |
| WP4868 | [`083a83f263a77c2475542303764fd8ab78e84a96`](https://github.com/wikipathways/wikipathways-assets/blob/083a83f263a77c2475542303764fd8ab78e84a96/pathways/WP4868/WP4868.json) |
| WP5095 | [`a36fcbf7a0a06fd01735d41bb3f38050272c6f45`](https://github.com/wikipathways/wikipathways-assets/blob/a36fcbf7a0a06fd01735d41bb3f38050272c6f45/pathways/WP5095/WP5095.json) |
