//! Saved variant replies (CIViC, OncoKB, hotspots, MyVariant, ClinVar, ClinGen evidence) become
//! BioData records through one public function each, with no network and no BioMCP settings.
use crate::support;

use biomcp_adapters::{civic, clinvar, erepo, hotspots, myvariant, oncokb};
use serde_json::json;
use support::{record, reply};

#[test]
fn civic_molecular_profile_reply_becomes_civic_profiles() {
    let profiles: Vec<biodata::CivicProfile> = civic::to_profiles(&reply(
        "variant/civic-profiles/civic/21a92162f90c6aadc589ff039f586ddae3d900a8134d4dfa8580dd2899b6691b.json",
    ).unwrap())
    .unwrap();
    let profiles = record(profiles).unwrap();
    let profile = &profiles[0];
    assert_eq!(profile["record"]["id"], "779", "{profiles:#}");
    assert_eq!(
        profile["record"]["url"], "https://civicdb.org/molecular-profiles/779",
        "{profiles:#}"
    );
    assert_eq!(profile["label"], "ETV6::NTRK3 Fusion", "{profiles:#}");
    assert_eq!(
        profile["members"][0]["feature_type"], "fusion",
        "{profiles:#}"
    );
    assert!(
        civic::to_profiles(br#"{"data":{"molecularProfiles":{"nodes":[]}},"errors":[{}]}"#)
            .is_err(),
        "a reply with GraphQL errors states no profile"
    );
}

#[test]
fn civic_feature_type_added_later_is_kept_as_published() {
    // Synthetic reply: CIViC names a feature type BioMCP has not seen.
    let reply = br##"{"data":{"molecularProfiles":{"nodes":[{"id":1,"name":"SYNTH1 Thing",
        "rawName":"#VID2","link":"/molecular-profiles/1","isComplex":false,"variants":[{"id":2,
        "name":"Thing","link":"/variants/2","feature":{"id":3,"name":"SYNTH1",
        "featureType":"SYNTHETIC_FEATURE","featureInstance":{}}}]}]}}}"##;
    let profiles = record(civic::to_profiles(reply).unwrap()).unwrap();
    assert_eq!(
        profiles[0]["members"][0]["feature_type"], "SYNTHETIC_FEATURE",
        "the member and its feature type stay: {profiles:#}"
    );
}

#[test]
fn oncokb_annotation_reply_becomes_a_curated_variant() {
    // Synthetic reply in OncoKB's shape; no OncoKB data enters this repository.
    let reply =
        br#"{"query":{"hgvs":"1:g.1A>T","referenceGenome":"GRCh38","tumorType":"Synthetic tumor",
        "hugoSymbol":"SYNTH1","alteration":"A1T"},"variantExist":true,"geneExist":true,"vus":false,
        "hotspot":false,"alleleExist":true,"oncogenic":"Synthetic label","dataVersion":"v0.0",
        "lastUpdate":"01/01/2026","treatments":[]}"#;
    let variant: biodata::CuratedVariant = oncokb::to_variant(reply).unwrap();
    let variant = record(variant).unwrap();
    assert_eq!(
        variant,
        json!({"hugo_symbol":"SYNTH1","alteration":"A1T","data_version":"v0.0",
            "last_update":"01/01/2026","variant_exist":true,"gene_exist":true,"vus":false,
            "hotspot":false,"allele_exist":true}),
        "{variant:#}"
    );
    assert!(
        oncokb::to_variant(br#"{"query":{"hgvs":"1:g.1A>T","referenceGenome":"GRCh38","tumorType":"x"},"errors":[{"type":"x","message":"x"}]}"#).is_err(),
        "a reply that reports validation errors states no entry"
    );
}

#[test]
fn cancer_hotspots_gene_reply_becomes_hotspot_records() {
    let records = hotspots::to_hotspots(&reply(
        "variant/hotspots-caid/hotspots/ce16a52f7273398e212b7a2936a6632ef8fd69f2a4c5e4dc750bf38ffdbe4fe8.json",
    ).unwrap())
    .unwrap();
    let first = record(records.first().unwrap()).unwrap();
    assert_eq!(first["gene"], "BRAF", "{first:#}");
    assert_eq!(first["residue"], "V600", "{first:#}");
    assert_eq!(first["tumor_count"], 12, "{first:#}");
    assert!(first.get("membership").is_none(), "{first:#}");
}

