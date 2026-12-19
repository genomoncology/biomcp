//! Recover the current set from DailyMed after an openFDA miss, reading DailyMed SPL XML when
//! openFDA lacks the set and listing matching sets when several share a brand or license.
use super::{SOURCE, currency};
use crate::drug::{resolve::within, selected_as};
use crate::{Ctx, Outcome, status};
use biodata::{DrugIdentityLevel, Text};
use biomcp_adapters::dailymed::{self, CurrentLabel, Filter};
use biomcp_fetch::RequestError;
use biomcp_types::{
    DrugGet, DrugHeader, DrugNameMatch, DrugPage, DrugSearch, DrugSource, QueryInvalid, Reason,
    ReplyBody, Request, Source, SourceOutcome, SourceStatus, Status, StepKind,
};

/// Maximum number of other brand names listed in a shared-label notice.
const OTHER_BRANDS: usize = 10;

/// Outcome of consulting DailyMed after openFDA returned no label.
pub(in crate::drug) enum Recovery {
    /// Recovered a single label (from openFDA or DailyMed), listed several matching DailyMed sets,
    /// or failed while reading a confirmed DailyMed set.
    Answered(Vec<Outcome>),
    /// DailyMed answered cleanly with zero matching sets for this brand or application.
    Absent,
    /// DailyMed's listing could not be read (error, stale, or truncated).
    Failed {
        /// DailyMed source row describing why the listing could not be read.
        dailymed: SourceOutcome,
        /// Local transport/cache failure, when one occurred.
        local: Option<RequestError>,
    },
}

pub(in crate::drug) fn recover(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    filter: Filter<'_>,
    discovery: &mut Outcome,
) -> Recovery {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let rows = match currency::current(&leg, filter) {
        Ok(Some(rows)) => rows,
        Ok(None) => {
            let remaining = leg.command_remaining();
            drop(leg.finish());
            command.finish(remaining);
            return Recovery::Failed {
                dailymed: biomcp_adapters::registry::outcome(
                    Source::Dailymed,
                    SourceStatus::Failed(Some(Reason::Unavailable)),
                ),
                local: None,
            };
        }
        Err(error) => {
            let remaining = leg.command_remaining();
            let dailymed = status::source(Source::Dailymed, leg.finish(), Some(error));
            command.finish(remaining);
            return Recovery::Failed {
                dailymed,
                local: status::local(error),
            };
        }
    };

    let matched = filter_matching(rows, filter);
    let current = match matched.as_slice() {
        [] => {
            let remaining = leg.command_remaining();
            drop(leg.finish());
            command.finish(remaining);
            return Recovery::Absent;
        }
        [single] => single,
        many => {
            let remaining = leg.command_remaining();
            drop(leg.finish());
            command.finish(remaining);
            return Recovery::Answered(vec![multiple_sets(cx, queries, filter, many, discovery)]);
        }
    };

    let (products, product_notice) = match dailymed::product_names(&leg, current.setid()) {
        Ok(names) if !leg.take_report().stale => (Some(names), None),
        Ok(_) | Err(_) => (
            None,
            Some("DailyMed product names could not be read for this set."),
        ),
    };
    let remaining = leg.command_remaining();
    drop(leg.finish());
    command.finish(remaining);

    // Choose only a set DailyMed lists under the requested brand.
    if let Filter::Name(asked) = filter {
        let confirmed = match products.as_deref() {
            Some(names) => names
                .iter()
                .any(|name| DrugNameMatch::same_identity(name.as_str(), asked.as_str())),
            None => dailymed::title_lists_brand(current.title().as_str(), asked.as_str()),
        };
        if !confirmed {
            return Recovery::Absent;
        }
    }

    read_single(
        &within(cx, remaining),
        queries,
        filter,
        current,
        products.as_deref(),
        product_notice,
        discovery,
    )
}

