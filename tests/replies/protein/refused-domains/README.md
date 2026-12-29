# InterPro's refusals

InterPro's own replies to `GET https://www.ebi.ac.uk/interpro/api/entry/interpro/protein/uniprot/ID/?page_size=25`, received with curl on 2026-12-28, one request at a time, in this order. Each delay is the real one.

- P01116: HTTP 503 `Timed out waiting for a free Elasticsearch slot` after 15.8 s at 21:19:49 UTC and again after 19.5 s at 21:25:03 UTC.
- P35222: HTTP 404 after 0.9 s at 21:20:38 UTC, then HTTP 408 `Query timed out` after 36.7 s at 21:25:25 UTC. Only the size of that 404's body, 14 bytes, was kept. It is stored as `{"Error":1040}`, the 14-byte body of the same protein's next 404, at 23:25:36 UTC.
