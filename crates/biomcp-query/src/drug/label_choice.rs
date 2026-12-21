//! Choose one label when several share a drug name, by a written rule of facts the sources
//! state, and say which step chose it and how many labels match. BioMCP makes no clinical
//! choice here: no route, indication or product preference enters the rule.
use super::resolve::{Rank, within};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::openfda_label::{self as source, Record};
use biomcp_adapters::{drugsfda, purple_book};
use biomcp_fetch::{Deadline, Leg, RequestError};
use biomcp_types::{DrugGet, DrugHeader, DrugNameMatch, DrugSource, Source, SourceNotice, Status};
use std::cmp::Reverse;

pub(super) use super::label_reason::reason;

/// The label rule a name get applies, stated in every label name lookup.
pub(super) const RANKING: &str = "own brand or generic name (exact brand first unless the name is \
     a generic; brand prefix if none); Orange Book or Purple Book reference, not an authorized \
     generic; several products: partial, first by application number; then original packager, \
     newest date; ties: partial, by set ID";

/// The rank tier of a label no source marks as a reference drug or product.
pub(super) const NOT_REFERENCE: u8 = 1;
/// The rank tier of every label when the reference sources could not be read.
pub(super) const UNCHECKED: u8 = 2;
/// The rank tier, before the reference step, of a label sold under its generic name, such as
/// an authorized generic of a reference application; the step turns it into `NOT_REFERENCE`.
pub(super) const GENERIC_NAMED: u8 = 3;

/// The name rank of a label found only because its brand name begins with the name, as
/// WELLBUTRIN XL begins with Wellbutrin; used only when no label carries the name whole.
pub(super) const PREFIX: u8 = 2;

/// A label carrying the name whole, ranked by the label rule: the name match, then reference
/// (marked later by [`references`]), then original packager, then newest effective date, then
/// set ID, which orders a tie and decides nothing.
pub(super) fn candidate(
    matched: DrugNameMatch,
    row: &Record,
) -> Result<(Rank, DrugHeader), RequestError> {
    ranked(u8::from(matched != DrugNameMatch::Brand), row)
}

/// A label whose brand name only begins with the name, ranked by the same steps.
pub(super) fn prefix_candidate(row: &Record) -> Result<(Rank, DrugHeader), RequestError> {
    ranked(PREFIX, row)
}

fn ranked(name: u8, row: &Record) -> Result<(Rank, DrugHeader), RequestError> {
    let header = row.label_header()?;
    let effective = header
        .effective_date
        .as_ref()
        .and_then(biodata::PublisherDate::date)
        .map_or(0, |date| {
            u32::from(date.year()) * 10_000
                + u32::from(date.month().unwrap_or(0)) * 100
                + u32::from(date.day().unwrap_or(0))
        });
    let rank = (
        name,
        if row.own_brand() {
            NOT_REFERENCE
        } else {
            GENERIC_NAMED
        },
        u8::from(!row.original_packager()),
        Reverse(effective),
        header.id.to_string(),
    );
    Ok((rank, header))
}

/// When some matching label carries the name as its generic name, the name is a generic name,
/// so a label whose brand name repeats it (a generic maker filing as "Metformin") is no exact
/// brand match, and every label is ranked by the later steps alone.
pub(super) fn generic_name(candidates: &mut [(Rank, DrugHeader)]) {
    if candidates.iter().any(|((matched, ..), _)| *matched == 1) {
        for ((matched, ..), _) in candidates {
            *matched = 1;
        }
    }
}

