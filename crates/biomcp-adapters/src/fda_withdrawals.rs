//! FDA's table of withdrawn cancer accelerated approvals.
use crate::{
    Mapped,
    decl::{Guidance, Probe, SourceDecl},
    fda_dsc, fda_html,
};
use biodata::PartialDate;
use biomcp_fetch::{Endpoint, Freshness, KeyUse, Leg, RequestError, SourceSpec};
use biomcp_types::{DrugWithdrawal, ProblemCode, Source};

pub use crate::fda_withdrawals_table::to_withdrawals;
use crate::fda_withdrawals_table::{PATH, decode as table};

const SOURCE: Source = Source::FdaWithdrawnApprovals;
const LIST: Endpoint = SPEC.get(PATH).bytes(1024 * 1024).fresh(Freshness::Days(1));

/// The FDA list and its public-domain terms.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: fda_dsc::SPEC.user_agent,
    source: Source::FdaWithdrawnApprovals,
    base: fda_dsc::SITE,
    terms: fda_dsc::SPEC.terms,
    quota: &crate::quotas::FDA_DSC,
    key: KeyUse::None,
    // Share the site budget as well as its 30-second pacing interval.
    deadline: fda_dsc::SPEC.deadline,
    command_budget: fda_dsc::SPEC.command_budget,
};

pub(crate) static DECL: SourceDecl = SourceDecl {
    spec: &crate::fda_withdrawals::SPEC,
    display: "FDA Withdrawn Cancer Accelerated Approvals",
    discovery_aliases: &["withdrawn oncology accelerated approvals"],
    registry_order: Some(68),
    probe: Probe::Get(PATH, &[]),
    components: &[],
    auxiliary: &[],
    bundles: &[],
    guidance: Guidance {
        deadline: None,
        quota: Some(
            "FDA web lists share a 30-second request interval as requested in FDA's robots.txt.",
        ),
    },
    key: None,
};

/// Rows from the FDA table or the shipped copy when the table cannot be read.
#[derive(Debug)]
pub struct Withdrawals {
    /// One row per FDA indication, in table order.
    pub table: Mapped<Vec<DrugWithdrawal>>,
    /// Why the shipped copy was used.
    pub fallback: Option<RequestError>,
}

/// Collection date of the shipped table.
pub const SEED_DATE: &str = "2026-11-21";

/// Read the current table, with a shipped copy for offline or unsuccessful reads.
pub fn read(leg: &Leg<'_>) -> Result<Withdrawals, RequestError> {
    if leg.disabled_source(SOURCE) {
        return Err(biomcp_fetch::SourceError::disabled(SOURCE).into());
    }
    let result = fda_html::read(leg, &LIST, SOURCE, false).and_then(|body| decode(&body));
    match result {
        Ok(table) => Ok(Withdrawals {
            table,
            fallback: None,
        }),
        Err(error) => Ok(Withdrawals {
            table: decode(include_str!("fda_withdrawals_seed.html"))?,
            fallback: Some(error),
        }),
    }
}

fn decode(body: &str) -> Result<Mapped<Vec<DrugWithdrawal>>, RequestError> {
    table(body).map_err(|_| biomcp_fetch::bad_reply(SOURCE, None))
}

/// Match the FDA date against an ISO year, month or full date.
/// Report unreadable publisher dates even when the search has no date filter.
pub fn matches_date(needle: Option<&str>, published: &str) -> Result<bool, ProblemCode> {
    let date = fda_dsc::html::date(published)
        .date()
        .ok_or(ProblemCode::ValueUnknown)?;
    Ok(needle.is_some_and(|needle| {
        needle.parse::<PartialDate>().is_ok_and(|query| {
            query.year() == date.year()
                && query
                    .month()
                    .is_none_or(|month| Some(month) == date.month())
                && query.day().is_none_or(|day| Some(day) == date.day())
        })
    }))
}
