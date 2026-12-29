# Slow InterPro replies

InterPro's own replies to `GET https://www.ebi.ac.uk/interpro/api/entry/interpro/protein/uniprot/ID/?page_size=25`, received with curl on 2026-12-28, one request at a time. Bodies are unchanged and each delay is the real one.

- P36888: HTTP 200 after 10.5 s at 21:26:41 UTC, body SHA-256 `32d5b887d34990bd275ba652021369d9b7f6a6e42be69ca1509ac237d5c70007`.
- P10721: HTTP 503 `Timed out waiting for a free Elasticsearch slot` after 15.7 s at 21:21:06 UTC, then HTTP 200 after 15.7 s at 21:26:24 UTC, body SHA-256 `bdb22125a4d01bc8440f06ebb5cf08245b2357055b6fdae0fbb429c2f925f7cc`.