/// Whether the labels were found by brand prefix, and the distinct brand names they carry.
pub(super) fn prefixed(candidates: &[(Rank, DrugHeader)]) -> Option<Vec<String>> {
    let ((matched, ..), _) = candidates.first()?;
    if *matched != PREFIX {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    for (_, header) in candidates {
        if let Some(name) = header.name.as_ref().map(|n| n.as_str().to_uppercase())
            && !names.contains(&name)
        {
            names.push(name);
        }
    }
    Some(names)
}

/// Mark the labels of the best name match whose application is a reference: a Drugs@FDA
/// application with a product its `reference_drug` marks (the Orange Book Reference Listed
/// Drug), or a BLA the bundled Purple Book names as a biosimilar's reference product. Then sort
/// by the whole rule. Only labels still tied on the name step are checked, and only when more
/// than one is.
fn references(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    candidates: &mut [(Rank, DrugHeader)],
    discovery: &mut Outcome,
) {
    let Some(best) = candidates.iter().map(|((matched, ..), _)| *matched).min() else {
        return;
    };
    let named = |rank: &Rank| rank.0 == best;
    if candidates.iter().filter(|(rank, _)| named(rank)).count() > 1 {
        let mut fda: Vec<Text> = Vec::new();
        let mut blas: Vec<String> = Vec::new();
        for (_, header) in candidates.iter().filter(|(rank, _)| named(rank)) {
            for application in header.application_numbers.iter() {
                let number = application.as_str();
                if number.starts_with("BLA") {
                    if !blas.iter().any(|seen| seen == number) {
                        blas.push(number.to_owned());
                    }
                } else if (number.starts_with("NDA") || number.starts_with("ANDA"))
                    && !fda.contains(application)
                {
                    fda.push(application.clone());
                }
            }
        }
        // Sorted, so one set of labels always asks the same request.
        fda.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        blas.sort();
        match designated(&within(cx, deadline.remaining()), &fda, &blas, discovery) {
            Ok(found) => mark(candidates, best, &found),
            Err(why) => {
                disclose(
                    discovery,
                    format!("Could not check which labels are a reference drug or product: {why}."),
                );
                for (rank, _) in candidates.iter_mut().filter(|(rank, _)| named(rank)) {
                    rank.1 = UNCHECKED;
                }
            }
        }
    }
    unmark(candidates);
    arrange(candidates);
}

/// Mark the labels of the best name match whose application `found` names as a reference. A
/// reference application's labels under a brand of their own are its reference labels; a label
/// sold under the generic name (an authorized generic) counts only for a reference application
/// no branded label carries, so Zoloft's label, which carries both NDA019839 and NDA020990,
/// keeps the authorized generic of NDA020990 out.
pub(super) fn mark(candidates: &mut [(Rank, DrugHeader)], best: u8, found: &[String]) {
    let references = |header: &DrugHeader| -> Vec<Text> {
        header
            .application_numbers
            .iter()
            .filter(|number| found.iter().any(|f| f == number.as_str()))
            .cloned()
            .collect()
    };
    let branded: Vec<Text> = candidates
        .iter()
        .filter(|(rank, _)| rank.0 == best && rank.1 == NOT_REFERENCE)
        .flat_map(|(_, header)| references(header))
        .collect();
    for (rank, header) in candidates.iter_mut() {
        let mine = references(header);
        if rank.0 == best
            && !mine.is_empty()
            && (rank.1 == NOT_REFERENCE || mine.iter().any(|a| !branded.contains(a)))
        {
            rank.1 = 0;
        }
    }
}

/// The application a label belongs to, in stable application-number order: the lowest of its
/// numbers by their digits, so a holder's label that also lists a newer application groups with
/// its repackaged copies that list only the first. A label under no NDA, ANDA or BLA, such as an
/// OTC monograph (M012) or unapproved label, is its own product, keyed by its set ID: a monograph
/// names a rule many firms' products follow, not one product, so the date never chooses among
/// them. A label with no number sorts last.
fn application(header: &DrugHeader) -> (u32, String, String) {
    let digits = |number: &Text| {
        number
            .as_str()
            .trim_start_matches(|c: char| c.is_ascii_alphabetic())
            .parse::<u32>()
            .unwrap_or(u32::MAX)
    };
    let mut numbers: Vec<&Text> = header.application_numbers.iter().collect();
    numbers.sort_by_key(|number| (digits(number), number.as_str().to_owned()));
    let Some(first) = numbers.first() else {
        return (u32::MAX, String::new(), header.id.to_string());
    };
    let approved = ["NDA", "ANDA", "BLA"]
        .iter()
        .any(|kind| first.as_str().starts_with(kind));
    (
        digits(first),
        first.as_str().to_owned(),
        if approved {
            String::new()
        } else {
            header.id.to_string()
        },
    )
}

/// Order labels by the rule: name, reference, then application number, and within one
/// application original packager, newest effective date and set ID. When the labels left after
/// the reference step belong to several applications, the first label of each comes first, so
/// the alternatives offer the other products before more labels of the chosen one.
pub(super) fn arrange(candidates: &mut [(Rank, DrugHeader)]) {
    candidates.sort_by(|(a, x), (b, y)| {
        (a.0, a.1, application(x), a.2, a.3, &a.4).cmp(&(b.0, b.1, application(y), b.2, b.3, &b.4))
    });
    let Some((name, reference)) = candidates.first().map(|(rank, _)| (rank.0, rank.1)) else {
        return;
    };
    let left = candidates
        .iter()
        .take_while(|(rank, _)| (rank.0, rank.1) == (name, reference))
        .count();
    let Some(head) = candidates.get_mut(..left) else {
        return;
    };
    let mut seen = Vec::new();
    let (mut firsts, mut rest) = (Vec::new(), Vec::new());
    for entry in head.iter() {
        let key = application(&entry.1);
        if seen.contains(&key) {
            rest.push(entry.clone());
        } else {
            seen.push(key);
            firsts.push(entry.clone());
        }
    }
    if firsts.len() < 2 {
        return;
    }
    firsts.append(&mut rest);
    for (slot, entry) in head.iter_mut().zip(firsts) {
        *slot = entry;
    }
}

/// What the rule saw among the labels: the chosen label first.
pub(super) struct Analysis<'a> {
    pub(super) own: usize,
    pub(super) referenced: usize,
    /// The first label of each application left after the reference step, in order.
    pub(super) products: Vec<&'a DrugHeader>,
    /// Labels of the chosen label's application.
    pub(super) in_application: usize,
    pub(super) original: usize,
    pub(super) newest: usize,
}

