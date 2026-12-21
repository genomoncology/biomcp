# Antibody name lookup recordings

Public GET replies captured on 2026-11-27. Each recording retains the request
URL, capture time and HTTP status. The MyChem.info search replays project the
original hit IDs, scores and [Guide to PHARMACOLOGY](https://www.guidetopharmacology.org/download.jsp)
fields (CC BY-SA 4.0). Nonessential publisher components were omitted from these projections.

The two record reads are derived controls, not live answers. BioMCP reads a record MyChem keys
by digits alone through the query endpoint (`q=_id:KEY`), and on 2026-12-07 MyChem served both
`187051801` (pembrolizumab) and `178101561` (adalimumab) that way. The replays keep those
recorded requests and replace each answer: `187051801` gets an empty page, standing for the HTTP
404 the record endpoint gave on 2026-11-27, and `178101561` gets one hit with the different ID
`JNGSHFIPKKGHCE-UHFFFAOYSA-N`, which the record endpoint served for it then. They keep the ChEMBL
recovery for a missing or misidentified record under test.

The direct search and molecule replies are from [ChEMBL](https://www.ebi.ac.uk/chembl),
release ChEMBL_37, under [CC BY-SA 3.0](https://chembl.github.io/chembl-licensing/).

The retained first MyChem discovery page for adalimumab has a synthetic terminal count of 50. This replay exercises name spelling or record fallback with a closed candidate set. Multi-page ranking and unfinished coverage have separate replays.
