//! Compare the version openFDA supplies with DailyMed's current set listing.
use super::SOURCE;
use crate::{Ctx, Outcome};
use biodata::DrugId;
use biomcp_adapters::dailymed::{self, CurrentLabel, Filter};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{DrugGet, DrugHeader, DrugSection, ReplyData, Source};
use std::collections::BTreeMap;

pub(super) const UNCHECKED: &str = "Label currency wasn't checked with DailyMed.";
const ARCHIVED: &str = "DailyMed does not list this set as current.";

pub(super) fn current(
    leg: &Leg<'_>,
    filter: Filter<'_>,
) -> Result<Option<Vec<CurrentLabel>>, RequestError> {
    let listing = dailymed::current(leg, filter);
    if leg.take_report().stale {
        return Ok(None);
    }
    listing
}

#[derive(Clone, Copy)]
pub(super) enum Listing {
    Active(u32),
    Archived,
    Unchecked,
}

enum Currency {
    Current,
    Archived,
    Older { open: u32, daily: u32 },
    Unchecked,
}

impl Currency {
    fn compare(header: &DrugHeader, listing: Listing) -> Self {
        let daily = match listing {
            Listing::Active(daily) => daily,
            Listing::Archived => return Self::Archived,
            Listing::Unchecked => return Self::Unchecked,
        };
        let Some(version) = &header.version else {
            return Self::Unchecked;
        };
        match version.as_str().parse::<u32>() {
            Ok(open) if open == daily => Self::Current,
            Ok(open) if open < daily => Self::Older { open, daily },
            _ => Self::Unchecked,
        }
    }

    fn notice(&self) -> Option<Box<str>> {
        match self {
            Self::Current => None,
            Self::Archived => Some(ARCHIVED.into()),
            Self::Older { open, daily } => Some(
                format!(
                    "openFDA supplies version {open}; DailyMed lists version {daily} for this set."
                )
                .into(),
            ),
            Self::Unchecked => Some(UNCHECKED.into()),
        }
    }
}

/// Only an authoritative empty set lookup establishes that a set is archived.
fn set_version(leg: &Leg<'_>, id: &DrugId) -> Listing {
    match current(leg, Filter::Set(id)) {
        Ok(Some(rows)) => rows
            .first()
            .map_or(Listing::Archived, |row| Listing::Active(row.spl_version())),
        Ok(None) | Err(_) => Listing::Unchecked,
    }
}

pub(super) fn check(cx: &Ctx<'_>, deadline: Deadline<'_>, id: &DrugId, parts: &mut [Outcome]) {
    if !parts
        .iter_mut()
        .any(|part| identity(&mut part.body).is_some())
    {
        return;
    }
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let listed = set_version(&leg, id);
    for part in parts {
        disclose(part, listed);
    }
}

/// Say that a label was read without the check.
pub(in crate::drug) fn unchecked(part: &mut Outcome) {
    disclose(part, Listing::Unchecked);
}

/// Check labels that were read without this check, once per label, as [`super::read::get`] does.
pub(in crate::drug) fn check_current(cx: &Ctx<'_>, queries: &[DrugGet], parts: &mut [Outcome]) {
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let mut checked: Vec<DrugId> = Vec::new();
    for at in 0..parts.len() {
        let Some((part, rest)) = parts.get_mut(at..).and_then(<[_]>::split_first_mut) else {
            break;
        };
        let label = queries
            .get(at)
            .is_some_and(|query| query.sections() == [DrugSection::Label]);
        // A label read from DailyMed itself is DailyMed's current one.
        let daily = part
            .sources
            .iter()
            .any(|row| row.source == Source::Dailymed);
        let Some(id) = identity(&mut part.body).map(|header| header.id.clone()) else {
            continue;
        };
        if !label || daily || checked.contains(&id) {
            continue;
        }
        let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
        let listed = set_version(&leg, &id);
        disclose(part, listed);
        for other in rest {
            if identity(&mut other.body).is_some_and(|header| header.id == id) {
                disclose(other, listed);
            }
        }
        checked.push(id);
    }
    command.finish(deadline.remaining());
}

