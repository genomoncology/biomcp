# Hefiya and Drugs@FDA market names

The keyless `biomcp --record` call `get drug Hefiya markets --source drugsfda` recorded these replies on 2026-12-01 in pm job j52339. The request URL and HTTP status are in each recording. The request for `Humira` was captured separately as a keyless native GET and wrapped for replay with its body unchanged.

| Source and request | HTTP status | Native result |
| --- | --- | --- |
| Drugs@FDA brand or active ingredient phrase `Hefiya` | 404 | `NOT_FOUND`, zero results |
| Drugs@FDA brand or active ingredient phrase `ADALIMUMAB` | 200 | 11 applications, including `HUMIRA`, `BLA125057`, `Prescription` |
| Drugs@FDA exact application `BLA125057` | 200 | `HUMIRA`, `BLA125057`, `Prescription` |
| Drugs@FDA brand or active ingredient phrase `Humira` | 200 | `HUMIRA`, `BLA125057`, `Prescription` |
| openFDA labels brand or generic name phrase `Hefiya` | 404 | `NOT_FOUND`, zero results |
| MyChem.info query `Hefiya` | 200 | Zero hits |
| MyChem.info native ChEMBL fields for `Hefiya` | 200 | ChEMBL record `CHEMBL1201580` supplies the preferred name `ADALIMUMAB` |

The FDA data in these recordings is public domain under CC0. [openFDA data license](https://open.fda.gov/license/)

The MyChem.info recordings keep the zero-hit reply and one record from ChEMBL release `ChEMBL_37`, distributed under CC BY-SA 3.0. [ChEMBL](https://www.ebi.ac.uk/chembl/) · [ChEMBL licensing](https://chembl.github.io/chembl-licensing/) · [MyChem.info release metadata](https://mychem.info/v1/metadata)

The recorded bodies are unchanged. BioMCP's complete-name filter keeps one of the 11 Drugs@FDA applications for `ADALIMUMAB`.
