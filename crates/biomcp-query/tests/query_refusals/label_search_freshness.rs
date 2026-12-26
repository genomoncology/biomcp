//! Verify stale label rows through the public query and its isolated replay cache.
use biomcp_fetch::{Fetch, FetchConfig, Mode, ReplayCache};
use biomcp_query::{Outcome, run};
use biomcp_test_support::capture::copy_capture;
use biomcp_types::{
    DrugSearch, DrugSource, Reason, Request, Source, SourceNotice, SourceOutcome, SourceState,
    Status,
};
use serde_json::Value;
use std::path::PathBuf;

const REPLAY: &str = "drug/label-name-lookup-timeout";
const TIMEOUT_NOTICE: &str = "Name expansion timed out. Searched only the typed name.";

pub(super) fn check() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let case = root.path().join("case");
    let cache = ReplayCache::create_case_with_owners(&case, &[biomcp_query::store::OWNER])?;
    let query = Request::SearchDrug(DrugSearch::named(
        biodata::text!("apixaban"),
        DrugSource::OpenfdaLabel,
        3,
    )?);

    let current = root.path().join("current");
    copy_capture(REPLAY, &current, |_, _| {})?;
    let fresh = search(current, cache.clone(), &query)?;
    let fresh_label = label_source_row(&fresh)?;
    assert_eq!(
        fresh.status(),
        Status::Partial,
        "a name lookup that ran out of time leaves the fresh labels partial (1673)"
    );
    assert_eq!(
        fresh_label.state,
        SourceState::Ok,
        "the first read must populate the cache"
    );
    assert_eq!(
        name_notice(fresh_label),
        Some(TIMEOUT_NOTICE),
        "report the timed-out expansion"
    );
    assert_lookup_timeout(&fresh);

    // Expire only the positive label reply. Keep the word-only query's cached absence.
    let db = rusqlite::Connection::open(case.join("replay.sqlite"))?;
    let label_source = Source::OpenfdaLabel.to_string();
    assert_eq!(
        db.execute(
            "UPDATE reply SET fresh_until = 0 WHERE source = ?1 AND status = 200",
            [&label_source],
        )?,
        1,
        "expire exactly one positive openFDA reply"
    );

    let unavailable = root.path().join("unavailable");
    copy_capture(REPLAY, &unavailable, |source, record| {
        if source == label_source
            && let Some(status) = record.pointer_mut("/exchanges/0/status")
            && status.as_u64() == Some(200)
        {
            // An unavailable, non-retryable refresh exposes the retained label rows.
            *status = Value::from(501);
        }
    })?;
    let stale = search(unavailable, cache, &query)?;
    let stale_label = label_source_row(&stale)?;
    assert_eq!(
        stale_label.state,
        SourceState::Stale,
        "the failed refresh must use the stale cache"
    );
    assert_eq!(
        stale.page.as_ref().map(|page| page.returned),
        Some(3),
        "retain all cached label rows"
    );
    assert_lookup_timeout(&stale);
    assert_eq!(
        stale.status(),
        Status::Partial,
        "stale rows must keep the reply partial"
    );
    assert_ne!(
        name_notice(stale_label),
        Some(TIMEOUT_NOTICE),
        "stale labels must not take the path of a current answer"
    );
    Ok(())
}

fn search(
    dir: PathBuf,
    cache: ReplayCache,
    query: &Request,
) -> Result<Outcome, biomcp_fetch::FetchError> {
    let fetch = Fetch::open(FetchConfig {
        mode: Mode::Replay { dir },
        replay_cache: Some(cache),
        ..Default::default()
    })?;
    Ok(run(&super::context(&fetch), query))
}

fn label_source_row(out: &Outcome) -> Result<&SourceOutcome, &'static str> {
    out.sources
        .iter()
        .find(|row| row.source == Source::OpenfdaLabel)
        .ok_or("openFDA label source missing")
}

fn name_notice(label: &SourceOutcome) -> Option<&str> {
    label.notices.iter().find_map(|notice| match notice {
        SourceNotice::DrugNameSearch { message, .. } => Some(message.as_ref()),
        _ => None,
    })
}

fn assert_lookup_timeout(out: &Outcome) {
    assert!(
        out.sources.iter().any(|row| {
            row.source == Source::Mychem
                && row.state == SourceState::Skipped
                && row.reason == Some(Reason::DeadlineExceeded)
        }),
        "the name lookup must time out in both reads"
    );
}