/// Compare the listing to the record actually read, once per returned label.
pub(super) fn disclose(part: &mut Outcome, listed: Listing) {
    if let Some(header) = identity(&mut part.body)
        && let Some(notice) = Currency::compare(header, listed).notice()
    {
        guide(part, notice);
    }
}

pub(super) fn search(cx: &Ctx<'_>, deadline: Deadline<'_>, out: &mut Outcome) {
    let ReplyData::DrugPage {
        body: Some(page), ..
    } = &mut out.body
    else {
        return;
    };
    let Some(source) = out
        .sources
        .iter_mut()
        .find(|source| source.source == SOURCE)
    else {
        return;
    };
    let items = &mut page.items;
    let leg = cx.fetch.leg(&dailymed::SPEC, deadline).fresh(cx.fresh);
    let mut checks = PageChecks::new(items);
    let (mut active, mut archived, mut unchecked) = (Vec::new(), Vec::new(), false);
    let single = items.len() == 1;
    for item in items {
        let currency = Currency::compare(item, checks.listed(&leg, item));
        item.currency_notice = currency.notice();
        match currency {
            Currency::Current => active.push(item.id.to_string()),
            Currency::Archived => archived.push(item.id.to_string()),
            Currency::Older { .. } => {
                if let Some(message) = &item.currency_notice {
                    source.guide(if single {
                        message.clone()
                    } else {
                        format!("Set {}: {message}", item.id).into()
                    });
                }
            }
            Currency::Unchecked => unchecked = true,
        }
    }
    if !active.is_empty() {
        source.guide(format!(
            "DailyMed lists these sets as current: {}.",
            active.join(", ")
        ));
    }
    if !archived.is_empty() {
        source.guide(format!(
            "DailyMed does not list these sets as current: {}.",
            archived.join(", ")
        ));
    }
    if unchecked {
        source.guide(UNCHECKED);
    }
}

/// Share a product listing across rows of that name and an exact lookup across repeated IDs.
#[derive(Default)]
struct PageChecks {
    counts: BTreeMap<String, usize>,
    names: BTreeMap<String, Result<Option<Vec<CurrentLabel>>, RequestError>>,
    sets: BTreeMap<String, Listing>,
}

impl PageChecks {
    fn new(items: &[DrugHeader]) -> Self {
        let mut checks = Self::default();
        for name in items.iter().filter_map(|item| item.name.as_ref()) {
            *checks
                .counts
                .entry(name.as_str().to_lowercase())
                .or_default() += 1;
        }
        checks
    }

    fn listed(&mut self, leg: &Leg<'_>, item: &DrugHeader) -> Listing {
        if let Some(version) = self.listed_by_name(&item.id) {
            return Listing::Active(version);
        }
        if let Some(name) = &item.name {
            let key = name.as_str().to_lowercase();
            if self.counts.get(&key).is_some_and(|count| *count > 1) {
                self.names
                    .entry(key)
                    .or_insert_with(|| current(leg, Filter::Name(name)));
                if let Some(version) = self.listed_by_name(&item.id) {
                    return Listing::Active(version);
                }
            }
        }
        // A name listing can omit a set filed under another name. Confirm misses by set ID.
        *self
            .sets
            .entry(item.id.to_string())
            .or_insert_with(|| set_version(leg, &item.id))
    }

    fn listed_by_name(&self, id: &DrugId) -> Option<u32> {
        self.names
            .values()
            .filter_map(|listing| match listing {
                Ok(Some(rows)) => Some(rows),
                _ => None,
            })
            .flatten()
            .find(|row| row.setid() == id)
            .map(|row| row.spl_version())
    }
}

pub(super) fn guide(out: &mut Outcome, message: impl Into<Box<str>>) {
    if let Some(source) = out
        .sources
        .iter_mut()
        .find(|source| source.source == SOURCE)
    {
        source.guide(message);
    }
}

pub(super) fn identity(body: &mut ReplyData) -> Option<&mut DrugHeader> {
    match body {
        ReplyData::DrugLabel {
            body: Some(body), ..
        } => Some(&mut body.identity),
        ReplyData::DrugCard {
            body: Some(body), ..
        } => Some(&mut body.header),
        _ => None,
    }
}
