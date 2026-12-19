//! Public checked query boundaries used by CLI and MCP.
use biodata::Text;
use biomcp_types::GeneInput;
use biomcp_types::Paged;
use biomcp_types::{GeneGet, GeneSearch};
use serde_json::json;
#[test]
fn get_rejects_empty_and_oversized_batches_at_constructor_and_json_boundary() {
    for count in [0, 1, 20, 21] {
        let inputs = vec!["BRAF".parse::<GeneInput>().unwrap(); count];
        assert_eq!(
            GeneGet::new(inputs.clone().into()).is_ok(),
            (1..=20).contains(&count)
        );
        assert_eq!(
            serde_json::from_value::<GeneGet>(json!({"input":inputs})).is_ok(),
            (1..=20).contains(&count)
        );
    }
    for sections in [json!([]), json!(["constraint", "all", "constraint"])] {
        let query: GeneGet =
            serde_json::from_value(json!({"input":["BRAF"],"section":sections})).unwrap();
        assert_eq!(query.sections().len(), sections.as_array().unwrap().len());
    }
    for sections in [
        json!(["Constraint"]),
        json!(["unknown"]),
        json!(null),
        json!("constraint"),
    ] {
        assert!(
            serde_json::from_value::<GeneGet>(json!({"input":["BRAF"],"section":sections}))
                .is_err()
        );
    }
}
#[test]
fn search_checks_selectors_and_page_bounds_at_both_entry_points() {
    for limit in [0, 1, 10, 200, 201] {
        assert_eq!(
            GeneSearch::new(Some(Text::new("BRAF").unwrap()), None, limit, u32::MAX).is_ok(),
            (1..=200).contains(&limit)
        );
        assert_eq!(
            serde_json::from_value::<GeneSearch>(json!({"query":"BRAF", "limit":limit})).is_ok(),
            (1..=200).contains(&limit)
        );
    }
    assert!(GeneSearch::new(None, None, 10, 0).is_err());
    assert!(serde_json::from_value::<GeneSearch>(json!({})).is_err());
    let query: GeneSearch = serde_json::from_value(json!({"band":"9p21.3"})).unwrap();
    assert_eq!(query.limit(), 10);
    assert_eq!(query.offset(), 0);
    assert_eq!(query.at_offset(50).offset(), 50);
}

/// Checked query transformations are a public API contract shared by CLI and MCP.
#[test]
fn term_drops_preserve_every_other_selector_and_restart_the_pool() {
    let original = json!({"text":"words", "gene":"NF2", "variant":"K322",
        "disease":"meningioma", "drug":"drug words", "author":"author words",
        "journal":"journal words", "since":"2000", "until":"2020", "type":"review",
        "source":["pubmed","europepmc"], "sort":"date", "open_access":true,
        "no_preprints":true, "retracted":"exclude", "offset":50,"pool":"old", "limit":20});
    let query: biomcp_types::ArticleSearch = serde_json::from_value(original.clone()).unwrap();
    let drops = query.term_drops();
    assert_eq!(drops.len(), 4);
    for (next, removed) in drops.iter().zip(["text", "variant", "disease", "drug"]) {
        let mut expected = original.clone();
        let fields = expected.as_object_mut().unwrap();
        fields.remove(removed);
        fields.remove("pool");
        fields.insert("offset".into(), json!(0));
        assert_eq!(serde_json::to_value(next).unwrap(), expected);
    }
    for request in [
        json!({"gene":"NF2"}),
        json!({"text":"two words", "gene":"NF2"}),
    ] {
        let query: biomcp_types::ArticleSearch = serde_json::from_value(request).unwrap();
        assert!(query.term_drops().is_empty());
    }
}

