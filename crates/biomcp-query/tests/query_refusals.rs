//! Source refusals survive the shared query request boundary.
//! This trial runner also holds the collection refusal trials, so the crate links two test programs (1454).
#[path = "collection_refusals.rs"]
mod collection_refusals;
#[path = "query_refusals/label_search_freshness.rs"]
mod label_search_freshness;
use biomcp_test_support::wait::machine_wait;
use libtest_mimic::Trial;
use replay_support::replay;
use serde_json::Value;
use std::time::Duration;
type Check = Result<(), Box<dyn std::error::Error>>;
fn trials() -> Vec<Trial> {
    vec![
        Trial::test(
            "gene-identity/query-resolution-keeps-actual-refusals",
            || query_resolution().map_err(|e| e.to_string().into()),
        ),
        Trial::test("variant-assertions/stale-rs334", || {
            stale_rs334().map_err(|e| e.to_string().into())
        }),
        Trial::test("drug-label/stale-rows-survive-name-lookup-timeout", || {
            label_search_freshness::check().map_err(|e| e.to_string().into())
        }),
    ]
}
fn stale_rs334() -> Check {
    use biomcp_fetch::{Fetch, FetchConfig, Mode, ReplayCache};
    use biomcp_types::{AssertionSource, Request, Source, SourceState, VariantAssertionsGet};

    let root = tempfile::tempdir()?;
    let case = root.path().join("case");
    let cache = ReplayCache::create_case_with_owners(&case, &[biomcp_query::store::OWNER])?;
    let query = Request::VariantAssertions(VariantAssertionsGet::new(
        "rs334".parse()?,
        AssertionSource::Clinvar,
    )?);
    let ask = |name: &str| -> Result<_, biomcp_fetch::FetchError> {
        let dir = biomcp_test_support::fixtures::fixtures()
            .join("replies/variant")
            .join(name);
        let fetch = Fetch::open(FetchConfig {
            mode: Mode::Replay { dir },
            replay_cache: Some(cache.clone()),
            ..Default::default()
        })?;
        let mut cx = context(&fetch);
        cx.budget = Duration::from_secs(15);
        Ok(biomcp_query::run(&cx, &query))
    };
    let fresh = ask("rs-number-indels")?;
    assert!(
        matches!(fresh.body, biomcp_types::ReplyData::Usage(_)),
        "several alleles"
    );
    let db = rusqlite::Connection::open(case.join("replay.sqlite"))?;
    // Expire within the grace period so writing the first archive cannot prune the search.
    let expired = db.execute(
        "UPDATE reply SET fresh_until = unixepoch() - 1 WHERE source = 'clinvar'",
        [],
    )?;
    assert!(expired > 0, "expected cached ClinVar replies");
    let stale = ask("rs-number-outage")?;
    assert!(
        stale.sources.iter().any(|s| {
            s.source == Source::ClinVar && s.state == SourceState::Stale && s.reason.is_some()
        }),
        "the assertions reply must disclose the failed ClinVar refresh"
    );
    Ok(())
}

fn query_resolution() -> Check {
    for refused in [false, true] {
        let mut changed = false;
        let (_root, fetch) = replay("gene/gencc", |source, recording| {
            if source == "hgnc"
                && let Some(body) = recording.pointer_mut("/exchanges/0/body/value")
                && let Some(native) = body.as_str()
            {
                changed = true;
                *body = if refused {
                    Value::String(format!(
                        "{native}invalid\tODC1\trefused identity\tprotein-coding gene\tApproved\n"
                    ))
                } else {
                    Value::String(native.replacen(
                        "protein-coding gene",
                        "invalid optional locus group",
                        1,
                    ))
                };
            }
        })?;
        if !changed {
            return Err("HGNC recording did not contain native complete rows".into());
        }
        let query = biomcp_types::GeneGet::new(Box::new(["ODC1".parse()?]))?;
        let mapped = biomcp_query::run(&context(&fetch), &biomcp_types::Request::GetGene(query));
        let expected = if refused {
            biomcp_types::Status::Partial
        } else {
            biomcp_types::Status::Complete
        };
        if mapped.status() != expected
            || !matches!(mapped.body, biomcp_types::ReplyData::GeneCards { body: Some(ref cards), .. } if !cards.items.is_empty())
        {
            return Err(
                "HGNC query aggregation lost a retained gene or its actual refusal fact".into(),
            );
        }
        // A locus group HGNC adds later is its own vocabulary: kept as written, with no problem.
        if !refused
            && (mapped
                .problems
                .iter()
                .any(|p| p.field.as_ref() == "locus_group")
                || !format!("{:?}", mapped.body).contains("invalid optional locus group"))
        {
            return Err("HGNC dropped an unlisted locus group or raised a problem for it".into());
        }
    }
    Ok(())
}

fn context(fetch: &biomcp_fetch::Fetch) -> biomcp_query::Ctx<'_> {
    biomcp_query::Ctx {
        fetch,
        budget: machine_wait(Duration::from_secs(20)),
        fresh: false,
        drug_name_limit: biomcp_query::DRUG_NAME_LIMIT,
        drug_name_lookup: biomcp_query::DRUG_NAME_LOOKUP,
        label_bytes: biomcp_query::LABEL_BYTES,
        trial_batch_bytes: biomcp_query::TRIAL_BATCH_BYTES,
        fit_deadline: biomcp_query::FIT_DEADLINE,
        ncbi_email: None,
    }
}

use biomcp_test_support::replay as replay_support;
fn main() {
    let mut trials = trials();
    trials.extend(collection_refusals::trials());
    libtest_mimic::run(&libtest_mimic::Arguments::from_args(), trials).exit();
}
