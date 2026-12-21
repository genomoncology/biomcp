//! Exercise the native size limits with synthetic replies from the local TLS peer.
use super::{SECTION, environment, field, gene_metadata, invoke, number, track_metadata, variant};
use biomcp_test_support::grpc as support;
use serde_json::{Value, json};

pub(super) fn bounded_replies() -> Result<(), String> {
    // The observed public SNV reply had a 105,588-byte frame and 54 gene rows in its first envelope.
    for message in [vec![0; 105_588], gene_rows()] {
        let fixture = fixture(vec![message], 200)?;
        let env = environment(&fixture)?;
        let args = ["get", "variant", "CA123643", "alphagenome"].map(str::to_owned);
        let reply = invoke(&env, &args, 0)?;
        if reply.pointer(&format!("{SECTION}/reason")) != Some(&json!("too-large"))
            || reply.pointer(&format!("{SECTION}/data")).is_some()
            || reply.get("next").is_some()
        {
            return Err(format!(
                "bounded response did not retain its size refusal: {reply}"
            ));
        }
        fixture.finish().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn gene_rows() -> Vec<u8> {
    let tensor = [field(1, &[2, 54, 1]), number(2, 2), number(4, 1)].concat();
    let mut metadata = field(1, &variant(140753336));
    metadata.extend(field(2, &track_metadata(0, "")));
    for row in 0..54 {
        metadata.extend(field(3, &gene_metadata(row, "")));
    }
    field(
        1,
        &field(1, &[field(1, &tensor), field(2, &metadata)].concat()),
    )
}

pub(super) fn fixture(messages: Vec<Vec<u8>>, status: u16) -> Result<support::Fixture, String> {
    let allele = json!({"@id":"http://reg.genome.network/allele/CA123643","genomicAlleles":[{
        "referenceGenome":"GRCh38","hgvs":["NC_000007.14:g.140753336A>T"],
        "coordinates":[{"start":140753335,"end":140753336,"referenceAllele":"A","allele":"T"}]}]});
    source_fixture(messages, status, allele)
}
pub(super) fn source_fixture(
    messages: Vec<Vec<u8>>,
    status: u16,
    allele: Value,
) -> Result<support::Fixture, String> {
    support::Fixture::with_http(
        support::Hold::None,
        0,
        true,
        false,
        messages,
        Some(support::HttpReply {
            hosts: vec![
                "gdmscience.googleapis.com".into(),
                "reg.genome.network".into(),
                "myvariant.info".into(),
            ],
            replies: vec![
                ("GET /allele".into(), allele.to_string().into_bytes()),
                (
                    "GET /v1/query?".into(),
                    json!({"total":1,"hits":[{"_id":"chr7:g.140753336A>T",
                        "chrom":"7","hg38":{"start":140753336,"end":140753336},
                        "clingen":{"caid":"CA123643"},"dbsnp":{"rsid":"rs113488022"}}]})
                    .to_string()
                    .into_bytes(),
                ),
            ],
        }),
        status,
    )
    .map_err(|e| e.to_string())
}
