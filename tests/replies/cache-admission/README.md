# Cache admission replies

The Cellosaurus MOLM13 count reply (`format=txt`, `rows=0`) was recorded live in pm job j41475 and is stored inline as a `text` body, unchanged, because this set's fixture loader reads every reply file as JSON.

The empty MyChem search control uses a cached public MyChem copy of ChEMBL for imatinib (ChEMBL, CC BY-SA 3.0). The replay retains both molecule IDs and preferred names. It omits synonym arrays to isolate the preferred-name lookup from retries on other words. The malformed and empty native search responses are unchanged.
