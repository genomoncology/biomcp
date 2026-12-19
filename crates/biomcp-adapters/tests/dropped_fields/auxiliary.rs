//! Request specifications that share a source ID with another adapter request.
use super::{Format, check_request, documents, trial};
use biomcp_adapters::{
    chembl, clingen, clinvar, dailymed, drugsfda, fda_pma, gnomad, hgnc, hpo, monarch, orphadata,
    semantic_scholar,
};
use biomcp_fetch::SourceSpec;
use libtest_mimic::Trial;
use serde_json::json;

macro_rules! request {
    ($name:ident, $spec:path, $recording:literal, $format:expr, $companions:expr, |$leg:ident| $project:expr) => {
        request!(
            $name,
            $spec,
            $recording,
            $format,
            $companions,
            |_fetch, $leg| $project
        )
    };
    ($name:ident, $spec:path, $recording:literal, $format:expr, $companions:expr, |$fetch:ident, $leg:ident| $project:expr) => {
        (
            &$spec,
            trial(stringify!($name), || {
                check_request(
                    &$spec,
                    $recording,
                    $format,
                    $companions,
                    include_str!(concat!(stringify!($name), ".txt")),
                    |$fetch, $leg| Ok($project?),
                )
            }),
        )
    };
    ($name:ident, $spec:path, $recording:literal) => {
        (
            &$spec,
            trial(stringify!($name), || {
                documents::check(
                    &$spec,
                    $recording,
                    include_str!(concat!(stringify!($name), ".txt")),
                )
            }),
        )
    };
}

macro_rules! requests {
    ($($case:expr),+ $(,)?) => {
        pub(super) fn requests() -> Vec<(&'static SourceSpec, Trial)> {
            vec![$($case),+]
        }
    };
}

