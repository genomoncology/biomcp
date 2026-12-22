//! Map full current-label section reads and phrase searches to the reply.
use super::super::section_name;
use crate::{Ctx, Outcome};
use biomcp_adapters::{openfda_label as source, received_date};
use biomcp_fetch::RequestError;
use biomcp_types::{DrugGet, ReplyBody, Section, SourceStatus};
use biomcp_types::{DrugLabel, DrugLabelText, Request, StepKind};
use source::SubsectionPage;

/// An omitted fragment limit keeps the default page size; the text budget may stop it sooner.
fn fragment_limit(query: &DrugGet) -> u32 {
    query.section_limit().unwrap_or(50)
}
/// An identity card with one next call per label heading the record carries.
fn card(
    cx: &Ctx<'_>,
    query: &DrugGet,
    record: &source::Record,
    fetched: Option<i64>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let card = record.card(received_date(fetched))?;
    for heading in source::HEADINGS
        .into_iter()
        .filter(|h| record.has_heading(h))
    {
        if let Some(heading) = crate::next::checked(
            heading.parse(),
            biomcp_types::Source::OpenfdaLabel,
            &mut out.problems,
        ) && let Some(request) = crate::next::checked(
            query.for_label(heading),
            biomcp_types::Source::OpenfdaLabel,
            &mut out.problems,
        ) {
            out.next.push(crate::next::Step::run(
                StepKind::Section,
                &[biomcp_types::Source::OpenfdaLabel],
                Request::GetDrug(request),
                cx.fresh,
            ));
        }
    }
    out.body = card.with_query(query.clone());
    Ok(())
}
pub(super) fn select(
    cx: &Ctx<'_>,
    query: &DrugGet,
    record: &source::Record,
    fetched: Option<i64>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    if query.sections().is_empty() {
        return card(cx, query, record, fetched, out);
    }
    if !query.label_find().is_empty() {
        return find(cx, query, record, fetched, out);
    }
    let recent_major_changes = recent(query, record, &mut out.problems);
    let Some(asked) = query.label_section().map(|h| h.as_str()) else {
        out.body = section_names(query, record, recent_major_changes)?;
        return Ok(());
    };
    let (field, subsection) = asked
        .split_once(':')
        .map_or((asked, None), |(field, subsection)| {
            (field.trim(), Some(subsection.trim()))
        });
    let Some(heading) = biomcp_types::openfda_label_field(field) else {
        section_name::report(out, record.source(), field);
        out.body = no_section(
            query,
            record,
            section_name::hint(record.source(), field),
            recent_major_changes,
        )?;
        return Ok(());
    };
    if !record.has_heading(heading) {
        out.body = absent_heading(query, record, field, heading, recent_major_changes)?;
        return Ok(());
    }
    let label_source = record.source();
    let offset = query.section_offset().unwrap_or(0);
    let limit = fragment_limit(query);
    let identity = record.label_header()?;
    let mut matching = Box::default();
    let (data, subsection_hint) = if let Some(asked) = subsection {
        subsection_text(
            record,
            query,
            heading,
            asked,
            cx.label_bytes,
            &identity,
            &mut matching,
        )?
    } else {
        (record.label(heading, offset, limit, cx.label_bytes)?, None)
    };
    if !matching.is_empty() {
        ambiguous(out, label_source);
        alternatives(cx, query, heading, &matching, label_source, out);
    }
    let label = section_page(query, cx.fresh, fetched, label_source, data, out);
    let hint = if let Some(message) = subsection_hint {
        Some(
            message
                .parse()
                .map_err(|_| biomcp_fetch::bad_reply(label_source, Some(200)))?,
        )
    } else {
        no_room(&label, label_source)?.or(printed_name(field, heading, label_source)?)
    };
    out.body = (DrugLabel {
        identity,
        boxed_warning_notice: None,
        hint,
        outline: {
            let mut record = biodata::DrugLabelOutline::default();
            record.recent_major_changes = recent_major_changes;
            record.sections = matching;
            record
        },
        label,
    })
    .with_query(query.clone());
    Ok(())
}

/// BioMCP's own pointer to the headings an ambiguous subsection matched, which the reply lists
/// in `sections`; it quotes none of them.
const AMBIGUOUS: &str = "More than one subsection matches. Use the section name, a colon and the \
    full heading from sections (number and title) in label_section (--label-section on the command line).";

