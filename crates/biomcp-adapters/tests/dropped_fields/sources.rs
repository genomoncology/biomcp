use super::{Check, Format, check, trial};
use serde_json::json;

use biomcp_adapters::{
    cpic, ctgov, faers, hotspots, hpa, hpo, interpro, litsense, maude, monarch, mutalyzer, nci,
    orcid, pubtator, string_db, variantvalidator,
};
use biomcp_types::{PgxSearch, PhenotypeGet};

const CTGOV_CAPTURE: &str = "trial/get/NCT04303780/ctgov/2a717e30f4d99aff554b4c5972dbcdfb329fc58a0b620d06354171fb2df9d49b.json";
const CTGOV_DROPS: &str = include_str!("ctgov.txt");

fn project_trial(
    _: &biomcp_fetch::Fetch,
    leg: &biomcp_fetch::Leg<'_>,
) -> Check<ctgov::detail::Detail> {
    Ok(ctgov::detail::get(leg, "NCT04303780".parse()?)?.0)
}

fn ctgov() -> Check {
    check(
        CTGOV_CAPTURE,
        Format::Json,
        false,
        CTGOV_DROPS,
        project_trial,
    )
}

fn an_unknown_protocol_field_breaks_the_inventory() -> Check {
    let mut replay = super::Replay::open(CTGOV_CAPTURE, false)?;
    let mut body = replay.body()?;
    let protocol = body
        .get_mut("protocolSection")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or("recorded protocol")?;
    protocol.insert("publisherNewField".into(), json!("present upstream"));
    let mut actual = super::inventory(
        CTGOV_CAPTURE,
        &mut replay,
        &body,
        Format::Json,
        project_trial,
    )?;
    let field = "/protocolSection/publisherNewField";
    let failure = super::verify(CTGOV_CAPTURE, CTGOV_DROPS, &actual)
        .err()
        .ok_or("unknown source field passed inventory")?;
    assert!(
        failure.to_string().contains(field),
        "report the new source field"
    );
    assert!(
        actual.remove(field),
        "include the unknown field among dropped paths"
    );
    super::verify(CTGOV_CAPTURE, CTGOV_DROPS, &actual)
}

fn an_empty_page_cannot_define_an_inventory() -> Check {
    const CAPTURE: &str = "variant/id-forms/myvariant/752ded2f07fc01156d13b907a613b32e56f3cb7950c4c3152c18396bae9e1d76.json";
    let failure = check(
        CAPTURE,
        Format::JsonRows("/hits"),
        false,
        "",
        |_fetch, leg| {
            Ok(myvariant::lookup(
                leg,
                "clinvar.variant_id:13961",
                biodata::Build::GRCh38,
            )?)
        },
    )
    .err()
    .ok_or("empty source page passed inventory")?;
    assert!(
        failure.to_string().contains("no rows"),
        "report empty native rows"
    );
    Ok(())
}

use biomcp_adapters::{
    allele_registry, cellosaurus, chembl, civic, clinpgx, complex_portal, dbsnp, drugsfda, erepo,
    europepmc, fda_510k, fda_crl, fda_device_recall, fda_drug_recall, fda_pma, gnomad, gwas, icite,
    litvar, mychem, mydisease, myvariant, nih_reporter, ols, oncokb, openfda_label, opentargets,
    pubmed, reactome, seer, semantic_scholar, uniprot,
};
use biomcp_types::ArticleSort;

/// A PGx search sent as typed, as the query layer's exact-term escape sends one (1426).
#[expect(
    clippy::disallowed_methods,
    reason = "An adapter test sends its search as typed (1426)"
)]
fn typed(query: PgxSearch) -> biomcp_types::ResolvedSearch<PgxSearch> {
    biomcp_types::ResolvedSearch::as_typed(query)
}

macro_rules! query {
    ($($json:tt)*) => {
        serde_json::from_value(json!($($json)*))?
    };
}