/// Every CIViC filter choice maps onto a listed member of BioData's CIViC vocabulary, and no
/// two choices map onto the same member. The choices are read from the published schema, so a
/// choice added later is checked too.
#[cfg(feature = "schema")]
#[test]
fn every_civic_filter_choice_maps_onto_biodata_vocabulary() {
    use biodata::CivicSignificance;
    use biomcp_types::{CivicEvidenceLevel, CivicEvidenceSignificance, CivicEvidenceStatus};
    use std::collections::BTreeSet;
    fn choices<T: schemars::JsonSchema + std::str::FromStr>() -> Vec<T> {
        let schema = serde_json::to_value(schemars::schema_for!(T)).unwrap();
        let listed = schema["enum"].as_array().expect("an enum of choices");
        let parsed: Vec<T> = listed
            .iter()
            .filter_map(|choice| choice.as_str()?.parse().ok())
            .collect();
        assert_eq!(parsed.len(), listed.len(), "every listed choice parses");
        parsed
    }
    let levels: BTreeSet<&str> = choices::<CivicEvidenceLevel>()
        .into_iter()
        .map(|level| level.code().code())
        .collect();
    assert_eq!(levels.len(), 5, "{levels:?}");
    let statuses = choices::<CivicEvidenceStatus>();
    let mapped: BTreeSet<String> = statuses
        .iter()
        .map(|choice| choice.status())
        .inspect(|status| assert!(!status.is_unknown(), "{status:?}"))
        .map(|status| status.as_str().to_owned())
        .collect();
    assert_eq!(mapped.len(), statuses.len(), "{mapped:?}");
    let significances = choices::<CivicEvidenceSignificance>();
    let mapped: BTreeSet<String> = significances
        .iter()
        .map(|choice| choice.significance())
        .inspect(|significance| {
            let evidence = CivicSignificance::from_evidence(significance.as_str().to_owned());
            assert!(
                !evidence.is_unknown(),
                "{significance:?} is an evidence significance"
            );
        })
        .map(|significance| significance.as_str().to_owned())
        .collect();
    assert_eq!(mapped.len(), significances.len(), "{mapped:?}");
}

#[test]
fn article_drug_name_input_skips_boolean_quoted_fielded_and_long_free_text() {
    use biomcp_types::ArticleSearch;
    for (input, expected) in [
        (json!({"drug": "osimertinib"}), Some("osimertinib")),
        (json!({"drug": "(S)-warfarin"}), Some("(S)-warfarin")),
        (
            json!({"text": "(\"EGFR exon 20\" OR \"KRAS G12C\")", "drug": "amivantamab"}),
            Some("amivantamab"),
        ),
        (json!({"text": "imatinib"}), Some("imatinib")),
        (json!({"text": "EX-66"}), Some("EX-66")),
        (
            json!({"text": "Canonical therapy"}),
            Some("Canonical therapy"),
        ),
        (
            json!({"text": "liposomal doxorubicin hydrochloride"}),
            Some("liposomal doxorubicin hydrochloride"),
        ),
        (json!({"text": "BRAF OR NRAS"}), None),
        (json!({"text": "imatinib AND resistance"}), None),
        (json!({"text": "EGFR NOT exon19"}), None),
        (json!({"text": "efficacy and safety"}), None),
        (json!({"text": "\"EGFR exon 20\""}), None),
        (json!({"text": "(osimertinib OR erlotinib)"}), None),
        (json!({"text": "osimertinib[Title/Abstract]"}), None),
        (json!({"text": "TITLE:melanoma"}), None),
        (json!({"text": "kinase*"}), None),
        (
            json!({"text": "acquired resistance mechanisms to osimertinib"}),
            None,
        ),
        (json!({"text": "mechanisms of acquired resistance"}), None),
    ] {
        let query: ArticleSearch = serde_json::from_value(input.clone()).unwrap();
        assert_eq!(
            query.drug_name_input().map(Text::as_str),
            expected,
            "input: {input}"
        );
    }
}