requests![
    request!(
        dailymed,
        dailymed::SPEC,
        "drug/label-currency/openfda-label/4fa35a5abdd48ea50b14f9581f0f2fcd810959c97a9857d20e3d8848f6d6e3bf.json",
        Format::JsonTextRows("/data"),
        false,
        |leg| dailymed::current(leg, dailymed::Filter::Name(&biodata::text!("Gavreto")))
    ),
    request!(
        hgnc_omim,
        hgnc::OMIM_SPEC,
        "disease/orphanet-id/hgnc/41afbcce6ca3458235524ea481860fc1103730e7d06daedda3b3b0c755b6e3ad.json",
        Format::JsonRows("/response/docs"),
        false,
        |leg| hgnc::omim_genes(leg, &"OMIM:134797".parse()?)
    ),
    request!(
        clingen_region,
        clingen::REGION_SPEC,
        "gene/regions/clingen/9028e9ab70166a8635ef9d916791210f63454598b80c7e082eb965997e8e88a3.json",
        tsv(5),
        false,
        |leg| clingen::regions(leg, clingen::RegionFind::Band("16p11.2"))
    ),
    request!(
        clingen_actionability,
        clingen::actionability::SPEC,
        "gene/clingen-actionability/clingen/673dbceda6312e6d9955d42c4220ea719756f7135e87f8cfa31235493536e1e0.json",
        tsv(0),
        false,
        |leg| clingen::actionability::curations(
            leg,
            &"FGF23".parse()?,
            clingen::actionability::Context::Adult
        )
    ),
    request!(
        gnomad_release,
        gnomad::release::SPEC,
        "gene/constraint/release-selection/gnomad/b2175614bfa3d9b6db5d3e81cab31ebd083ff192015fab07e6881a10c707f417.json",
        tsv(0),
        false,
        |fetch, leg| {
            use biomcp_adapters::decl::{Bundle, BundleReply};
            use biomcp_types::ConstraintRelease;

            let release = ConstraintRelease::V4_1;
            let BundleReply::Standard(import, _) = Bundle::gnomad_constraint(release).sync(fetch)
            else {
                return Err("gnomAD did not return a standard bundle".into());
            };
            import?;
            let gene = serde_json::from_value(json!({
                "hgnc_id": "HGNC:11998", "symbol": "TP53", "ensembl_id": "ENSG00000141510",
                "status": "approved"
            }))?;
            gnomad::release::constraints(leg, release, &[&gene])
        }
    ),
    request!(
        hpo_release,
        hpo::release::SPEC,
        "disease/hpo-release/hpo/7838dbde45f1c6d28f89ce668c94b3f64ab4a7c7b9d87d73b21e49d3e4c92f92.json",
        tsv(3),
        true,
        |leg| {
            let terms = [
                "HP:0001083".parse()?,
                "HP:0000098".parse()?,
                "HP:0001634".parse()?,
            ];
            let query = serde_json::from_value(json!({"source":"hpo","phenotype":terms}))?;
            hpo::release::search(leg, &query, "v2099-01-01", &terms)
        }
    ),
    request!(
        clinvar_gene_counts,
        clinvar::GENE_COUNTS,
        "gene/clinvar/clinvar/7ab20285e9242e6efad899d4c8e8b8b61074015a554d320002e6afd1dbc1edb0.json",
        Format::Json,
        true,
        |leg| clinvar::gene_counts(leg, 672)
    ),
    request!(
        monarch_phenotype_matches,
        monarch::phenotype::matches::SPEC,
        "phenotype/set-ranks/monarch/53eda409b904a04b6f4ddd4f1ec9d35ae88ba50dd29403581dc9041f02478256.json",
        Format::Json,
        false,
        |leg| {
            let query = serde_json::from_value(json!({
                "text":"HP:0001263,HP:0001252,HP:0001250", "limit":2,
                "metric":"jaccard-similarity", "search_mode":"full"
            }))?;
            monarch::phenotype::matches::search(leg, &query)
        }
    ),
    request!(
        chembl_target_counts,
        chembl::TARGET_COUNTS,
        "protein/chembl-targets/chembl/b074bb3cb13ad1b6db7e60059e6ced9398f7644f81e79f9534b94847ce619b2f.json",
        Format::JsonRows("/assays"),
        true,
        |leg| chembl::protein_targets(leg, &"O75417".parse()?, 5)
    ),
    request!(
        semantic_scholar_recommendations,
        semantic_scholar::RECOMMEND_SPEC,
        "article/recommendations/single/semantic-scholar/3635cb8d5df7d0b6cdb3c77b389de00056cb1916b2710c938b5c3b58cd8deace.json",
        Format::JsonRows("/recommendedPapers"),
        false,
        |leg| semantic_scholar::recommendations(leg, &["34096690".parse()?], &[], 5)
    ),
    request!(
        drugsfda_documents,
        drugsfda::DOCUMENTS,
        "drug/label-currency/drugsfda/c7d29464a17e06c295fdc01f720ec209db122e8e6bdba545ad84933e18bed13a.json"
    ),
    request!(
        fda_pma_documents,
        fda_pma::DOCUMENTS,
        "diagnostic/pma-summary-find/fda-pma/de2c2f69831314028261780ff0a88ee2095df7e6df69f167288d56fb7f705c8b.json"
    ),
    request!(
        orphadata_api,
        orphadata::API_SPEC,
        "disease/orphadata-api/orphadata/11f59c80ecc7a40088ea51d5d63d46bece2492078b2061fa980000aa859781b2.json",
        Format::Json,
        false,
        |leg| {
            let id = "ORPHA:119".parse()?;
            Ok::<_, Box<dyn std::error::Error>>((
                orphadata::api_card(leg, &id)?,
                orphadata::api_omim_xrefs(leg, &id)?,
            ))
        }
    ),
];

const fn tsv(preamble_lines: usize) -> Format {
    Format::Csv {
        delimiter: b'\t',
        preamble_lines,
    }
}
