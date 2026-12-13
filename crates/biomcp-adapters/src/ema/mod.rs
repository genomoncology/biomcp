//! Canonical EMA source declaration.
mod map;
mod raw;
mod record;
pub use record::{Authorization, to_authorizations};
mod referrals;
mod scope;
use biodata::DrugId;
use biomcp_fetch::{
    Bundle, Fetch, Find, Freshness, KeyKind, KeyUse, Leg, RequestError, RowFormat, SourceSpec,
    Terms,
};
use biomcp_types::Source;
use biomcp_types::{DrugCard, DrugHeader, DrugRecords, DrugRegulatory, Section};
pub use scope::{is_veterinary, veterinary_notice};
use std::marker::PhantomData;
use std::time::Duration;
/// Publisher policy shared by health, request admission and response outcomes.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: Source::Ema,
    base: "https://www.ema.europa.eu",
    terms: Terms {
        name: crate::drug_sources::EMA_TERMS.name,
        url: crate::drug_sources::EMA_TERMS.url,
        usage: crate::drug_sources::EMA_TERMS.usage,
    },
    quota: &crate::quotas::EMA,
    key: KeyUse::None,
    deadline: Duration::from_secs(15),
    command_budget: None,
};

const MEDICINES: Bundle<raw::Medicine> = Bundle {
    spec: &SPEC,
    name: "ema",
    path: "/en/documents/report/medicines-output-medicines_json-report_en.json",
    format: RowFormat::Json {
        rows: "data",
        metadata: "meta",
    },
    fresh: Freshness::Days(1),
    row: PhantomData,
};
/// Explicit complete-file synchronization of the medicines and referrals files through the
/// shared atomic bundle store. The reply keeps the medicines file's date and sums both files.
pub fn sync(fetch: &Fetch) -> Result<crate::Mapped<biomcp_types::SyncResult>, RequestError> {
    let mut sync = crate::mapped::bundle_sync(SPEC.source, fetch.sync(&MEDICINES)?);
    let referrals = crate::mapped::bundle_sync(SPEC.source, fetch.sync(&referrals::REFERRALS)?);
    sync.refusals.include(referrals.refusals);
    sync.problems.extend(referrals.problems);
    sync.value.rows += referrals.value.rows;
    sync.value.bytes += referrals.value.bytes;
    sync.value.downloaded_bytes += referrals.value.downloaded_bytes;
    Ok(sync)
}
/// Literal medicine-name candidates in native bundle order; reads never refresh the bundle.
pub fn search(
    leg: &Leg<'_>,
    query: &biomcp_types::SearchName,
) -> Result<NameMatches<DrugHeader>, RequestError> {
    let query = query.as_str();
    let (rows, _) = leg.stored_rows(&MEDICINES, Find::Words(query))?;
    let NameMatches { rows, veterinary } = name_headers(&rows, query, false);
    Ok(NameMatches {
        rows: crate::Mapped {
            refusals: rows.refusals,
            value: rows.value.into_iter().map(|(header, _)| header).collect(),
            problems: rows.problems,
        },
        veterinary,
    })
}
/// The in-scope results of a name lookup and whether it matched veterinary products.
#[derive(Debug)]
pub struct NameMatches<T> {
    /// Human-health records and their mapping diagnostics.
    pub rows: crate::Mapped<Vec<T>>,
    /// At least one veterinary match was excluded.
    pub veterinary: bool,
}
/// A name match with its `marketing_authorisation_date`, absent when blank or unreadable.
pub type Authorised = (DrugHeader, Option<biodata::PublisherDate>);
/// Resolve names from the existing local rows, including snapshots whose older word index omitted generic fields.
/// Native ID lookup remains indexed; reads never refresh or modify a stored snapshot.
/// Each match comes with its authorisation date.
pub fn search_names(leg: &Leg<'_>, query: &str) -> Result<NameMatches<Authorised>, RequestError> {
    let (rows, _) = leg.stored_rows(&MEDICINES, Find::Prefix(KeyKind::Id, ""))?;
    Ok(name_headers(&rows, query, true))
}
fn name_headers(
    rows: &[raw::Medicine],
    query: &str,
    only_matches: bool,
) -> NameMatches<Authorised> {
    let mut problems = fields(None);
    let mut veterinary = false;
    let value = rows
        .iter()
        .filter_map(|row| {
            let exact = |field| {
                row.field(field)
                    .and_then(Result::ok)
                    .is_some_and(|n| biomcp_types::DrugNameMatch::same_identity(n, query))
            };
            let fields = [
                "active_substance",
                "international_non_proprietary_name_common_name",
            ];
            let generic_exact = fields.iter().any(|field| exact(field));
            let generic = fields.iter().any(|field| {
                row.field(field)
                    .and_then(Result::ok)
                    .is_some_and(|value| biomcp_types::DrugNameMatch::generic_name(value, query))
            });
            let matched = biomcp_types::DrugNameMatch::from_fields(
                exact("name_of_medicine") && !generic_exact,
                generic,
            );
            if only_matches && matched.is_none() {
                return None;
            }
            if is_veterinary(row.record.as_str()) {
                veterinary = true;
                return None;
            }
            problems.record = Some(row.record.clone());
            let mut header = map::header(row, &mut problems);
            header.matched_name = matched;
            let authorised = problems.optional(
                "marketing_authorisation_date",
                row.field("marketing_authorisation_date")
                    .map(|value| value.map(raw::date)),
            );
            Some((header, authorised))
        })
        .collect();
    NameMatches {
        rows: crate::Mapped {
            refusals: crate::Refusal::None,
            value,
            problems: problems.list,
        },
        veterinary,
    }
}
fn exact(leg: &Leg<'_>, id: &DrugId) -> Result<Option<raw::Medicine>, RequestError> {
    let (mut rows, _) = leg.stored_rows(&MEDICINES, Find::Exact(KeyKind::Id, &id.to_string()))?;
    // SQLite indexes fold keys; exact get still requires the published identifier itself.
    Ok(rows.pop().filter(|row| row.id == *id))
}
/// Exact native EMA identity card without authorization events.
pub fn card(leg: &Leg<'_>, id: &DrugId) -> Result<crate::Mapped<Option<DrugCard>>, RequestError> {
    let mut problems = fields(Some(id));
    let value = exact(leg, id)?
        .as_ref()
        .map(|row| map::card(row, &mut problems));
    Ok(crate::Mapped {
        refusals: crate::Refusal::None,
        value,
        problems: problems.list,
    })
}
/// The medicine's regulatory record and any failure to read the referrals file.
#[derive(Debug)]
pub struct RegulatoryRead {
    /// The selected medicine record, when found.
    pub body: Option<DrugRegulatory>,
    /// A referrals read failure leaves the medicine record available.
    pub referral_error: Option<RequestError>,
}