#[test]
fn myvariant_snpeff_reply_becomes_transcript_rows() {
    let rows = myvariant::to_transcripts(&reply(
        "variant-population/no-joint/myvariant/c9c146ed0c1ddb47cdf667b1cd4036fb29c8b084ee315231d0a0514c2703ac8b.json",
    ).unwrap())
    .unwrap();
    let rows = record(rows).unwrap();
    assert_eq!(
        rows,
        json!([{"component": "snpeff.ann", "transcript": "NM_005957.4", "gene": "MTHFR",
                "hgvs_c": "c.665C>T", "hgvs_p": "p.Ala222Val"}])
    );
}

// COSMIC data may not be republished, so this reply is synthetic in MyVariant's shape.
#[test]
fn myvariant_cosmic_reply_becomes_cosmic_records_with_an_interval() {
    let reply = json!({"_id": "chr1:g.101A>T", "cosmic": [
        {"cosmic_id": "COSM999999", "chrom": "1", "ref": "A", "alt": "T",
         "hg19": {"start": 101, "end": 101}, "tumor_site": "synthetic site"},
        {"chrom": "1", "ref": "A", "alt": "T"}
    ]});
    let records = myvariant::to_cosmic(&serde_json::to_vec(&reply).unwrap()).unwrap();
    assert_eq!(
        record(records).unwrap(),
        json!([{"cosmic_id": "COSM999999", "reference": "A", "alternate": "T", "chromosome": "1",
                "hg19": {"build": "GRCh37", "chromosome": "1", "span": {"start": 100, "end": 101}},
                "tumor_site": ["synthetic site"]}])
    );
}

#[test]
fn clinvar_archive_becomes_assertions_one_per_domain() {
    let rows: Vec<biodata::VariantAssertion> = clinvar::to_assertions(&reply(
        "variant/assertions/domains/clinvar/6a9b3417762c8df2c211a1274e35df0d0b977ecdeb574ebf4d16d85fd90a2def.json",
    ).unwrap())
    .unwrap();
    let rows = record(rows).unwrap();
    let domains: Vec<&str> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["domain"].as_str().unwrap())
        .collect();
    assert_eq!(
        domains,
        ["germline", "somatic_clinical_impact", "oncogenicity"],
        "{rows:#}"
    );
    assert_eq!(rows[0]["kind"], "vcv", "{rows:#}");
    assert_eq!(rows[0]["record"], "VCV000013961", "{rows:#}");
    assert_eq!(
        rows[0]["statement"]["classification"]["label"],
        "Conflicting classifications of pathogenicity",
        "{rows:#}"
    );
    assert_eq!(
        rows[2]["statement"]["proposition"], "oncogenicity",
        "{rows:#}"
    );
    assert!(
        rows[0].get("matched").is_none(),
        "the match to a requested accession is BioMCP's, not the record's: {rows:#}"
    );
}

#[test]
fn clinvar_keeps_a_classification_wording_it_does_not_know() {
    let archive = concat!(
        r#"<ClinVarResult-Set><VariationArchive VariationID="1" Accession="VCV000000001" Version="1">"#,
        r#"<ClassifiedRecord><Classifications><GermlineClassification DateLastEvaluated="2026-01-01">"#,
        "<ReviewStatus>synthetic new review status</ReviewStatus>",
        "<Description>Synthetic new category</Description></GermlineClassification>",
        "</Classifications></ClassifiedRecord></VariationArchive></ClinVarResult-Set>",
    );
    let rows = record(clinvar::to_assertions(archive.as_bytes()).unwrap()).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 1, "{rows:#}");
    assert_eq!(rows[0]["statement_unmapped"], true, "{rows:#}");
    assert_eq!(
        rows[0]["unmapped"]["classification"], "Synthetic new category",
        "{rows:#}"
    );
    assert_eq!(
        rows[0]["unmapped"]["review_status"], "synthetic new review status",
        "{rows:#}"
    );
    assert!(
        clinvar::to_assertions(b"{}").is_err(),
        "JSON is not a ClinVar archive"
    );
}

// Synthetic archives: ClinVar has no SomaticPredispositionClassification element today.
const ARCHIVE_START: &str =
    r#"<ClinVarResult-Set><VariationArchive VariationID="1" Accession="VCV000000001" Version="1">"#;
const SINGLE: &str = "<ReviewStatus>criteria provided, single submitter</ReviewStatus>";
const NEW_TYPE: &str = concat!(
    r#"<SomaticPredispositionClassification DateLastEvaluated="2026-01-01">"#,
    "<ReviewStatus>criteria provided, single submitter</ReviewStatus>",
    "<Description>Predisposing</Description></SomaticPredispositionClassification>",
);