fn alternatives(
    cx: &Ctx<'_>,
    query: &DrugGet,
    field: &str,
    matches: &[biodata::Text],
    source: biomcp_types::Source,
    out: &mut Outcome,
) {
    let mut counts = std::collections::BTreeMap::new();
    for heading in matches {
        *counts
            .entry(heading.as_str().to_lowercase())
            .or_insert(0usize) += 1;
    }
    for heading in matches {
        let heading = heading.as_str();
        if heading.contains(',') || counts.get(&heading.to_lowercase()) != Some(&1) {
            continue;
        }
        if let Some(selector) = crate::next::checked(
            biodata::Text::new(&format!("{field}:{heading}")),
            source,
            &mut out.problems,
        ) && let Some(request) =
            crate::next::checked(query.for_label(selector), source, &mut out.problems)
        {
            out.next.push(crate::next::Step::run(
                StepKind::Section,
                &[source],
                Request::GetDrug(request),
                cx.fresh,
            ));
        }
    }
}

/// A subsection that matches several headings is an unsettled lookup, as an ambiguous name is
/// elsewhere: the reply is `partial` and names the listed headings as what is missing.
fn ambiguous(out: &mut Outcome, source: biomcp_types::Source) {
    if out.status() == biomcp_types::Status::Complete {
        crate::status::item(out, true, false, true);
    }
    crate::status::missing(out, biodata::text!("/result/sections"), source, None);
}

/// The selected subsection's text, or the hint saying why there is none. When several
/// subsections match, `matching` receives each of their headings as the label prints it.
fn subsection_text(
    record: &source::Record,
    query: &DrugGet,
    heading: &str,
    asked: &str,
    budget: usize,
    identity: &biomcp_types::DrugHeader,
    matching: &mut Box<[biodata::Text]>,
) -> Result<(Option<DrugLabelText>, Option<String>), RequestError> {
    let offset = query.section_offset().unwrap_or(0);
    let limit = fragment_limit(query);
    let result = record.label_subsection(heading, asked, offset, limit, budget)?;
    Ok(match result {
        SubsectionPage::Data(data) => (Some(*data), None),
        SubsectionPage::Missing => (
            None,
            Some(format!(
                "{} has no subsection {asked:?} in {heading}",
                label_name(identity)
            )),
        ),
        SubsectionPage::Ambiguous(matches) => {
            *matching = matches.into_iter().map(|heading| heading.heading).collect();
            (None, Some(AMBIGUOUS.to_owned()))
        }
    })
}

/// Retain source fragment offsets and keep the original selector in the continuation.
fn section_page(
    query: &DrugGet,
    fresh: bool,
    fetched: Option<i64>,
    label_source: biomcp_types::Source,
    data: Option<DrugLabelText>,
    out: &mut Outcome,
) -> Section<DrugLabelText> {
    match data {
        Some(mut data) => {
            data.retrieved = received_date(fetched);
            let offset = data.offset;
            let returned = data.fragments.len() as u32;
            let total = data.total.unwrap_or(0);
            out.page = Some(crate::status::page_info(offset, returned, total));
            if let Some(next) = offset
                .checked_add(returned)
                .filter(|n| u64::from(*n) < total)
                && let Some(request) = crate::next::checked(
                    query.at_section_offset(next),
                    label_source,
                    &mut out.problems,
                )
            {
                out.next.push(crate::next::Step::run(
                    StepKind::Page,
                    &[biomcp_types::Source::OpenfdaLabel],
                    Request::GetDrug(request),
                    fresh,
                ));
            }
            Section::Data {
                source: label_source,
                data,
            }
        }
        None => Section::Empty {
            source: label_source,
            record: None,
        },
    }
}