/// Source-native dates and status for only the selected EMA application record, with the
/// Commission decision date from the referrals file when its latest procedure is a referral.
pub fn regulatory(
    leg: &Leg<'_>,
    id: &DrugId,
) -> Result<crate::Mapped<RegulatoryRead>, RequestError> {
    let mut problems = fields(Some(id));
    let row = exact(leg, id)?;
    let procedure = row.as_ref().and_then(|row| {
        row.field("latest_procedure_affecting_product_information")
            .and_then(Result::ok)
    });
    let (decision, referral_error) = match referrals::decision(leg, procedure, &mut problems) {
        Ok(decision) => (decision, None),
        Err(error) => (None, Some(error)),
    };
    let body = row.map(|row| {
        let mut event = map::event(&row, &mut problems);
        let mut date_roles = map::date_roles(&row, &mut problems, &event).into_vec();
        if let Some(decision) = decision {
            let mut dates = std::mem::take(&mut event.dates).into_vec();
            dates.push(decision.date);
            event.dates = dates.into();
            date_roles.push(decision.label);
        }
        DrugRegulatory {
            identity: map::header(&row, &mut problems),
            part: biomcp_types::DrugRegulatoryPart {
                regulatory_context: None,
                date_roles: date_roles.into(),
                regulatory: Some(Section::Data {
                    source: Source::Ema,
                    data: DrugRecords {
                        records: vec![event].into(),
                        offset: 0,
                        total: Some(1),
                        truncated: None,
                        release: {
                            let mut record = biodata::SourceRelease::default();
                            record.version =
                                problems.field("_bundle_meta.timestamp", row.meta.timestamp);
                            record
                        },
                        content_revision: None,
                        retrieved: None,
                    },
                }),
            },
        }
    });
    Ok(crate::Mapped {
        refusals: crate::Refusal::None,
        value: RegulatoryRead {
            body,
            referral_error,
        },
        problems: problems.list,
    })
}
/// Where an EMA regulatory reply's European Commission decision date came from, or, when it has
/// none, why the date EMA's medicines file names `european_commission_decision_date` is not it.
pub fn decision_date_notice(body: &DrugRegulatory) -> Option<Box<str>> {
    let role = |name: &str| {
        body.part
            .date_roles
            .iter()
            .find(|label| label.role.as_str() == name)
    };
    if let Some(label) = role(referrals::DECISION_ROLE) {
        let record = label
            .procedure
            .as_ref()
            .map_or("", |record| record.as_str());
        return Some(
            format!(
                "{} is from EMA's referrals file, record {record}.",
                referrals::DECISION_ROLE
            )
            .into(),
        );
    }
    role(map::LATEST_PROCEDURE_ROLE).map(|_| DECISION_DATE_NOTICE.into())
}
const DECISION_DATE_NOTICE: &str = "No European Commission decision date is reported. \
latest_procedure_affecting_product_information_date is EMA's european_commission_decision_date \
field, which EMA's product page shows as the latest procedure's date; it can differ from the \
Commission decision. Read the decision date on the procedure's own EMA page, such as its referral \
page.";
fn fields(id: Option<&DrugId>) -> crate::mapped::Problems {
    crate::mapped::Problems {
        source: Source::Ema,
        record: id.and_then(|id| crate::mapped::text(&id.to_string()).ok()),
        list: Vec::new(),
    }
}

/// Inspect this source's validated local catalog without reading rows or synchronizing.
pub(crate) fn bundle_state(leg: &Leg<'_>) -> Result<biomcp_types::LocalBundleState, RequestError> {
    Ok(leg
        .stored_bundle_state(&MEDICINES)?
        .with(leg.stored_bundle_state(&referrals::REFERRALS)?))
}

pub(crate) const SCHEDULED: &[&dyn biomcp_fetch::ScheduledBundle] =
    &[&MEDICINES, &referrals::REFERRALS];

/// Complete source policy and command declaration.
pub(crate) mod decl;