#[test]
fn clinvar_keeps_a_classification_type_it_does_not_know_on_every_row() {
    let scv = concat!(
        "<ClinicalAssertionList><ClinicalAssertion>",
        r#"<ClinVarAccession Accession="SCV000000001" Version="1" SubmitterName="Synthetic lab"/>"#,
        r#"<Classification DateLastEvaluated="2026-01-01">"#,
        "<ReviewStatus>criteria provided, single submitter</ReviewStatus>",
        "<SomaticPredispositionClassification>Predisposing</SomaticPredispositionClassification>",
        "</Classification></ClinicalAssertion></ClinicalAssertionList>",
    );
    let archive = format!(
        "{ARCHIVE_START}<ClassifiedRecord><Classifications>{NEW_TYPE}</Classifications>{scv}</ClassifiedRecord></VariationArchive></ClinVarResult-Set>"
    );
    let rows = record(clinvar::to_assertions(archive.as_bytes()).unwrap()).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 2, "{rows:#}");
    for (row, kind, record) in [
        (&rows[0], "vcv", "VCV000000001"),
        (&rows[1], "scv", "SCV000000001"),
    ] {
        assert_eq!(row["kind"], kind, "{rows:#}");
        assert_eq!(row["record"], record, "{rows:#}");
        assert_eq!(
            row["domain"], "SomaticPredispositionClassification",
            "an unlisted type keeps ClinVar's element name, never unclassified: {rows:#}"
        );
        assert_eq!(row["statement_unmapped"], true, "{rows:#}");
        assert_eq!(
            row["unmapped"]["classification"], "Predisposing",
            "{rows:#}"
        );
    }
}

#[test]
fn clinvar_keeps_a_listed_type_and_an_unlisted_one_side_by_side() {
    let germline = format!(
        r#"<GermlineClassification DateLastEvaluated="2026-01-01">{SINGLE}<Description>Benign</Description></GermlineClassification>"#
    );
    let archive = format!(
        "{ARCHIVE_START}<ClassifiedRecord><Classifications>{germline}{NEW_TYPE}</Classifications></ClassifiedRecord></VariationArchive></ClinVarResult-Set>"
    );
    let rows = record(clinvar::to_assertions(archive.as_bytes()).unwrap()).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 2, "{rows:#}");
    assert_eq!(rows[0]["domain"], "germline", "{rows:#}");
    assert_eq!(
        rows[0]["statement"]["classification"]["label"], "Benign",
        "{rows:#}"
    );
    assert_eq!(
        rows[1]["domain"], "SomaticPredispositionClassification",
        "the unlisted type is a row of its own, not dropped: {rows:#}"
    );
    assert_eq!(
        rows[1]["unmapped"]["classification"], "Predisposing",
        "{rows:#}"
    );
}

#[test]
fn clinvar_reads_a_submission_cross_reference_as_no_classification_type() {
    // ClinVar's VCV schema allows XRef beside the classification in a submission.
    let scv = concat!(
        "<ClinicalAssertionList><ClinicalAssertion>",
        r#"<ClinVarAccession Accession="SCV000000001" Version="1" SubmitterName="Synthetic lab"/>"#,
        r#"<Classification DateLastEvaluated="2026-01-01">"#,
        "<ReviewStatus>criteria provided, single submitter</ReviewStatus>",
        "<GermlineClassification>Benign</GermlineClassification>",
        r#"<XRef DB="Synthetic" ID="1"/>"#,
        "</Classification></ClinicalAssertion></ClinicalAssertionList>",
    );
    let germline = format!(
        r#"<GermlineClassification DateLastEvaluated="2026-01-01">{SINGLE}<Description>Benign</Description></GermlineClassification>"#
    );
    let archive = format!(
        "{ARCHIVE_START}<ClassifiedRecord><Classifications>{germline}</Classifications>{scv}</ClassifiedRecord></VariationArchive></ClinVarResult-Set>"
    );
    let rows = record(clinvar::to_assertions(archive.as_bytes()).unwrap()).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 2, "{rows:#}");
    for row in rows.as_array().unwrap() {
        assert_eq!(row["domain"], "germline", "no XRef row: {rows:#}");
    }
}