/// Search the whole section and cite the result without sending its full text.
fn find(
    cx: &Ctx<'_>,
    query: &DrugGet,
    record: &source::Record,
    fetched: Option<i64>,
    out: &mut Outcome,
) -> Result<(), RequestError> {
    let label_source = record.source();
    let identity = record.label_header()?;
    let Some(asked) = query.label_section().map(biodata::Text::as_str) else {
        out.body = find_all(record, query, fetched, cx.label_bytes, out)?.with_query(query.clone());
        return Ok(());
    };
    let Some(heading) = biomcp_types::openfda_label_field(asked) else {
        section_name::report(out, label_source, asked);
        out.body = no_section(
            query,
            record,
            section_name::hint(label_source, asked),
            Box::default(),
        )?;
        return Ok(());
    };
    let (label, hint) = match record.find_label(heading, query.label_find(), cx.label_bytes) {
        Ok(Some(mut data)) => {
            data.retrieved = received_date(fetched);
            let hint = printed_name(asked, data.heading.heading.as_str(), label_source)?;
            (
                Section::Data {
                    source: label_source,
                    data,
                },
                hint,
            )
        }
        Ok(None) => {
            out.body = absent_heading(query, record, asked, heading, Box::default())?;
            return Ok(());
        }
        Err(error) => {
            fail_source(out, label_source, error);
            crate::status::item(out, true, false, true);
            (
                Section::unavailable(label_source, biomcp_types::Reason::BadReply),
                None,
            )
        }
    };
    out.body = DrugLabel {
        identity,
        boxed_warning_notice: None,
        hint,
        outline: biodata::DrugLabelOutline::default(),
        label,
    }
    .with_query(query.clone());
    Ok(())
}

/// Search the label once. Show one set of excerpts and name any other matching sections.
fn find_all(
    record: &source::Record,
    query: &DrugGet,
    fetched: Option<i64>,
    budget: usize,
    out: &mut Outcome,
) -> Result<DrugLabel, RequestError> {
    let label_source = record.source();
    let mut readable = None;
    let mut matched = None;
    let mut sections = Vec::new();
    let mut unread = false;
    for heading in source::HEADINGS {
        match record.find_label(heading, query.label_find(), budget) {
            Ok(Some(data)) if data.search.as_ref().is_some_and(|search| search.matched) => {
                if matched.is_some() {
                    sections.push(data.heading.heading);
                } else {
                    matched = Some(data);
                }
            }
            Ok(Some(data)) if readable.is_none() => readable = Some(data),
            Ok(_) => {}
            Err(error) => {
                unread = true;
                fail_source(out, label_source, error);
            }
        }
    }
    let hint = match (matched.is_some(), unread, sections.is_empty()) {
        (false, false, _) => Some("No matches in the label sections."),
        (false, true, _) => {
            Some("No matches in readable sections. Some sections could not be searched.")
        }
        (true, true, true) => Some("Some sections could not be searched."),
        (true, true, false) => {
            Some("Some sections could not be searched. Use label_section to read other matches.")
        }
        (true, false, false) => Some("Use label_section to read other matches."),
        (true, false, true) => None,
    };
    if unread {
        crate::status::item(out, true, false, true);
    }
    let label = match matched.or(readable) {
        Some(mut data) => {
            data.retrieved = received_date(fetched);
            Section::Data {
                source: label_source,
                data,
            }
        }
        None if unread => Section::unavailable(label_source, biomcp_types::Reason::BadReply),
        None => Section::Empty {
            source: label_source,
            record: None,
        },
    };
    Ok(DrugLabel {
        identity: record.label_header()?,
        boxed_warning_notice: None,
        hint: hint
            .map(str::parse)
            .transpose()
            .map_err(|_| biomcp_fetch::bad_reply(label_source, Some(200)))?,
        outline: {
            let mut record = biodata::DrugLabelOutline::default();

            record.sections = sections.into();
            record
        },
        label,
    })
}

/// Keep the source read's counts and notices when its label section cannot be used.
pub(super) fn fail_source(out: &mut Outcome, source: biomcp_types::Source, error: RequestError) {
    if let Some(row) = out.sources.iter_mut().find(|row| row.source == source) {
        row.set_status(SourceStatus::Failed(crate::status::reason(error)));
    } else if let Some(row) = out.sources.first_mut() {
        row.set_status(SourceStatus::Failed(crate::status::reason(error)));
    }
}