#[test]
fn strict_pubmed_preserves_boolean_phrases_parens_fields_and_skips_connectors() {
    use biomcp_types::ArticleSearch;
    for (input, expected) in [
        (
            json!({"text": "BRAF V600E"}),
            Some("BRAF[Title/Abstract] AND V600E[Title/Abstract]"),
        ),
        (
            json!({"text": "mechanisms of resistance in melanoma"}),
            Some(
                "mechanisms[Title/Abstract] AND resistance[Title/Abstract] AND melanoma[Title/Abstract]",
            ),
        ),
        (
            json!({"text": "(\"EGFR exon 20\" OR \"exon 20 insertion\") AND (amivantamab OR mobocertinib) of cancer"}),
            Some(
                "(\"EGFR exon 20\"[Title/Abstract] OR \"exon 20 insertion\"[Title/Abstract]) AND (amivantamab[Title/Abstract] OR mobocertinib[Title/Abstract]) AND cancer[Title/Abstract]",
            ),
        ),
        (
            json!({"text": "BRAF OR KRAS NOT NRAS"}),
            Some("BRAF[Title/Abstract] OR KRAS[Title/Abstract] NOT NRAS[Title/Abstract]"),
        ),
        (
            json!({"text": "BRAF[Title/Abstract] AND melanoma[Title/Abstract]"}),
            None,
        ),
        (
            json!({"text": "BRAF[MeSH] AND resistance of tumor"}),
            Some("BRAF[MeSH] AND resistance[Title/Abstract] AND tumor[Title/Abstract]"),
        ),
        (
            json!({"text": "\"non-small cell\"[tiab] OR NSCLC"}),
            Some("\"non-small cell\"[tiab] OR NSCLC[Title/Abstract]"),
        ),
        (
            json!({"text": "ALL AND NO"}),
            Some("ALL[Title/Abstract] AND NO[Title/Abstract]"),
        ),
        (
            json!({"gene": "BRAF", "text": "V600E OR V600K"}),
            Some("BRAF[Title/Abstract] AND (V600E[Title/Abstract] OR V600K[Title/Abstract])"),
        ),
        (json!({"text": "of the in"}), None),
        (json!({"text": "(BRAF OR KRAS"}), None),
        (json!({"text": "\"unclosed phrase"}), None),
        (json!({"text": "BRAF OR"}), None),
    ] {
        let query: ArticleSearch = serde_json::from_value(input.clone()).unwrap();
        let actual = query.strict_pubmed().map(|strict| strict.words());
        assert_eq!(actual.as_deref(), expected, "input: {input}");
    }
}

#[test]
fn hyphenated_name_plus_number_detection_excludes_dates_and_adjectives() {
    use biomcp_types::{dehyphenated_name_number, is_hyphenated_name_number};
    for positive in [
        "SERENA-4",
        "KEYNOTE-189",
        "DESTINY-Breast04",
        "MARIPOSA-2",
        "TROPION-Breast-01",
        "ADAURA-2",
        "EX-66",
    ] {
        assert!(
            is_hyphenated_name_number(positive),
            "expected match: {positive}"
        );
    }
    for negative in [
        "CheckMate",
        "HER2-negative",
        "first-line",
        "non-small",
        "Dana-Farber",
        "2024-01",
        "1-4",
        "-SERENA-4",
        "SERENA-",
        "SERENA--4",
        "TITLE:SERENA-4",
    ] {
        assert!(
            !is_hyphenated_name_number(negative),
            "expected non-match: {negative}"
        );
    }
    assert_eq!(
        dehyphenated_name_number("SERENA-4").as_deref(),
        Some("SERENA4"),
        "single hyphen removed"
    );
    assert_eq!(
        dehyphenated_name_number("TROPION-Breast-01").as_deref(),
        Some("TROPION-Breast01"),
        "final hyphen before digits removed"
    );
}