pub(super) fn analyse(candidates: &[(Rank, DrugHeader)]) -> Option<Analysis<'_>> {
    let ((name, reference, copy, date, _), chosen) = candidates.first()?;
    let own: Vec<&(Rank, DrugHeader)> = candidates.iter().filter(|(r, _)| r.0 == *name).collect();
    let left: Vec<&(Rank, DrugHeader)> = own
        .iter()
        .copied()
        .filter(|(r, _)| r.1 == *reference)
        .collect();
    let mut keys = Vec::new();
    let mut products = Vec::new();
    for &entry in &left {
        let key = application(&entry.1);
        if !keys.contains(&key) {
            keys.push(key);
            products.push(&entry.1);
        }
    }
    let mine = application(chosen);
    let same: Vec<&(Rank, DrugHeader)> = left
        .iter()
        .copied()
        .filter(|(_, h)| application(h) == mine)
        .collect();
    let original: Vec<&(Rank, DrugHeader)> =
        same.iter().copied().filter(|(r, _)| r.2 == *copy).collect();
    let newest = original.iter().filter(|(r, _)| r.3 == *date).count();
    Some(Analysis {
        own: own.len(),
        referenced: left.len(),
        products,
        in_application: same.len(),
        original: original.len(),
        newest,
    })
}

/// Outside the reference step a label sold under its generic name ranks as any other label.
pub(super) fn unmark(candidates: &mut [(Rank, DrugHeader)]) {
    for (rank, _) in candidates.iter_mut() {
        if rank.1 == GENERIC_NAMED {
            rank.1 = NOT_REFERENCE;
        }
    }
}

/// The applications Drugs@FDA marks as a Reference Listed Drug and the BLAs the Purple Book
/// names as a reference product, or why they could not be read.
fn designated(
    cx: &Ctx<'_>,
    fda: &[Text],
    blas: &[String],
    discovery: &mut Outcome,
) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    if !fda.is_empty() {
        let command = cx.fetch.command_deadline(cx.budget);
        let leg = cx
            .fetch
            .leg(&drugsfda::SPEC, command.deadline())
            .fresh(cx.fresh);
        let read = drugsfda::reference_listed(&leg, fda);
        let remaining = leg.command_remaining();
        let attempt = status::source(Source::Drugsfda, leg.finish(), read.as_ref().err().copied());
        command.finish(remaining);
        if let Some(source) = discovery.sources.first_mut() {
            source.notices.extend(attempt.notices);
        }
        found.extend(read.map_err(|error| format!("Drugs@FDA: {error}"))?);
    }
    if !blas.is_empty() {
        let command = cx.fetch.command_deadline(cx.budget);
        let leg = cx.fetch.leg(&purple_book::SPEC, command.deadline());
        let names: Vec<&str> = blas.iter().map(String::as_str).collect();
        let read = purple_book::reference_products(&leg, &names);
        let remaining = leg.command_remaining();
        drop(leg.finish());
        command.finish(remaining);
        found.extend(read.map_err(|error| format!("Purple Book: {error}"))?);
    }
    Ok(found)
}