#[test]
fn erepo_summary_becomes_expert_panel_assertions() {
    let rows: Vec<biodata::VariantAssertion> = erepo::to_assertions(&reply(
        "variant/assertions/erepo-current/erepo/1337f10f476a2da88b508b4b042c1bf8981e4b4d9dc129f582c2b11e651d9960.json",
    ).unwrap())
    .unwrap();
    let rows = record(rows).unwrap();
    assert_eq!(rows.as_array().unwrap().len(), 1, "{rows:#}");
    assert_eq!(rows[0]["kind"], "erepo", "{rows:#}");
    assert_eq!(rows[0]["domain"], "germline", "{rows:#}");
    assert_eq!(rows[0]["record"], "PCER000001171", "{rows:#}");
    assert_eq!(rows[0]["submitter"], "TP53 VCEP", "{rows:#}");
    assert_eq!(
        rows[0]["statement"]["classification"]["label"], "Pathogenic",
        "{rows:#}"
    );
    assert_eq!(
        rows[0]["statement"]["condition"]["id"], "MONDO:0018875",
        "{rows:#}"
    );
    let none = concat!(
        r#"{"status":{"code":404,"name":"Not Found","#,
        r#""msg":"No records were found for given query"},"data":[]}"#,
    );
    assert!(
        erepo::to_assertions(none.as_bytes()).unwrap().is_empty(),
        "the repository's no-records answer has no rows"
    );
    let unknown = concat!(
        r#"{"status":{"code":200,"name":"OK"},"data":[{"caId":"CA000001","PCERDocID":"PCER000000001","#,
        r#""docVersion":"1.0.0","classification":"Synthetic new category"}]}"#,
    );
    let rows = record(erepo::to_assertions(unknown.as_bytes()).unwrap()).unwrap();
    assert_eq!(
        rows[0]["unmapped"]["classification"], "Synthetic new category",
        "an unknown wording is kept as written: {rows:#}"
    );
    assert!(
        erepo::to_assertions(br#"{"status":{"code":500,"name":"Error"}}"#).is_err(),
        "a failed reply is not a record"
    );
}

/// A synthetic AlphaGenome scoring exchange, written field by field from the provider's message
/// types, since AlphaGenome replies are licensed and none is saved in the repository.
mod alphagenome_stream {
    const POSITION: u64 = 140_753_336;
    const BRAF: &[u8] = b"ENSG00000157764";
    const MET: &[u8] = b"ENSG00000105976";
    /// One zstd frame (single segment, one raw block) holding the float32 2.0.
    const ZSTD_TWO: &[u8] = &[
        0x28, 0xb5, 0x2f, 0xfd, 0x20, 0x04, 0x21, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40,
    ];

    fn number(tag: u8, mut value: u64) -> Vec<u8> {
        let mut bytes = vec![tag << 3];
        while value > 127 {
            bytes.push((value as u8 & 127) | 128);
            value >>= 7;
        }
        bytes.push(value as u8);
        bytes
    }
    fn field(tag: u8, data: &[u8]) -> Vec<u8> {
        let mut bytes = number(tag, data.len() as u64);
        if let Some(first) = bytes.first_mut() {
            *first |= 2;
        }
        bytes.extend(data);
        bytes
    }
    fn variant(position: u64) -> Vec<u8> {
        let fields = [
            field(1, b"chr7"),
            number(2, position),
            field(3, b"A"),
            field(4, b"T"),
        ];
        fields.concat()
    }
    /// The ScoreVariantRequest BioMCP sends for chr7:140753336 A>T, with `scorers` of its three.
    pub(super) fn request(scorers: usize) -> Vec<u8> {
        let interval = [
            field(1, b"chr7"),
            number(2, POSITION - 1 - 262_144),
            number(3, POSITION - 1 + 262_144),
            number(4, 3),
        ];
        let center = [number(1, 501), number(2, 1), number(3, 3)].concat();
        let scorers = [
            field(2, &number(1, 4)),
            field(3, &number(2, 7)),
            field(1, &center),
        ]
        .into_iter()
        .take(scorers)
        .map(|scorer| field(4, &scorer));
        [
            vec![field(1, &interval.concat()), field(2, &variant(POSITION))],
            vec![number(3, 9606)],
            scorers.collect(),
        ]
        .concat()
        .concat()
    }
    /// One scorer group: its float32 tensor descriptor with track and gene metadata, then the
    /// chunk holding `data`, compressed when `zstd` is set.
    fn group(
        position: u64,
        shape: [u8; 3],
        genes: &[&[u8]],
        data: &[u8],
        zstd: bool,
    ) -> [Vec<u8>; 2] {
        let tensor = [field(1, &shape), number(2, 2), number(4, 1)].concat();
        let track = [field(1, b"synthetic RNA-seq track"), number(2, 1)].concat();
        let mut metadata = [field(1, &variant(position)), field(2, &track)].concat();
        for gene in genes {
            metadata.extend(field(3, &[field(1, gene), field(3, b"SYNTHETIC")].concat()));
        }
        // ScoreVariantOutput holds VariantData: the tensor, then its metadata.
        let output = field(1, &[field(1, &tensor), field(2, &metadata)].concat());
        let chunk = if zstd {
            [field(1, ZSTD_TWO), number(2, 1)].concat()
        } else {
            field(1, data)
        };
        [field(1, &output), field(2, &chunk)]
    }
    /// gRPC's framing: a zero flag byte and a four-byte big-endian length before each message.
    pub(super) fn body(messages: &[Vec<u8>]) -> Vec<u8> {
        let mut body = Vec::new();
        for message in messages {
            body.push(0);
            body.extend((message.len() as u32).to_be_bytes());
            body.extend(message);
        }
        body
    }
    /// A complete reply for the request: two gene rows, one gene row, and one nongene aggregate.
    pub(super) fn reply(first_position: u64) -> Vec<Vec<u8>> {
        let rows = [0.5f32, -1.25].map(f32::to_le_bytes).concat();
        [
            group(first_position, [1, 2, 1], &[BRAF, MET], &rows, false),
            group(POSITION, [1, 1, 1], &[BRAF], &f32::NAN.to_le_bytes(), false),
            group(POSITION, [1, 1, 1], &[], &[], true),
        ]
        .concat()
    }
    pub(super) const SAME: u64 = POSITION;
    pub(super) const OTHER: u64 = POSITION + 1;
}

#[test]
fn alphagenome_scoring_stream_becomes_values_read_against_its_request() {
    use alphagenome_stream::{OTHER, SAME, body, reply, request};
    let to_values = biomcp_adapters::alphagenome::to_values;
    let values = record(to_values(&request(3), &body(&reply(SAME))).unwrap()).unwrap();
    let scorers = values.as_array().expect("one list per requested scorer");
    assert_eq!(scorers.len(), 3, "{values:#}");
    let rows = &values[0];
    assert_eq!(rows[0]["tensor_index"], json!([0, 0, 0]), "{values:#}");
    assert_eq!(rows[0]["value"], json!(0.5), "{values:#}");
    assert_eq!(rows[0]["gene"]["gene_id"], "ENSG00000157764", "{values:#}");
    assert_eq!(
        rows[0]["track"]["name"], "synthetic RNA-seq track",
        "{values:#}"
    );
    assert_eq!(
        rows[1]["tensor_index"],
        json!([0, 1, 0]),
        "row-major: {values:#}"
    );
    assert_eq!(rows[1]["value"], json!(-1.25), "{values:#}");
    assert_eq!(rows[1]["gene"]["gene_id"], "ENSG00000105976", "{values:#}");
    assert_eq!(
        values[1][0]["value"],
        json!({"kind": "nan"}),
        "a nonfinite score is named, never null: {values:#}"
    );
    assert_eq!(
        values[2][0]["value"],
        json!(2.0),
        "a zstd chunk expands: {values:#}"
    );
    assert!(
        values[2][0].get("gene").is_none(),
        "an aggregate row is about no one gene: {values:#}"
    );

    let other = record(to_values(&request(3), &body(&reply(OTHER))).unwrap()).unwrap();
    assert_eq!(
        other[0],
        json!([]),
        "a group naming another variant gives no value: {other:#}"
    );
    assert_eq!(other[1].as_array().map(Vec::len), Some(1), "{other:#}");

    let complete = body(&reply(SAME));
    let mut compressed = complete.clone();
    compressed[0] = 1;
    for (why, request, reply) in [
        (
            "a request BioMCP would not send",
            request(2),
            complete.clone(),
        ),
        (
            "a truncated stream",
            request(3),
            complete[..complete.len() - 1].to_vec(),
        ),
        (
            "a missing scorer group",
            request(3),
            body(&reply(SAME)[..4]),
        ),
        ("a compressed message", request(3), compressed),
    ] {
        assert!(to_values(&request, &reply).is_err(), "{why} is refused");
    }
}

#[test]
fn clinvar_references_keep_their_roles_and_observations_repeat() {
    let rows = clinvar::to_assertions(&reply(
        "variant/assertions/clinvar-kind/clinvar/548b0511bfbce9b404768064211cb0165d6c3d9b8045fa48b0e0eabcf88afee6.json",
    ).unwrap()).unwrap();
    let find = |id| {
        rows.iter()
            .find(|row| {
                row.record
                    .as_ref()
                    .is_some_and(|value| value.as_str() == id)
            })
            .unwrap()
    };
    let supported = find("SCV000605739");
    let detail = supported.detail.as_ref().unwrap();
    let statement = supported.statement.as_ref().unwrap();
    assert_eq!(
        statement
            .citations
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        ["22889855", "18036263", "21946536", "14534301", "28490613"]
    );
    assert!(detail.references.iter().any(|reference| {
        reference.role == biodata::SourceReferenceRole::Method
            && reference
                .method
                .as_ref()
                .is_some_and(|label| label.as_str() == "LMM Criteria")
            && reference.id.as_str() == "24033266"
    }));
    let doi = find("SCV002025914").detail.as_ref().unwrap();
    assert!(doi.references.iter().any(|reference| {
        reference.role == biodata::SourceReferenceRole::ClassificationSupport
            && reference.system == biodata::SourceReferenceSystem::Doi
            && reference.id.as_str() == "10.3389/fgene.2022.834265"
    }));
    let observed = &find("SCV000145310").detail.as_ref().unwrap().observations;
    assert_eq!(observed.len(), 3);
    assert!(observed.iter().all(|row| {
        row.origin
            .as_ref()
            .is_some_and(|origin| origin.as_str() == "germline")
    }));
}

#[test]
fn clinvar_submission_guideline_is_cited_alongside_the_assertion_method() {
    let rows = clinvar::to_assertions(&reply(
        "variant/round-two-population/clinvar/b25ef81d6ac8695f628c2eb26eaed6ceb66bfbb3791253fc93b5caeb1c41bb1e.json",
    ).unwrap()).unwrap();
    let guideline = rows
        .iter()
        .find(|row| {
            row.record
                .as_ref()
                .is_some_and(|id| id.as_str() == "SCV000893740")
        })
        .unwrap();
    assert!(guideline.statement.as_ref().unwrap().citations.is_empty());
    let detail = record(guideline.detail.as_ref().unwrap()).unwrap();
    assert_eq!(
        detail["references"],
        json!([
            {"id":"25741868", "system":"pubmed", "role":"method", "method":"ACMG Guidelines, 2015"},
            {"id":"25741868", "system":"pubmed", "role":"cited", "citation_type":"practice guideline", "abbreviation":"ACMG, 2015"},
            {"id":"4544753", "system":"other", "system_name":"pmc", "role":"cited", "citation_type":"practice guideline", "abbreviation":"ACMG, 2015"},
            {"id":"10.1038/gim.2015.30", "system":"doi", "role":"cited", "citation_type":"practice guideline", "abbreviation":"ACMG, 2015"},
        ])
    );
}

#[test]
fn clinvar_does_not_pair_a_method_with_a_different_methods_citation() {
    let archive = include_bytes!("variant_replies/clinvar-observation-method.xml");
    let rows = clinvar::to_assertions(archive).unwrap();
    let row = rows
        .iter()
        .find(|row| row.kind == biodata::AssertionKind::Scv)
        .unwrap();
    let statement = row.statement.as_ref().unwrap();
    assert!(statement.classification.codings.is_empty());
    assert_eq!(record(&statement.citations).unwrap(), json!(["12345"]));
    let references = &row.detail.as_ref().unwrap().references;
    assert_eq!(references.len(), 6);
    assert_eq!(
        references[1].method.as_ref().unwrap().as_str(),
        "ACMG Guidelines, 2015"
    );
    assert_eq!(references[1].id.as_str(), "11111");
    assert_eq!(
        references[2].method.as_ref().unwrap().as_str(),
        "Another method"
    );
    assert_eq!(references[2].id.as_str(), "25741868");
    assert_eq!(
        record(&references[3..]).unwrap(),
        json!([
            {"id":"12345", "system":"pubmed", "role":"method", "method":"clinical testing"},
            {"id":"31275557", "system":"pubmed", "role":"method", "method":"clinical testing"},
            {"id":"67890", "system":"pubmed", "role":"cited", "citation_type":"future type"},
        ])
    );
}
