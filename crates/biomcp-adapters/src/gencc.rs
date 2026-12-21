//! GenCC submissions remain separate records indexed by native gene or disease identity.
mod by_disease;
mod submission;
use crate::{Mapped, quotas};
use biodata::{GeneSymbol, HgncId};
use biomcp_fetch::{
    Bundle, Fetch, Find, Freshness, KeyKind, KeyUse, Leg, RequestError, RowFormat, SourceSpec,
};
use biomcp_types::{GenccGene, Source, SyncResult};
pub use by_disease::{by_disease, has_submitted_disease_namespace};
use std::{marker::PhantomData, time::Duration};
pub use submission::to_submissions;
use submission::{Submission, rejected_key};

/// Public GenCC export and its publisher terms.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "CC0 1.0",
        url: "https://thegencc.org/download",
        usage: biomcp_types::Use::Open,
    },
    source: Source::Gencc,
    base: "https://thegencc.org",
    key: KeyUse::None,
    quota: &quotas::GENCC,
    deadline: Duration::from_secs(8),
    command_budget: None,
};
const SUBMISSIONS: Bundle<Submission> = Bundle {
    spec: &SPEC,
    name: "gencc-submissions",
    path: "/download/action/submissions-export-csv?format=new",
    format: RowFormat::NativeCsv {
        max_bytes: biomcp_fetch::MAX_BUNDLE_BYTES,
    },
    fresh: Freshness::Days(7),
    row: PhantomData,
};
/// Explicitly synchronize the source-owned submissions file.
pub fn sync(fetch: &Fetch) -> Result<crate::Mapped<SyncResult>, RequestError> {
    let info = fetch.sync(&SUBMISSIONS)?;
    let problems = crate::mapped::bundle_problems(Source::Gencc, &info);
    Ok(crate::Mapped {
        refusals: crate::bundle_mapping::bundle_refusals(&info),
        problems,
        value: SyncResult {
            data_date: None,
            native_rows: None,
            snapshot: None,
            etag: info.etag,
            last_modified: info.last_modified,
            duplicate_identities: None,
            rows: info.rows,
            bytes: info.bytes,
            downloaded_bytes: info.downloaded_bytes,
        },
    })
}
/// Read each source submission for the checked HGNC identity.
pub fn gene(
    leg: &Leg<'_>,
    id: HgncId,
    symbol: &GeneSymbol,
) -> Result<Mapped<Option<GenccGene>>, RequestError> {
    let (rows, _) = leg.stored_rows(
        &SUBMISSIONS,
        Find::Then(
            &Find::Exact(KeyKind::Id, &id.to_string()),
            &Find::Exact(KeyKind::Symbol, &rejected_key(symbol)),
        ),
    )?;
    let mut problems = Vec::new();
    let mut refusals = crate::Refusal::None;
    let submissions: Box<[_]> = rows
        .into_iter()
        .filter_map(|row| {
            let mapped = row.into_record(Some(id));
            refusals.include(mapped.refusals);
            problems.extend(mapped.problems);
            mapped.value.map(|(_, row)| row)
        })
        .collect();
    Ok(Mapped {
        refusals,
        value: (!submissions.is_empty()).then_some(GenccGene { submissions }),
        problems,
    })
}
/// Publisher landing page; health never downloads the submissions file.
pub(crate) const HEALTH_PATH: &str = "/";
/// Inspect the stored export without a network request.
pub(crate) fn bundle_state(leg: &Leg<'_>) -> Result<biomcp_types::LocalBundleState, RequestError> {
    leg.stored_bundle_state(&SUBMISSIONS)
}

pub(crate) const SCHEDULED: &[&dyn biomcp_fetch::ScheduledBundle] = &[&SUBMISSIONS];

/// Complete source policy and command declaration.
pub(crate) mod decl;