/// Mark the reply partial when the labels left belong to several applications, when labels
/// of one application tie on every step, when the reference step could not be read, or when
/// only repackaged copies of one application were found; the reason or a notice says which.
pub(super) fn settle(candidates: &[(Rank, DrugHeader)], out: &mut Outcome) {
    let unchecked = candidates
        .first()
        .is_some_and(|((_, reference, ..), _)| *reference == UNCHECKED);
    let unsettled = analyse(candidates).is_some_and(|a| a.products.len() > 1 || a.newest > 1);
    // Copies alone after the recovery: no original packager's label was confirmed or read.
    let copies = repackaged_application(candidates).is_some();
    if !unsettled && !unchecked && !copies {
        return;
    }
    if out.status() == Status::Complete {
        status::item(out, true, false, true);
    }
    // A lone copy has no reason to state, so its gap is the choice itself.
    let at = if candidates.len() == 1 {
        biodata::text!("/result/identity/name_resolution")
    } else {
        biodata::text!("/result/identity/name_resolution/reason")
    };
    status::missing(out, at, Source::OpenfdaLabel, None);
}

/// Apply the reference step, then recover a holder's label for a brand found only on
/// repackaged copies; returns the recovered label's reads.
pub(super) fn choose(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    queries: &[DrugGet],
    candidates: &mut Vec<(Rank, DrugHeader)>,
    discovery: &mut Outcome,
) -> Option<Vec<Outcome>> {
    references(cx, deadline, candidates, discovery);
    recover(cx, deadline, queries, candidates, discovery)
}

/// A brand found only on repackager copies can use the original packager's label from the
/// same application, found by its application number or, when openFDA left that label's name
/// tags empty, by its product data and DailyMed's record of it (1568). Multiple possible
/// applications give no basis for recovering one holder.
fn recover(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    queries: &[DrugGet],
    candidates: &mut Vec<(Rank, DrugHeader)>,
    discovery: &mut Outcome,
) -> Option<Vec<Outcome>> {
    let application = repackaged_application(candidates).cloned()?;
    let (effective, reference) = candidates
        .first()
        .map(|(rank, _)| (rank.3.0, rank.1))
        .unwrap_or((0, NOT_REFERENCE));
    let mut found = find_holders(&within(cx, deadline.remaining()), &application, discovery);
    let listed = !found.holders.is_empty();
    let mut newer = Vec::new();
    let read = if listed {
        read_holder(cx, deadline, queries, &application, &mut found, discovery)
    } else {
        let brand = published(queries.first()?.input(), candidates);
        let copies = super::openfda_label::Copies {
            brand: &brand,
            application: &application,
            makers: &found.makers,
            effective,
        };
        let untagged =
            super::openfda_label::find_untagged(cx, deadline, queries, &copies, discovery);
        newer = untagged.newer;
        untagged.confirmed.map(|(holder, read)| {
            found.holders.push(holder);
            read
        })
    };
    let Some(read) = read else {
        keep_copy(&application, effective, listed, &newer, discovery);
        return None;
    };
    // The holder's labels share the copies' one application, so its reference step too.
    for (rank, _) in &mut found.holders {
        rank.1 = reference;
    }
    let alone = candidates.len() == 1;
    found.holders.append(candidates);
    *candidates = found.holders;
    // One copy alone needed no reference check; with the holder's label there are several.
    if alone {
        references(cx, deadline, candidates, discovery);
    }
    Some(read)
}

/// Read the first original packager's label the application search found, when the read agrees
/// on the application.
fn read_holder(
    cx: &Ctx<'_>,
    deadline: &Deadline<'_>,
    queries: &[DrugGet],
    application: &Text,
    found: &mut Holders,
    discovery: &mut Outcome,
) -> Option<Vec<Outcome>> {
    found.holders.sort_by(|a, b| a.0.cmp(&b.0));
    let (_, holder) = found.holders.first()?;
    let read = crate::next::checked(
        super::selected_as(&within(cx, deadline.remaining()), queries, &holder.id, true),
        DrugSource::OpenfdaLabel.source(),
        &mut discovery.problems,
    )?;
    if !read
        .iter()
        .all(|out| super::label_application::verified_label(out, application.as_str()))
    {
        return None;
    }
    disclose(
        discovery,
        format!(
            "The brand search found repackaged copies; checked application {application} for the original packager's label."
        ),
    );
    Some(read)
}

