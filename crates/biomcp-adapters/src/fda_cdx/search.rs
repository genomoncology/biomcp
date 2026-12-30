use super::biomarker::Filter;
use super::date::{key, row_date};
use super::identity::{ApplicationMention, application_mention};
use biodata::{CompanionDiagnosticRelation, PartialDate, PublisherDate};
use biomcp_fetch::{BundleInfo, Find, KeyKind, Leg, RequestError};
use biomcp_types::{CompanionDiagnosticRow, DiagnosticSearch, Problem, ProblemCode, Source};
use std::cmp::Ordering;

/// FDA's group table supplies no biomarker column to search.
pub const BIOMARKER_SCOPE: &str = "The biomarker filter searches the FDA individual companion diagnostic table. \
     The FDA group table has no biomarker column.";

/// Native physical association page from one stored complete snapshot.
#[derive(Debug)]
pub struct Search {
    /// Whole physical rows in source order, or newest first over the snapshot when asked.
    pub items: Box<[CompanionDiagnosticRow]>,
    /// Matching physical rows, not tests or unique devices.
    pub total: u64,
    /// Exact local snapshot identity and retrieval metadata.
    pub info: BundleInfo,
    /// Newest checked row date across the entire local snapshot, if any row carries one.
    pub newest_date: Option<PartialDate>,
    /// Why `--fresh` left the existing copy alone, when `--fresh` did not refresh it.
    pub unrefreshed: Option<biomcp_fetch::Unrefreshed>,
    /// Identity conflicts, undated rows and unsupported group-table biomarker evaluation.
    pub problems: Vec<Problem>,
    /// How FDA's biomarker wording was used when the literal name was absent.
    pub biomarker_notice: Option<String>,
    /// Alternate drug spellings identified by table and physical row on this page.
    pub drug_notices: Vec<String>,
}
/// Search source-owned fields without parsing clinical text, refreshing on `--fresh` when within
/// the bundle time limit.
pub fn search(leg: &Leg<'_>, query: &DiagnosticSearch) -> Result<Search, RequestError> {
    let invalid_reply = biomcp_fetch::bad_reply(biomcp_types::Source::FdaCdx, None);
    // Stored cross-references cover link-confirmed applications only.
    // Read the complete snapshot (~244 rows) so `newest_date` reflects the whole copy even on
    // device-ID filters or empty results.
    let application = query.drug_application();
    let biomcp_fetch::SetRows {
        rows,
        info,
        unrefreshed,
    } = super::bundle::read(leg, Find::Exact(KeyKind::Band, "all"))?;
    if query
        .bundle_revision()
        .is_some_and(|v| Some(v.as_str()) != info.content_revision.as_deref())
    {
        return Err(changed_revision());
    }
    let snapshot = info.content_revision.as_deref().ok_or(invalid_reply)?;
    let biomarker = query.biomarker().map_or_else(Filter::default, |asked| {
        let cells = rows.iter().filter_map(|row| match &row.value.relation {
            CompanionDiagnosticRelation::Individual { cells, .. } => {
                Some(cells.biomarker.text.as_ref())
            }
            CompanionDiagnosticRelation::Group { .. } => None,
        });
        Filter::resolve(asked.as_str(), cells)
    });
    let mut matching = Vec::new();
    let mut unreadable = Vec::new();
    let mut newest_date: Option<PartialDate> = None;
    for row in rows {
        let native = row.value;
        let date = row_date(&device_cell(&native.relation).text);
        if let Some(checked) = date.as_ref().and_then(PublisherDate::date)
            && newest_date.is_none_or(|current| key(checked) > key(current))
        {
            newest_date = Some(checked);
        }
        if let Some(id) = application {
            match application_mention(&drug_cell(&native.relation).text, id) {
                ApplicationMention::Match => {}
                ApplicationMention::OtherKind if !native.drug_conflict => continue,
                ApplicationMention::OtherKind | ApplicationMention::Missing => {
                    unreadable.extend(unjoined(&native, id.as_str().get(3..).unwrap_or_default()));
                    continue;
                }
            }
        }
        if matches(&native.relation, query, &biomarker) {
            matching.push((native, date));
        }
    }
    let mut drug_notices = Vec::new();
    let (items, total, mut conflicts) = page(query, matching, &biomarker, &mut drug_notices);
    conflicts.extend(unreadable);
    let mut problems: Vec<Problem> = conflicts
        .into_iter()
        .map(|(table, index, field, code)| Problem {
            source: Source::FdaCdx,
            record: biodata::Text::new(&format!("{snapshot}:{table}:{index}")).ok(),
            field: field.into(),
            code,
        })
        .collect();
    let group_unsupported = query.biomarker().is_some();
    if group_unsupported {
        problems.push(Problem {
            source: Source::FdaCdx,
            record: None,
            field: "group_table".into(),
            code: ProblemCode::FilterUnsupported,
        });
    }
    Ok(Search {
        items,
        total,
        info,
        newest_date,
        unrefreshed,
        problems,
        biomarker_notice: biomarker.notice,
        drug_notices,
    })
}
/// Window, order and page every matching row of the snapshot, never one page.
fn page(
    query: &DiagnosticSearch,
    mut matching: Vec<Dated>,
    biomarker: &Filter<'_>,
    drug_notices: &mut Vec<String>,
) -> (Box<[CompanionDiagnosticRow]>, u64, Vec<Conflict>) {
    let whole = query.sort().is_some() || query.date_from().is_some() || query.date_to().is_some();
    let mut conflicts = Vec::new();
    if whole {
        conflicts.extend(matching.iter().filter_map(undated));
    }
    matching.retain(|(_, date)| within(query, date.as_ref().and_then(PublisherDate::date)));
    if query.sort().is_some() {
        matching.sort_by(newest_first);
    }
    let total = matching.len() as u64;
    let items: Box<[CompanionDiagnosticRow]> = matching
        .into_iter()
        .skip(query.offset() as usize)
        .take(query.limit() as usize)
        .map(|row| {
            conflicts.extend(conflicts_of(&row.0));
            if !whole {
                conflicts.extend(undated(&row));
            }
            super::row::reply(row.0, row.1, query, biomarker, drug_notices)
        })
        .collect();
    (items, total, conflicts)
}
type Dated = (super::raw::Native, Option<PublisherDate>);
type Conflict = (u8, u32, &'static str, ProblemCode);
/// Problems for a row that may refer to the application but has no readable match.
fn unjoined(row: &super::raw::Native, digits: &str) -> Vec<(u8, u32, &'static str, ProblemCode)> {
    if !mentions(&row.relation, digits) {
        return Vec::new();
    }
    let mut found = conflicts_of(row);
    if found.is_empty() && applications(&row.relation).is_empty() {
        let (table, index) = place(&row.relation);
        found.push((table, index, "drug", ProblemCode::ValueUnknown));
    }
    found
}
/// Whether the row's drug cell text or a link address contains the application digits.
fn mentions(row: &CompanionDiagnosticRelation, digits: &str) -> bool {
    let cell = drug_cell(row);
    !digits.is_empty()
        && (cell.text.contains(digits) || cell.links.iter().any(|l| l.href.contains(digits)))
}
fn drug_cell(row: &CompanionDiagnosticRelation) -> &biodata::DiagnosticCell {
    match row {
        CompanionDiagnosticRelation::Individual { cells, .. } => &cells.drug,
        CompanionDiagnosticRelation::Group { cells, .. } => &cells.drug_group,
    }
}
/// Table and physical row position.
fn place(row: &CompanionDiagnosticRelation) -> (u8, u32) {
    match row {
        CompanionDiagnosticRelation::Individual { index, .. } => (0, *index),
        CompanionDiagnosticRelation::Group { index, .. } => (1, *index),
    }
}
fn applications(row: &CompanionDiagnosticRelation) -> &[biodata::DiagnosticDrugApplication] {
    match row {
        CompanionDiagnosticRelation::Individual {
            drug_applications, ..
        }
        | CompanionDiagnosticRelation::Group {
            drug_applications, ..
        } => drug_applications,
    }
}
/// Table, row, field and code of each identity cell this stored row could not read.
fn conflicts_of(row: &super::raw::Native) -> Vec<(u8, u32, &'static str, ProblemCode)> {
    let (table, index) = place(&row.relation);
    [(row.device_conflict, "device"), (row.drug_conflict, "drug")]
        .into_iter()
        .filter(|(conflict, _)| *conflict)
        .map(|(_, field)| (table, index, field, ProblemCode::IdentityConflict))
        .collect()
}
/// The row's own device cell.
fn device_cell(row: &CompanionDiagnosticRelation) -> &biodata::DiagnosticCell {
    match row {
        CompanionDiagnosticRelation::Individual { cells, .. } => &cells.device,
        CompanionDiagnosticRelation::Group { cells, .. } => &cells.device,
    }
}
/// A problem naming a row whose device cell gives no checked date.
fn undated(
    (row, date): &Dated,
) -> Option<(u8, u32, &'static str, ProblemCode)> {
    let (table, index) = place(&row.relation);
    date.as_ref().and_then(PublisherDate::date).is_none()
        .then_some((table, index, "row_date", ProblemCode::ValueUnknown))
}
/// Whether the row date falls in the asked window; an undated row falls in no window.
fn within(query: &DiagnosticSearch, date: Option<PartialDate>) -> bool {
    if query.date_from().is_none() && query.date_to().is_none() {
        return true;
    }
    date.is_some_and(|d| {
        query.date_from().is_none_or(|from| key(d) >= key(from))
            && query.date_to().is_none_or(|to| key(d) <= key(to))
    })
}
/// Newest date first, undated rows last, then physical table and row order.
fn newest_first(
    a: &Dated,
    b: &Dated,
) -> Ordering {
    let by_date = match (a.1.as_ref().and_then(PublisherDate::date), b.1.as_ref().and_then(PublisherDate::date)) {
        (Some(x), Some(y)) => key(y).cmp(&key(x)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    };
    by_date.then_with(|| place(&a.0.relation).cmp(&place(&b.0.relation)))
}
fn changed_revision() -> RequestError {
    biomcp_fetch::SourceError {
        source: Source::FdaCdx,
        reason: biomcp_types::Reason::Rejected,
        status: None,
        tls_cause: None,
        retry_after: None,
    }
    .into()
}
fn matches(row: &CompanionDiagnosticRelation, query: &DiagnosticSearch, filter: &Filter<'_>) -> bool {
    let (devices, biomarker) = match row {
        CompanionDiagnosticRelation::Individual {
            device_ids, cells, ..
        } => (device_ids, Some(cells.biomarker.text.as_ref())),
        CompanionDiagnosticRelation::Group { device_ids, .. } => (device_ids, None),
    };
    query.device_id().is_none_or(|q| {
        devices.iter().any(|id| {
            id == q
                || !q.as_str().contains('/')
                    && id
                        .as_str()
                        .split_once('/')
                        .is_some_and(|(base, _)| base == q.as_str())
        })
    }) && query
        .biomarker()
        .is_none_or(|_| biomarker.is_some_and(|cell| filter.matches(cell)))
        && query
            .name()
            .is_none_or(|q| super::row::name_match(row, q.as_str()).found())
        && query
            .regimen_partner()
            .is_none_or(|q| super::row::regimen_partner(row, q.as_str()))
}
