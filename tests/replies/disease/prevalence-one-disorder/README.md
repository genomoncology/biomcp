Synthetic: orphadata

The Orphadata replies are authored, not captured. They keep the shape of the JSON API's `/rd-epidemiology/orphacodes/{code}` and `/rd-natural_history/orphacodes/{code}` pages, and of its 404 page.

Invented: every disorder name (each starts with "Synthetic"), estimate, region, age of onset and inheritance mode, and PubMed IDs 90000001-90000003, which are above any ID PubMed has issued.

Kept from the API on 2026-12-23: which of these codes had each page, the licence element, the release dates and the short "Query not found" body of its 404 page, which says nothing about any disorder. The codes are the ones MONDO links to MONDO:0009061, MONDO:0007947, MONDO:0015912 and MONDO:0008608, so the join can be tested. Code 870 has both pages, as in the API on 2026-12-24; its pages are the made-up ones for 586 with other invented values.

The OLS and MyDisease replies are unchanged public replies of 2026-12-23, and of 2026-12-24 for trisomy 21 and Down syndrome (MONDO CC BY 4.0, Disease Ontology CC0). `provenance.json` lists them.