/// Say that the label kept is a repackager's copy, why, its date, and the newer untagged labels.
fn keep_copy(
    application: &Text,
    effective: u32,
    listed: bool,
    newer: &[(Rank, DrugHeader)],
    discovery: &mut Outcome,
) {
    disclose(
        discovery,
        if listed {
            format!(
                "The holder label for {application} could not be read. The fallback label is a repackager's copy."
            )
        } else {
            format!("No original packager's label for {application} could be confirmed.")
        },
    );
    disclose(
        discovery,
        match effective {
            0 => "This label is a repackager's copy. It states no effective date.".to_owned(),
            date => format!(
                "This label is a repackager's copy. Its effective date is {}.",
                super::label_reason::day(date)
            ),
        },
    );
    if !newer.is_empty() {
        disclose(
            discovery,
            format!(
                "openFDA holds newer labels that name this brand but carry no name tags, and none was confirmed as the original packager's for {application}: {}.",
                super::label_reason::sets(newer)
            ),
        );
    }
    disclose(
        discovery,
        format!(
            "For FDA approval documents, use get drug {application} approvals --source drugsfda."
        ),
    );
}

/// The typed brand as the first copy publishes it, when that copy's name is the typed brand.
fn published(typed: &Text, candidates: &[(Rank, DrugHeader)]) -> Text {
    candidates
        .first()
        .and_then(|(_, header)| header.name.as_ref())
        .filter(|name| DrugNameMatch::same_identity(name.as_str(), typed.as_str()))
        .unwrap_or(typed)
        .clone()
}

/// What one application's labels say: its original packagers' labels, and the product NDCs of
/// the original packager that its repackaged copies name.
#[derive(Default)]
struct Holders {
    holders: Vec<(Rank, DrugHeader)>,
    makers: Vec<String>,
}

fn find_holders(cx: &Ctx<'_>, application: &Text, discovery: &mut Outcome) -> Holders {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&source::SPEC, command.deadline())
        .fresh(cx.fresh);
    let found = original_packagers(&leg, application, &mut discovery.problems);
    let remaining = leg.command_remaining();
    let error = found.as_ref().err().copied();
    let attempt = status::source(DrugSource::OpenfdaLabel.source(), leg.finish(), error);
    command.finish(remaining);
    if let Some(source) = discovery.sources.first_mut() {
        source.notices.extend(attempt.notices);
    }
    match found {
        Ok(found) => found,
        Err(error) => {
            disclose(
                discovery,
                format!(
                    "Could not check application {application} for the original packager: {error}."
                ),
            );
            Holders::default()
        }
    }
}

pub(super) fn disclose(discovery: &mut Outcome, message: String) {
    if let Some(source) = discovery.sources.first_mut() {
        source.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }
}

fn repackaged_application(candidates: &[(Rank, DrugHeader)]) -> Option<&Text> {
    let [application] = candidates.first()?.1.application_numbers.as_ref() else {
        return None;
    };
    if !application
        .as_str()
        .parse::<DrugId>()
        .is_ok_and(|id| DrugSource::Drugsfda.accepts(&id))
    {
        return None;
    }
    candidates
        .iter()
        .all(|((matched, _, copy, ..), header)| {
            (*matched, *copy) == (0, 1)
                && header.application_numbers.as_ref() == std::slice::from_ref(application)
        })
        .then_some(application)
}

fn original_packagers(
    leg: &Leg<'_>,
    application: &Text,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Result<Holders, RequestError> {
    let mut offset = 0;
    let mut found = Holders::default();
    loop {
        // An application number, not a drug name, is sent as typed.
        let number = crate::drug::search_names::as_typed(application);
        let page = source::search(leg, &number, 50, offset).page?;
        problems.extend(page.problems);
        for row in &page.window.rows {
            if row.original_packager() {
                let (rank, header) = candidate(DrugNameMatch::Brand, row)?;
                if header.application_numbers.contains(application) {
                    // The input matched the brand on the copies; the application links the
                    // original, whose own published name may be generic.
                    found.holders.push((rank, header));
                }
            } else {
                found
                    .makers
                    .extend(row.original_packager_ndcs().map(str::to_owned));
            }
        }
        let Some(next) = page.window.next_offset() else {
            return Ok(found);
        };
        offset = next;
    }
}
