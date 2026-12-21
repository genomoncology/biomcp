# Drug names with spaces

Recorded on 2026-11-17 by `biomcp --fresh --record` without keys in pm job j42207, one record folder per call, merged; every reply is kept unchanged. The sources are public: openFDA Drugs@FDA and drug labels (US government data), Open Targets Platform (CC0) and MyChem.info.

| Call | Requests kept |
| --- | --- |
| `get drug "metamizole sodium" --source drugsfda` | MyChem's name lookup for metamizole sodium, then one Drugs@FDA brand-or-ingredient query for each of the 21 names it states (Novalgin, Analgin, dipyrone and others); none matches |
| `get drug "metamizole sodium" --source openfda-label` | the same name lookup, then one openFDA label query per name; none matches |
| `get drug "dabigatran etexilate" --source fda-drug-recall` | recorded in pm job j42203 (2026-11-17): MyChem's name lookups and ChEMBL copy for the typed name, the openFDA label lookup, and one recall query for the typed name and for each other name the lookups state (Pradaxa, BIBR 1048 and others), each with its own MyChem name lookup; no recall record matches. Since 1405 the Pradaxa query also searches DABIGATRAN ETEXILATE, the molecule of its salt name; that query and its MyChem lookup were recorded on 2026-12-04 in pm job j55127. Since 1422 the label lookup also asks Drugs@FDA which of the labels' applications are Reference Listed Drugs, and the label rule reads a different Pradaxa label, so this call was recorded again whole on 2026-12-08 in pm job j58559 by `scripts/label_choice_fixtures.py`; its replies replace the earlier ones for the same requests (openFDA label name pages keep only the fields a label choice reads) |
| `get drug "domperidone maleate" --source opentargets` | Open Targets' GraphQL drug search for the name and MyChem's name lookup; Open Targets has no drug by that name |

Metamizole is not marketed in the US, so neither FDA source holds a record for it; each reply is absent and names the ChEMBL record MyChem states. Each reply keeps the requested name, spaces included, in `query.input`.