fn read_single(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    filter: Filter<'_>,
    current: &CurrentLabel,
    products: Option<&[Text]>,
    product_notice: Option<&str>,
    discovery: &mut Outcome,
) -> Recovery {
    let mut parts = match selected_as(cx, queries, current.setid(), false) {
        Ok(parts) => parts,
        Err(error) => {
            currency::guide(
                discovery,
                format!("Could not read DailyMed's current set ({error})."),
            );
            return Recovery::Absent;
        }
    };
    if parts.iter().any(|part| part.status() == Status::Failed) {
        return Recovery::Answered(parts);
    }
    let asked = match filter {
        Filter::Name(name) => Some(name),
        Filter::Application(_) | Filter::Set(_) => None,
    };
    for part in &mut parts {
        let Some(header) = currency::identity(&mut part.body) else {
            currency::guide(
                discovery,
                format!(
                    "openFDA does not carry this label, and DailyMed did not supply set {}. View on DailyMed: https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={}",
                    current.setid(),
                    current.setid()
                ),
            );
            return Recovery::Absent;
        };
        let from_dailymed = part
            .sources
            .iter()
            .any(|source| source.source == Source::Dailymed);
        if let Filter::Application(id) = filter {
            let text = id.to_string();
            if !header
                .application_numbers
                .iter()
                .any(|existing| existing.as_str() == text)
                && let Some(application) =
                    crate::next::checked(Text::new(&text), SOURCE, &mut part.problems)
            {
                let mut apps = header.application_numbers.to_vec();
                apps.push(application);
                header.application_numbers = apps.into();
            }
        }
        let notice = apply_products(
            header,
            asked,
            products,
            Some(current.title()),
            &mut part.problems,
        );
        if !from_dailymed {
            currency::guide(part, "DailyMed identifies this as the current label set.");
        }
        if let Some(notice) = notice {
            currency::guide(part, notice);
        }
        if let Some(notice) = product_notice {
            currency::guide(part, notice);
        }
        if !from_dailymed {
            currency::disclose(part, currency::Listing::Active(current.spl_version()));
        }
    }
    Recovery::Answered(parts)
}

/// Keep only DailyMed rows listed under the requested brand (for name filters); application
/// filters keep every row DailyMed lists under that application.
fn filter_matching(rows: Vec<CurrentLabel>, filter: Filter<'_>) -> Vec<CurrentLabel> {
    let Filter::Name(asked) = filter else {
        return rows;
    };
    if rows.len() <= 1 {
        return rows;
    }
    rows.into_iter()
        .filter(|row| dailymed::title_lists_brand(row.title().as_str(), asked.as_str()))
        .collect()
}

/// List all matching DailyMed sets without picking one by guess, offering each as the same
/// label read the caller asked for.
fn multiple_sets(
    cx: &Ctx<'_>,
    queries: &[DrugGet],
    filter: Filter<'_>,
    rows: &[CurrentLabel],
    discovery: &Outcome,
) -> Outcome {
    let Some(first) = queries.first() else {
        return status::empty(biomcp_types::ReplyData::Usage(
            biomcp_types::UsageError::argument("input".into()),
        ));
    };
    let search = match DrugSearch::named(first.input().clone(), DrugSource::OpenfdaLabel, 50) {
        Ok(search) => search,
        Err(_) => {
            return status::empty(biomcp_types::ReplyData::Usage(
                biomcp_types::UsageError::argument("input".into()),
            ));
        }
    };
    let mut out = status::empty(DrugPage::into_reply(search.clone(), None));
    out.problems.extend(discovery.problems.iter().cloned());
    let mut openfda = discovery
        .sources
        .iter()
        .find(|source| source.source == SOURCE)
        .cloned()
        .unwrap_or_else(|| biomcp_adapters::registry::outcome(SOURCE, SourceStatus::Ok));
    openfda.guide(format!(
        "openFDA does not carry this label. DailyMed lists {} matching label sets; choose one by set ID.",
        rows.len()
    ));
    out.sources.push(openfda);
    let mut dm = biomcp_adapters::registry::outcome(Source::Dailymed, SourceStatus::Ok);
    dm.count = Some(rows.len() as u64);
    dm.retrieved_count = Some(rows.len() as u32);
    out.sources.push(dm);

    let headings: Vec<&str> = queries
        .iter()
        .filter_map(|query| query.label_section())
        .map(Text::as_str)
        .collect();
    let app_number = match filter {
        Filter::Application(id) => crate::next::checked(
            Text::new(&id.to_string()),
            Source::Dailymed,
            &mut out.problems,
        ),
        Filter::Name(_) | Filter::Set(_) => None,
    };
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        items.push(listing_header(row, app_number.as_ref(), &mut out.problems));
        if let Some(get) = crate::next::checked(
            asked_for_set(first, &headings, row.setid()),
            Source::OpenfdaLabel,
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::run(
                StepKind::Disambiguate,
                &[Source::OpenfdaLabel],
                Request::GetDrug(get),
                cx.fresh,
            ));
        }
    }
    let returned = items.len() as u32;
    let total = items.len() as u64;
    out.page = Some(status::page_info(0, returned, total));
    out.body = (DrugPage {
        items: items.into(),
        total: Some(total),
        application_type_matched: None,
        application_type_not_stated: None,
    })
    .with_query(search);
    status::item(&mut out, true, false, false);
    out
}