inventory_trials![
    trial("ctgov", ctgov),
    trial(
        "an_empty_page_cannot_define_an_inventory",
        an_empty_page_cannot_define_an_inventory
    ),
    trial(
        "an_unknown_protocol_field_breaks_the_inventory",
        an_unknown_protocol_field_breaks_the_inventory
    ),
    source!(
        nci,
        "nci/adapter-values/nci/0ff7f0680eaac3c3449fdeaf1991cb1d45fc79a573dd082b98072969924be141.json",
        |leg| nci::get(leg, "NCT05136196".parse()?).map(|(detail, _)| detail)
    ),
    source!(
        faers,
        "adverse-event/faers-recorded-labels/faers/df82d5e9e15361c3af7d4441e80b1c12912d49210b1b005f8820c4d86b353d01.json",
        Format::JsonRows("/results"),
        false,
        |_fetch, leg| faers::detail::get(leg, &"27298481".parse()?)
    ),
    source!(
        maude,
        "adverse-event/received-counts/maude/a66c195ab8f2889370df4713df885098ee3346fe58f671a671ade9b110389f5c.json",
        Format::JsonRows("/results"),
        false,
        |_fetch, leg| maude::search(
            leg,
            &query!({
                "source":"maude", "text":"insulin pump", "received_from":"2024-01-01",
                "received_to":"2024-12-31", "limit":1
            })
        )
    ),
    source!(
        cpic,
        "pgx/cpic-drug-discovery/cpic/dc053971ed18acf8b0623095d57660493010894437f8b8379f16ae1d34382933.json",
        |leg| {
            let query: PgxSearch =
                serde_json::from_value(json!({"drug":"warfarin","source":"cpic","limit":7}))?;
            cpic::search(leg, &typed(query))
        }
    ),
    source!(
        hotspots,
        "variant/hotspots-caid/hotspots/ce16a52f7273398e212b7a2936a6632ef8fd69f2a4c5e4dc750bf38ffdbe4fe8.json",
        |leg| hotspots::gene(leg, &"BRAF".parse()?)
    ),
    source!(
        hpa,
        "gene/expression/hpa/e4e87df6f04fe798b33820464253401a35ceefcc7d40cdd966adfc68d5bf56b6.json",
        |leg| hpa::expression(leg, &"ENSG00000066405".parse()?)
    ),
    source!(
        hpo,
        "phenotype/obsolete/hpo/a89b5180038dd8cdba2cad315ef8606429f9b3094a3426283811d69c253ca2ba.json",
        |leg| {
            let query: PhenotypeGet =
                serde_json::from_value(json!({"id":"HP:0000057","source":"hpo"}))?;
            hpo::get(leg, &query)
        }
    ),
    source!(
        interpro,
        "protein/examples/interpro/af1cf634fa4548e459a8749e851eb0b636824e9713f2decc18b7be13b1e7fdca.json",
        Format::JsonRows("/results"),
        false,
        |_fetch, leg| interpro::page(leg, &"P00533".parse()?, None, 25)
    ),
    source!(
        litsense,
        "article/litsense/licensed-subset/litsense/68325abd2abb819a17a7f02bdc94cdce1a705f282b312a9712c7e997337d91dd.json",
        |leg| litsense::search(leg, "xqzvw zzyzxq kinase")
    ),
    source!(
        monarch,
        "phenotype/obsolete/monarch/28b0b950b9ff7d0aa328af7dda100884ad8ec815bf539397012c75d1d1da89da.json",
        |leg| {
            let query: PhenotypeGet =
                serde_json::from_value(json!({"id":"HP:0000057","source":"monarch"}))?;
            monarch::phenotype::get(leg, &query)
        }
    ),
    source!(
        mutalyzer,
        "variant/adapter-values/mutalyzer/mutalyzer/0777682dc5ded283b48176a5fd5b6edd316b9f68879a26a39deb55ed93d1087e.json",
        |leg| mutalyzer::normalize(leg, "NM_004333.4:c.1799T>A")
    ),
    source!(
        variantvalidator,
        "variant/normalization/variantvalidator/variantvalidator/3e97ce615c9ffbb3ccf4a32f45c50ec61c3275b128f6199d0c94ac14dfb20c61.json",
        |leg| variantvalidator::normalize(leg, "NM_004333.4:c.1799T>A", biodata::Build::GRCh38)
    ),
    source!(
        orcid,
        "orcid/visibility/orcid/2b31473964f95f3eb40644f2f369b986916425802f8b7040537a48fd09b69485.json",
        Format::JsonRows("/group"),
        false,
        |_fetch, leg| orcid::works(leg, &"0000-0000-0000-0925".parse()?)
    ),
    source!(
        pubtator,
        "article/annotations/live/pubtator/9b8cd1569f8a677a1806757a5adeebcb55406cd068cc6cb901e8e0ff8b4f2720.json",
        Format::JsonRows("/PubTator3"),
        false,
        |_fetch, leg| pubtator::annotations(leg, &["33123537".parse()?])
    ),
    source!(
        string_db,
        "protein/string-interactions/string-db/2b6093537f10ad8055f6fa9a67cb15f543e5ac75a4244acad118f5794097b667.json",
        |leg| string_db::partners(leg, &"Q14191".parse()?)
    ),
    source!(
        car,
        "variant/id-forms/car/0166319161158cc3ea119c855cc84e61a90691e42236715f623817a2eab0e883.json",
        Format::JsonRows("/genomicAlleles"),
        false,
        |_fetch, leg| allele_registry::by_id(leg, "CA123643")
    ),
    source!(
        cellosaurus,
        "cell-line/examples/cellosaurus/c491ddafedf4f0a4c071cde7727989f8a9b3b752ff52b20c8d044ebfc3c78e35.json",
        |leg| cellosaurus::get(leg, &"CVCL_0004".parse()?, None)
    ),
    source!(
        chembl,
        "drug/name-get/chembl/859a8e0b2352369e8cf068bee83084505b4f47f5e57e8b91c40fb9dc0c53080b.json",
        |leg| chembl::molecule(leg, &"CHEMBL941".parse()?).map(|(row, _)| row)
    ),
    source!(
        civic,
        "gene/civic/civic/8d9a011fbaf4497c5d5f2038927539332fa4a73e4d1c66af3c0b18e808572116.json",
        |leg| civic::genes(leg, &[("TP53".parse()?, "7157".parse()?)])
    ),
    source!(
        clinpgx,
        "pgx/clinpgx-discovery/clinpgx/27c35ae987bbcda21016d038c1681af3d10edcb1aa71b86ade4df6c7bfc31b58.json",
        Format::JsonRows("/data"),
        false,
        |_fetch, leg| clinpgx::search(
            leg,
            &typed(query!({"variant":"rs12777823","source":"clinpgx"})),
            None
        )
    ),
    source!(
        complex_portal,
        "protein/examples/complex-portal/3eed3a61046e8832efec314f3e32445323887c24c430a34ef28bfba1cca3e8c9.json",
        |leg| complex_portal::members(leg, &"CPX-715".parse()?, &"P00533".parse()?)
    ),
    source!(
        drugsfda,
        "drug/name-get/drugsfda/56472d6dfccdf8f19a1899d79c4144c44701106dc65d545c10054bdb01b7d65e.json",
        Format::JsonRows("/results"),
        false,
        |_fetch, leg| drugsfda::get(leg, &"NDA001111".parse()?)
    ),
    source!(
        erepo,
        "variant/assertions/erepo-current/erepo/1337f10f476a2da88b508b4b042c1bf8981e4b4d9dc129f582c2b11e651d9960.json",
        Format::JsonRows("/data"),
        false,
        |_fetch, leg| erepo::assertions(leg, "CA000434", None)
    ),
    source!(
        europepmc,
        "article/get/doi/europepmc/36cd55da4b27e4b6fb7fb2c860fe02222e5fcc212b51168f9155021706fd707e.json",
        |leg| europepmc::core(leg, &"PPR1191464".parse()?).map(|(article, _)| article)
    ),
    source!(
        fda_510k,
        "diagnostic/510k-de-novo/fda-510k/e65a8bac7595bc8c5f3642eb830af11348305e503c60b39fe2be806014ec6843.json",
        Format::JsonTextRows("/results"),
        false,
        |_fetch, leg| fda_510k::get(leg, &query!({"id":"K233537","source":"fda-510k"}))
            .map_err(|failure| failure.error)
    ),
    source!(
        fda_crl,
        "drug/fda-crl/fda-crl/373baf1a9a0923aa4b62fede24caa49bf5848356b91dc6cb6abc78f7074346c4.json",
        Format::JsonRows("/results"),
        false,
        |_fetch, leg| fda_crl::fetch_letters(leg, "application_number:\"NDA 219624\"")
    ),
    source!(
        fda_device_recall,
        "diagnostic/native-recall-dates/fda-device-recall/a6e71a5b6685a2461e870e9521ab4b8efbac58e657fd171a10217a2ac7342735.json",
        Format::JsonRows("/results"),
        false,
        |_fetch, leg| fda_device_recall::enforcement_only(leg, &"Z-0991-2025".parse()?)
            .map_err(|failure| failure.error)
    ),
    source!(
        fda_drug_recall,
        "drug/recall-declined-records/fda-drug-recall/c3fdfa3083261df88227a536f2188ce02cd0c9125e9c7bbed22ac08cf9eafe63.json",
        Format::JsonRows("/results"),
        false,
        |_fetch, leg| fda_drug_recall::get(leg, &"D-502-2013".parse()?)
            .map_err(|failure| failure.error)
    ),
    source!(
        fda_pma,
        "diagnostic/pma-name-applicant/fda-pma/5ad323ba450c4e69807b6f81e725732812391b7fb9aeb072516a8e85a3d9d79e.json",
        Format::JsonRows("/results"),
        false,
        |_fetch, leg| fda_pma::search(leg, &query!({"manufacturer":"Tempus","source":"fda-pma"}))
    ),
    source!(
        gnomad,
        "gene/constraint/gnomad/16ad9fd9f7f584b3a61dcf5dae2077bf7ba3dd4ad5175a6e0fae75fece584618.json",
        |leg| gnomad::constraints(leg, &["ENSG00000141510".parse()?])
    ),
    source!(
        gwas,
        "gwas/association-scope/gwas/6ea2c17a92efc171b8af2a9f28ac17e28c9eed08f477b8be4809ba6f18b454d3.json",
        |leg| gwas::get::association(leg, "association:62069681".parse()?)
    ),
    source!(
        icite,
        "article/citations/live/icite/2fa5d0d4dc8db3146ab8ac07527dce3aaef9cff87e3b5b94ebeb87053cd199b0.json",
        Format::JsonRows("/data"),
        false,
        |_fetch, leg| icite::publications(leg, &["33123537".parse()?])
    ),
    source!(
        dbsnp,
        "same-question/variant-merged-rs/dbsnp/50c8de3ee6603c4a86050ac00d3f8eb900d1950467ef7cc382d012e06366f888.json",
        |leg| dbsnp::merged_into(leg, &"rs4134713".parse()?)
    ),
    source!(
        litvar,
        "article/litvar/akt1-rsid-citations/litvar/fc6b1d5afd0b75e4a6bf0e07f3062ce1e6810b668fc2af117d13991096c9d60f.json",
        |leg| litvar::select(leg, None, "rs121434592")
    ),
    source!(
        mychem,
        "drug/source-aliases-review-evidence/mychem/1d181f0956c7477f8a0cde813bfb9faea92a309d685840ae4e68b33faccdfcee.json",
        |leg| mychem::get(leg, "KTUFNOKKBVMGRW-UHFFFAOYSA-N")
    ),
    source!(
        mydisease,
        "disease/native-mydisease/mydisease/a42bcd0787354a28a9b9d27d7066eb4f1c17ab3d945137b7f44ce5a9271dc35d.json",
        |leg| mydisease::mondo_annotation(leg, &"MONDO:0007254".parse()?)
    ),
    source!(
        myvariant,
        "variant/candidate-search-build/myvariant/4ab72b87973630a166a80f7ea74b8ab7d79045fd4b1b51a8db406aac67535d4d.json",
        Format::JsonRows("/hits"),
        false,
        |_fetch, leg| myvariant::population_lookup(leg, "rs35054928", biodata::Build::GRCh38)
    ),
    source!(
        nih_reporter,
        "grant/search/nih-reporter/d15c593deb03de6b7664f37f8a412f2362d8851ebc951d7d2517f22afa2d3e06.json",
        Format::JsonRows("/results"),
        false,
        |_fetch, leg| nih_reporter::search(leg, &query!({"investigator":"Pasi Janne","limit":3}))
    ),
    source!(
        ols,
        "disease/ols-xrefs-invalid-targets/ols/1b77625d281af6e57d378908e1499e4425b24a84ef057d11f0a50a09151ecf80.json",
        Format::JsonRows("/_embedded/terms"),
        false,
        |_fetch, leg| ols::get(
            leg,
            &query!({"id":"MONDO:0016512","source":"ols","ontology":"mondo"})
        )
    ),
    source!(
        oncokb,
        "gene/oncokb-synthetic/data/oncokb/9d8b227cb867f6f08cd10c25fa4ed6d734504dadc351cbb8ca814c80ac758f5f.json",
        |leg| oncokb::gene(leg, &"TP53".parse()?, "7157".parse()?)
    ),
    source!(
        openfda_label,
        "drug/label-holder-recovery/openfda-label/0c4e9a06e9a39a59d0781ebc2d61a45ba4cc2ecf88d12fe9fd75d1dd08031923.json",
        Format::JsonRows("/results"),
        false,
        |_fetch, leg| openfda_label::get(leg, &"c24655e5-796e-4127-b716-92f08d649c83".parse()?)
    ),
    source!(
        opentargets,
        "drug/opentargets-target-member-optional/opentargets/18cdb0a5c7e35a1500e7838e7faa70cb04c13d2591fbe703799fbacad642fbc1.json",
        |leg| opentargets::drug(leg, &"CHEMBL3301579".parse()?).map(|(row, _)| row)
    ),
    source!(
        pubmed,
        "article/search/live/pubmed/274b09b17eb4a68f250dbcd189a8acd7239305ea7a5530ea1f6db46c2672fc8c.json",
        Format::JsonRows("/esearchresult/idlist"),
        false,
        |_fetch, leg| pubmed::search_ids(leg, "AKT1 AND E17K", ArticleSort::Rank, None)
    ),
    source!(
        reactome,
        "pathway/native/reactome/e713f1ccdc44f1bc058ab0420097d096a80a21282643ec77082f28192918155e.json",
        |leg| reactome::card(leg, &"R-HSA-9652817".parse()?, true)
    ),
    source!(
        seer,
        "disease/seer-unknown-site/seer/223a28d053d7e4bbf1a87ce337a5b800d2839356b691fa24ee0df85d7d52be5c.json",
        Format::JsonRows("/CancerSites"),
        false,
        |_fetch, leg| seer::catalog(leg, 50, 0)
    ),
    source!(
        semantic_scholar,
        "article/fulltext/live-all/semantic-scholar/47f3cd5f3c0de06c0de5571fd7a6d349b5e940ec3e64cd22725565465a38c6a7.json",
        |leg| semantic_scholar::summary(leg, &"33123537".parse()?, &mut Vec::new())
    ),
    source!(
        uniprot,
        "protein/native-sections/uniprot/fcb933bb1832fa80fd0fe52eb58b7ff7104506b9941552f00448711403bbb9da.json",
        |leg| uniprot::lookup(leg, &"P00533".parse()?)
    ),
];
