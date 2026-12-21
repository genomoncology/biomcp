//! Saved article replies (PubMed indexing, iCite, LitSense, LitVar, PubTator, Semantic Scholar,
//! PMC) become BioData records through one public function each, with no network or settings.
use crate::support;

use biomcp_adapters::{icite, litsense, litvar, pmc_oa, pubmed, pubtator, semantic_scholar};
use serde_json::json;
use support::{record, reply};

#[test]
fn pubmed_citation_becomes_its_indexing() {
    let indexing = pubmed::to_indexing(&reply(
        "article/get/synthetic-derived/pubmed/15744cd1309a57e8757f487f9f0526206562be2198bc33f84dfbe78dc70f09ae.json",
    ).unwrap())
    .unwrap();
    let [first] = indexing.as_slice() else {
        panic!("one citation: {indexing:?}");
    };
    let first = record(first).unwrap();
    assert_eq!(first["mesh"][0]["descriptor"], "Alleles", "{first:#}");
    assert!(
        first["affiliations"]
            .as_array()
            .is_some_and(|all| all.len() > 10),
        "every affiliation, without the section's cap of ten: {first:#}"
    );
}

#[test]
fn icite_record_becomes_citation_counts() {
    let counts = icite::to_citation_counts(&reply(
        "article/citations/live/icite/033010d9e3a00dd1a61b5ebab9132949353da5e5464005c8f4cd65ecd388c0a5.json",
    ).unwrap())
    .unwrap();
    let counts = record(counts).unwrap();
    assert_eq!(
        counts,
        json!([{"cited_by": 1045, "cited_by_clinical": 17, "references": 37, "rcr": 20.700718974066667}])
    );
}

#[test]
fn litsense_window_becomes_sentences() {
    let sentences = litsense::to_sentences(&reply(
        "article/litsense/licensed-subset/litsense/68325abd2abb819a17a7f02bdc94cdce1a705f282b312a9712c7e997337d91dd.json",
    ).unwrap())
    .unwrap();
    assert_eq!(sentences.len(), 14);
    let first = record(&sentences[0]).unwrap();
    assert_eq!(first["section"], "METHODS", "{first:#}");
}

#[test]
fn litvar_autocomplete_becomes_candidates() {
    let candidates = litvar::to_candidates(&reply(
        "article/litvar/combined-rsid/litvar/fc6b1d5afd0b75e4a6bf0e07f3062ce1e6810b668fc2af117d13991096c9d60f.json",
    ).unwrap())
    .unwrap();
    assert_eq!(
        record(candidates).unwrap(),
        json!([{"rsid": "rs121434592", "gene": ["AKT1"], "name": "p.E17K", "count": 1590}])
    );
}

#[test]
fn pubtator_export_becomes_annotated_concepts() {
    let documents = pubtator::to_annotations(&reply(
        "article/annotations/synthetic-key-domains/pubtator/9b8cd1569f8a677a1806757a5adeebcb55406cd068cc6cb901e8e0ff8b4f2720.json",
    ).unwrap())
    .unwrap();
    let [concepts] = documents.as_slice() else {
        panic!("one document: {documents:?}");
    };
    let concepts = record(concepts).unwrap();
    assert_eq!(concepts.as_array().map(Vec::len), Some(4), "{concepts:#}");
    assert_eq!(concepts[0]["kind"], "gene", "{concepts:#}");
}

#[test]
fn semantic_scholar_paper_becomes_summary_and_pdf_link() {
    let summary = semantic_scholar::to_tldr(&reply(
        "article/tldr/unidentified/semantic-scholar/47f3cd5f3c0de06c0de5571fd7a6d349b5e940ec3e64cd22725565465a38c6a7.json",
    ).unwrap())
    .unwrap();
    assert!(
        summary.is_none(),
        "a paper without a summary has none: {summary:?}"
    );
    let link = semantic_scholar::to_pdf_link(&reply(
        "article/pdf/publisher-refused/semantic-scholar/45adbfb0d7ba9e6f69bd9622588349696682678df553e2fa1b7758ae9351f6bd.json",
    ).unwrap())
    .unwrap();
    assert_eq!(
        record(link).unwrap(),
        json!({"url": "http://www.cell.com/article/S0092867418302290/pdf", "status": "HYBRID"})
    );
}

#[test]
fn pmc_jats_becomes_figure_captions_and_supplement_files() {
    let figures = pmc_oa::to_figure_captions(&reply(
        "article/fulltext/synthetic/pmc-oa/49e08c62cdb41b37168896d43b3e776b4b5443a14af65a65e4a0454d23e7d901.json",
    ).unwrap())
    .unwrap();
    let figures = record(figures).unwrap();
    assert_eq!(figures[0]["label"], "Figure 1", "{figures:#}");
    let files = pmc_oa::to_supplement_files(&reply(
        "article/fulltext/live-results/pmc-oa/3808c91b6ac26c4af63aa0d26e49f2d29a50e22962f416f02c20854028dd485a.json",
    ).unwrap())
    .unwrap();
    let files = record(files).unwrap();
    assert_eq!(
        files[0]["name"], "41467_2022_29638_MOESM1_ESM.pdf",
        "{files:#}"
    );
    assert_eq!(files[0]["kind"], "pdf", "{files:#}");
}