fn listing_header(
    row: &CurrentLabel,
    app_number: Option<&Text>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> DrugHeader {
    let mut header = DrugHeader::new(
        DrugSource::OpenfdaLabel,
        row.setid().clone(),
        DrugIdentityLevel::SplSet,
    );
    header.name = Some(row.title().clone());
    header.version = crate::next::checked(
        Text::new(&row.spl_version().to_string()),
        Source::Dailymed,
        problems,
    );
    header.effective_date = row.published_date().map(Into::into);
    if let Some(app) = app_number {
        header.application_numbers = vec![app.clone()].into();
    }
    header.url = crate::next::checked(
        Text::new(&format!(
            "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={}",
            row.setid()
        )),
        Source::Dailymed,
        problems,
    );
    header
}

fn asked_for_set(
    query: &DrugGet,
    headings: &[&str],
    set: &biodata::DrugId,
) -> Result<DrugGet, QueryInvalid> {
    let read = query.with_native_id(set.clone())?;
    match headings {
        [_, _, ..] => read.for_label(
            Text::new(&headings.join(",")).map_err(|_| QueryInvalid::new(&["label_section"]))?,
        ),
        _ => Ok(read),
    }
}

/// Name the label from DailyMed's published product names for the set, preferring the brand asked
/// for when the set publishes it, and return a notice naming any other brands the set covers.
pub(super) fn apply_products(
    header: &mut DrugHeader,
    asked: Option<&Text>,
    products: Option<&[Text]>,
    title: Option<&Text>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<String> {
    if let Some(products) = products.filter(|list| !list.is_empty()) {
        if let Some(matched) = asked.and_then(|asked| {
            products
                .iter()
                .find(|name| DrugNameMatch::same_identity(name.as_str(), asked.as_str()))
        }) {
            header.name = Some(matched.clone());
        } else if header.name.is_none() {
            header.name = products.first().cloned();
        }
        let others: Vec<&str> = products
            .iter()
            .filter(|name| {
                header.name.as_ref().is_none_or(|shown| {
                    !DrugNameMatch::same_identity(name.as_str(), shown.as_str())
                })
            })
            .map(Text::as_str)
            .collect();
        return shared_notice(&others);
    }
    if header.name.is_none()
        && let Some((name, _)) = title.and_then(|title| title.as_str().split_once(" ("))
    {
        header.name = crate::next::checked(Text::new(name), SOURCE, problems);
    }
    None
}

fn shared_notice(others: &[&str]) -> Option<String> {
    if others.is_empty() {
        return None;
    }
    let listed = others
        .iter()
        .take(OTHER_BRANDS)
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    let names = match others.len().saturating_sub(OTHER_BRANDS) {
        0 => listed,
        more => format!("{listed}, and {more} more"),
    };
    Some(format!(
        "This label also covers {names}, which DailyMed lists under this set."
    ))
}
