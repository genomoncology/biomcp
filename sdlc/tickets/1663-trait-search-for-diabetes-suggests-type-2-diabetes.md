# 1663 — Trait search for diabetes suggests type 2 diabetes

Status: OPEN.

Worth: a trait search for a common word points to the trait people mean, not to rare ones.
Reported by: public issue 296 (genomoncology/biomcp), which names `--trait diabetes` as returning nothing. Retested on 1.0.1, December 23, 2026.

`search gwas --trait diabetes` suggests diabetes insipidus, prediabetes syndrome and family history of diabetes. It doesn't suggest type 2 diabetes mellitus (MONDO_0005148), which has 9,656 associations. `--trait "type 2 diabetes"` does suggest it.

Done when `search gwas --trait diabetes` includes type 2 diabetes mellitus among its suggestions, with the same number of suggestions as today, and `--trait "type 2 diabetes"` still lists it first.