/// The label's recent major changes, except beside a read of that section, which already
/// carries its text.
fn recent(
    query: &DrugGet,
    record: &source::Record,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Box<[biodata::Text]> {
    if query
        .label_section()
        .is_some_and(|h| h.as_str().starts_with("recent_major_changes"))
    {
        return Box::default();
    }
    let (changes, rejected) = record.recent_major_changes();
    problems.extend(rejected);
    changes
}

/// Say why a section sharing a spent reply budget returned no text, since an empty text
/// alone reads as a section with none.
fn no_room(
    label: &Section<DrugLabelText>,
    source: biomcp_types::Source,
) -> Result<Option<biodata::Text>, RequestError> {
    match label {
        Section::Data { data, .. } if data.fragments.is_empty() && data.remaining.is_some() => {
            "No text: earlier sections in this reply used the label budget; follow next to read this section."
                .parse()
                .map(Some)
                .map_err(|_| biomcp_fetch::bad_reply(source, Some(200)))
        }
        _ => Ok(None),
    }
}

/// Name the openFDA field read when the caller asked by the printed label's name for it, or by
/// the words its name begins with, so the reply says which field the text came from.
fn printed_name(
    asked: &str,
    heading: &str,
    source: biomcp_types::Source,
) -> Result<Option<biodata::Text>, RequestError> {
    if asked == heading {
        return Ok(None);
    }
    let named = if heading.starts_with(asked) {
        "begins one section name"
    } else {
        "is the printed label's name for this section"
    };
    let message = if source == biomcp_types::Source::Dailymed {
        format!("{asked} {named}; this reply reads {heading}")
    } else {
        format!("{asked} {named}; this reply reads openFDA's {heading} field")
    };
    message
        .parse()
        .map(Some)
        .map_err(|_| biomcp_fetch::bad_reply(source, Some(200)))
}

/// A bare label read: list the section names and say how to read one.
fn section_names(
    query: &DrugGet,
    record: &source::Record,
    recent_major_changes: Box<[biodata::Text]>,
) -> Result<biomcp_types::ReplyData, RequestError> {
    let label_source = record.source();
    Ok(DrugLabel {
        identity: record.label_header()?,
        boxed_warning_notice: None,
        outline: {
            let mut converted = biodata::DrugLabelOutline::default();
            converted.recent_major_changes = recent_major_changes;
            converted.sections = headings(record)?;
            converted
        },
        label: Section::Empty {
            source: label_source,
            record: None,
        },
        hint: Some(
            "pass sections as label_section (--label-section on the command line), several separated by commas, to read their text"
                .parse()
                .map_err(|_| biomcp_fetch::bad_reply(label_source, Some(200)))?,
        ),
    }
    .with_query(query.clone()))
}

/// A heading this label does not carry: say so, naming the label, and list the headings it
/// has, since an empty section alone reads as a heading with no text and an agent must be
/// able to quote which label lacks it. A word that only begins the heading names the heading it
/// was read as: a label without `patient_medication_information` may still inform patients.
fn absent_heading(
    query: &DrugGet,
    record: &source::Record,
    asked: &str,
    heading: &str,
    recent_major_changes: Box<[biodata::Text]>,
) -> Result<biomcp_types::ReplyData, RequestError> {
    let absent = if asked != heading && heading.starts_with(asked) {
        format!("{heading} section, the one section name {asked} begins")
    } else {
        format!("{asked} section")
    };
    let hint = format!(
        "{} has no {absent}; sections lists the sections it has, and label_section (--label-section on the command line) reads one",
        label_name(&record.label_header()?)
    );
    no_section(query, record, hint, recent_major_changes)
}

/// A reply without section text: say why and list the headings the label has.
fn no_section(
    query: &DrugGet,
    record: &source::Record,
    hint: String,
    recent_major_changes: Box<[biodata::Text]>,
) -> Result<biomcp_types::ReplyData, RequestError> {
    let label_source = record.source();
    Ok(DrugLabel {
        identity: record.label_header()?,
        boxed_warning_notice: None,
        outline: {
            let mut converted = biodata::DrugLabelOutline::default();
            converted.recent_major_changes = recent_major_changes;
            converted.sections = headings(record)?;
            converted
        },
        label: Section::Empty {
            source: label_source,
            record: None,
        },
        hint: Some(
            hint.parse()
                .map_err(|_| biomcp_fetch::bad_reply(label_source, Some(200)))?,
        ),
    }
    .with_query(query.clone()))
}

/// The label as an agent can cite it: brand (or generic) name, SPL set ID and version.
fn label_name(identity: &biomcp_types::DrugHeader) -> String {
    let set = identity.id.to_string();
    let version = identity
        .version
        .as_ref()
        .map(|v| format!(", version {v}"))
        .unwrap_or_default();
    match identity.name.as_ref().map(|n| n.to_string()) {
        Some(name) if name != set => format!("{name}'s label (set {set}{version})"),
        _ => format!("The label (set {set}{version})"),
    }
}

fn headings(record: &source::Record) -> Result<Box<[biodata::Text]>, RequestError> {
    let label_source = record.source();
    source::HEADINGS
        .iter()
        .filter(|h| record.has_heading(h))
        .map(|h| h.parse())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| biomcp_fetch::bad_reply(label_source, Some(200)))
        .map(Into::into)
}
