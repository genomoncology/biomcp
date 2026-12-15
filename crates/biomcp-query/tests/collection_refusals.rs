//! Query paging preserves source refusals and the accepted row order.
use biomcp_fetch::{Certificates, Fetch, FetchConfig, Network, Secret};
use biomcp_test_support::network_stub::Stub;
use biomcp_test_support::wait::machine_wait;
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::time::Duration;
type Check = Result<(), Box<dyn std::error::Error>>;

pub(super) fn trials() -> Vec<Trial> {
    vec![Trial::test(
        "drug-native-sources/collection-refusals-stay-with-accepted-collection",
        || collection_pages().map_err(|error| error.to_string().into()),
    )]
}

fn collection_pages() -> Check {
    for section in ["targets", "indications"] {
        for refused in [false, true] {
            for offset in 0..3 {
                query_page(section, offset, refused)?;
            }
        }
    }
    Ok(())
}

#[expect(
    clippy::disallowed_macros,
    reason = "The synthetic publisher supplies malformed native rows to the public query"
)]
fn synthetic_body(refused: bool) -> String {
    let mut targets = vec![
        json!({"id":"ENSG00000141510"}),
        json!({"id":"ENSG00000146648"}),
    ];
    let mut indications = vec![
        json!({"disease":{"id":"EFO_0001"}}),
        json!({"disease":{"id":"EFO_0002"}}),
    ];
    if refused {
        targets.insert(1, json!({"id":"invalid"}));
        indications.insert(1, json!({"disease":{"id":" "}}));
    }
    json!({"data":{"drug":{"id":"CHEMBL1","name":"synthetic",
        "mechanismsOfAction":{"rows":[{"targets":targets}]},
        "indications":{"rows":indications}}}})
    .to_string()
}

fn publisher(refused: bool) -> Result<Stub, String> {
    let body = synthetic_body(refused);
    Stub::for_sources(
        &["api.platform.opentargets.org", "api.fda.gov"],
        |_| "application/json",
        move |request: &str| {
            Ok(if request.contains("dataVersion") {
                r#"{"data":{"meta":{"dataVersion":{"year":"26","month":"09"}}}}"#.into()
            } else if request.contains("drugsfda") {
                r#"{"meta":{"results":{"skip":0,"limit":1,"total":0}},"results":[]}"#.into()
            } else {
                body.clone()
            })
        },
    )
}

fn query_page(section: &str, offset: u32, refused: bool) -> Check {
    let stub = publisher(refused)?;
    let fetch = Fetch::open(FetchConfig {
        network: Network::new(
            None,
            Some(Secret::new(format!("http://{}", stub.address))),
            "",
            Certificates::from_pem(stub.certificate.as_bytes())?,
        )?,
        ..Default::default()
    })?;
    let query = serde_json::from_str(&format!(
        r#"{{"input":"CHEMBL1","source":"opentargets","section":["{section}"],"section_offset":{offset},"section_limit":1}}"#
    ))?;
    let result = biomcp_query::run(
        &biomcp_query::Ctx {
            fetch: &fetch,
            budget: machine_wait(Duration::from_secs(20)),
            fresh: false,
            drug_name_limit: biomcp_query::DRUG_NAME_LIMIT,
            drug_name_lookup: biomcp_query::DRUG_NAME_LOOKUP,
            label_bytes: biomcp_query::LABEL_BYTES,
            trial_batch_bytes: biomcp_query::TRIAL_BATCH_BYTES,
            fit_deadline: biomcp_query::FIT_DEADLINE,
            ncbi_email: None,
        },
        &biomcp_types::Request::GetDrug(query),
    );
    assert_eq!(
        result.status(),
        if refused {
            biomcp_types::Status::Partial
        } else {
            biomcp_types::Status::Complete
        },
        "query lost collection refusal"
    );
    let value = match result.body {
        biomcp_types::ReplyData::DrugTargets {
            body: Some(body), ..
        } => serde_json::to_value(body)?,
        biomcp_types::ReplyData::DrugIndications {
            body: Some(body), ..
        } => serde_json::to_value(body)?,
        _ => return Err("query lost section body".into()),
    };
    let data = value.pointer(&format!("/{section}/data"));
    let data = data.ok_or("accepted page missing")?;
    let page = result.page.ok_or("query lost page metadata")?;
    check_page(section, data, page, offset, refused)?;
    assert_eq!(
        result.next.is_empty(),
        u64::from(offset + 1)
            >= data
                .get("total")
                .and_then(Value::as_u64)
                .ok_or("missing total")?,
        "query continuation changed"
    );
    let requests = stub.finish()?;
    let reads = requests.iter().filter(|(_, r)| r.contains("/graphql"));
    assert_eq!(reads.count(), 2, "query did not reach synthetic publisher");
    Ok(())
}

fn check_page(
    section: &str,
    data: &Value,
    page: biomcp_types::PageInfo,
    offset: u32,
    refused: bool,
) -> Check {
    let (total, slots, id_path) = match (section, refused) {
        ("targets", true) => (
            3,
            [Some("ENSG00000141510"), None, Some("ENSG00000146648")],
            "/records/0/native_target/id",
        ),
        ("targets", false) => (
            2,
            [Some("ENSG00000141510"), Some("ENSG00000146648"), None],
            "/records/0/native_target/id",
        ),
        _ => (
            2,
            [Some("EFO_0001"), Some("EFO_0002"), None],
            "/records/0/disease_references/0/id",
        ),
    };
    let expected = slots.get(offset as usize).copied().flatten();
    assert_eq!(
        data.get("total").and_then(Value::as_u64),
        Some(total),
        "section total changed"
    );
    assert_eq!(
        data.get("offset").and_then(Value::as_u64),
        Some(u64::from(offset)),
        "section offset changed"
    );
    assert_eq!(
        data.pointer(id_path).and_then(Value::as_str),
        expected,
        "native slot changed"
    );
    assert_eq!(page.total, total, "query total changed");
    assert_eq!(
        page.returned,
        u32::from(expected.is_some()),
        "query returned count changed"
    );
    Ok(())
}
