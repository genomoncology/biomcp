# Brands asked by their ingredient (1697)

The MyChem, openFDA and Drugs@FDA replies come from keyless recordings and cached public responses on 2026-12-28. The additional cached JSON bodies for 1708 use the replay envelope with zero delay. They are what the sources state for Coumadin, warfarin sodium, Synthroid, Vistaril, Ventolin HFA, Treximet, Glucophage, Plavix, Entresto, Lotrel, Symbicort and ketamine hydrochloride.

DDInter is noncommercial (CC BY-NC-SA), so its files here hold no real rows. They copy the synthetic partitions of `drug/ddinter-synthetic` and add eight invented rows under invented IDs (DDInter9031 to DDInter9037): Warfarin, Levothyroxine, Hydroxyzine, Metformin, Clopidogrel, Salbutamol and Sumatriptan, each with invented partners and levels.

The pair and paging cases add the names in the reported calls to those synthetic partitions, with synthetic IDs and pairs. The synthetic Ketamine and Esketamine entries share a row so that the word index returns both candidates for ketamine. DDInter9048 is a stand-in for the ID in the reported call. The WHO PQ export is the synthetic one from `drug/who-pq-chembl-stalled-synthetic`.

For the reported partner lookup with the label service unavailable, the Treximet label request reuses the synthetic 503 responses from drug/label-unavailable.

Synthetic: ddinter
Synthetic: who-pq
Synthetic: openfda-label

`warfarin sodium` and `Ventolin HFA` are asked without openFDA labels, whose replies for them are 10 MB and settle nothing here.

The ChEMBL case shares these product rows and reads no synthetic interaction files. Its ChEMBL molecule and name replies come from the public ChEMBL API on 2026-12-28 (ChEMBL, CC BY-SA 3.0). The replay stores the original request URL and cached JSON with zero delay.

The second review repeats the December 28 questions about Levolet, Flomax, Septrin, Kaletra, Breztri Aerosphere, Neosporin, Tecfidera, Vumerity, Shingrix, Comirnaty, Suboxone, Lotrel and Symbicort. The NDC directory replies are the public openFDA brand name pages, with the listing's ingredient arrays intact. Empty openFDA responses share the publisher's 404 body. The new ChEMBL, CIViC, MyChem and Drugs@FDA records use public replies, with cached responses stored at zero delay. The extra DDInter names use invented IDs and pairs as above. The synthetic full-name and substring entries distinguish a drug from a word in another drug's name.

The December 29 comparison adds public name lookups for the original alias search and the ingredient checks. In long MyChem product lists the replay keeps one row per brand and generic name, omitting package, dosage form and application details. The label excerpts keep the identifiers, dates, version, openFDA fields and ingredient and product names. Directory excerpts keep product identifiers, names, type, dosage form and active ingredients. No interaction rows were copied from DDInter. Synthetic entries for acetylsalicylic acid, insulin human, acetaminophen and adalimumab test which record is opened. The aspirin and warfarin pair also uses synthetic IDs and severity.

The third review on December 29 adds the cached MyChem records that identify Yasmin and the other reported names. The Combivent Respimat and Airsupra ingredient arrays come from the public directory. The recorded refusals use the synthetic 429 body from `drug/batch-drugsfda`. The added DDInter rows and WHO prequalification export rows are synthetic. The rows exercise the reported spellings, the WHO search counts and both directions of the partner questions.

Synthetic: ndc
Synthetic: drugsfda

The public drug-name replays also use December 29 directory responses for their existing questions. These keep the brand names and active ingredient lists used in the comparison. The synthetic name, paging and failed-lookup cases use the same shape of no-match reply as the recorded directory miss.