#[test]
fn hyphenated_query_rewrites_preserve_quoted_fielded_and_plain_terms() {
    use biomcp_types::{europepmc_hyphen_phrase, pubmed_hyphen_fallback};
    assert_eq!(
        europepmc_hyphen_phrase("SERENA-4").map(|(s, _)| s),
        Some("(\"SERENA-4\")".to_owned()),
        "standalone hyphenated token becomes parenthesized phrase"
    );
    assert_eq!(
        europepmc_hyphen_phrase("SERENA-4 camizestrant").map(|(s, _)| s),
        Some("(\"SERENA-4\") camizestrant".to_owned()),
        "multi-word query quotes only the hyphenated name"
    );
    assert_eq!(
        europepmc_hyphen_phrase("(SERENA-4 OR SERENA-6)").map(|(s, _)| s),
        Some("(\"SERENA-4\" OR \"SERENA-6\")".to_owned()),
        "tokens inside existing parentheses are quoted without extra parens"
    );
    for unchanged in [
        "\"SERENA-4\"",
        "\"SERENA-4\" camizestrant",
        "CheckMate 067",
        "HER2-negative breast cancer",
        "TITLE:SERENA-4",
        "(\"EX-66\" OR \"Canonical therapy\")",
    ] {
        assert_eq!(
            europepmc_hyphen_phrase(unchanged),
            None,
            "Europe PMC must leave untouched: {unchanged}"
        );
        assert_eq!(
            pubmed_hyphen_fallback(unchanged),
            None,
            "PubMed fallback must leave untouched: {unchanged}"
        );
    }
    assert_eq!(
        pubmed_hyphen_fallback("SERENA-4[tiab]"),
        None,
        "already fielded PubMed term stays untouched"
    );
    assert_eq!(
        pubmed_hyphen_fallback("SERENA-4 camizestrant").map(|(s, _)| s),
        Some(
            "(\"SERENA-4\"[Title/Abstract] OR \"SERENA4\"[Title/Abstract]) camizestrant".to_owned()
        ),
        "PubMed fallback checks both hyphenated and joined title/abstract forms"
    );
}

#[test]
fn without_hyphenated_name_numbers_keeps_only_topical_remainders() {
    use biomcp_types::ArticleSearch;
    let with_drug: ArticleSearch =
        serde_json::from_value(json!({"text": "SERENA-4 camizestrant"})).unwrap();
    assert_eq!(
        with_drug
            .without_hyphenated_name_numbers()
            .map(|q| q.words()),
        Some("camizestrant".to_owned()),
        "dropping SERENA-4 leaves camizestrant"
    );
    let alone: ArticleSearch = serde_json::from_value(json!({"text": "SERENA-4"})).unwrap();
    assert_eq!(
        alone.without_hyphenated_name_numbers(),
        None,
        "dropping sole token yields no search"
    );
    let dated_only: ArticleSearch =
        serde_json::from_value(json!({"text": "SERENA-4", "since": "2024"})).unwrap();
    assert_eq!(
        dated_only.without_hyphenated_name_numbers(),
        None,
        "date filter alone is not a topical fallback"
    );
}

#[test]
fn variant_normalize_explains_missing_version_separately_from_gene_shorthand() {
    use biomcp_types::{CheckedQuery, ErrorMessage, QueryInvalid, VariantNormalize};
    use serde::de::value::MapDeserializer;

    let check = |hgvs: &str| {
        let fields = [("source", "car"), ("hgvs", hgvs)];
        VariantNormalize::from_fields(MapDeserializer::<_, QueryInvalid>::new(fields.into_iter()))
            .unwrap_err()
    };
    for hgvs in [
        "ENST00000397752:c.3028G>A",
        "ENST00000397752(MET):c.3028G>A",
        "NM_000245:c.3028G>A",
        "ENST00000397752.0:c.3028G>A",
    ] {
        assert_eq!(
            check(hgvs).message(),
            Some(ErrorMessage::VariantNormalizeVersion),
            "{hgvs}"
        );
    }
    for hgvs in ["MET:c.3028G>A", "BRAF V600E"] {
        assert_eq!(
            check(hgvs).message(),
            Some(ErrorMessage::VariantNormalizeRoute),
            "{hgvs}"
        );
    }
}
