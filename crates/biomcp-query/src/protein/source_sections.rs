//! Independent source sections reuse their public bounded page handlers.
mod chembl;
use super::{
    sections::wants,
    source_relations::{self, Selection},
};
use crate::{Ctx, Outcome, status};
use biomcp_adapters::{interpro, string_db};
use biomcp_fetch::{Deadline, SourceError};
use biomcp_types::{
    ProteinCardItem, ProteinDomainsQuery, ProteinGet, ProteinRelationQuery, ProteinSection, Reason,
    ReplyData, Section, Source, Status,
};
pub(super) fn supplement(
    cx: &Ctx<'_>,
    q: &ProteinGet,
    items: &mut [ProteinCardItem],
    out: &mut Outcome,
    deadline: Deadline<'_>,
) {
    for item in items.iter_mut() {
        item.more = item
            .more
            .iter()
            .copied()
            .filter(|s| match s {
                ProteinSection::Domains
                | ProteinSection::Complexes
                | ProteinSection::Interactions
                | ProteinSection::Chembl => {
                    s.source().is_none_or(|source| !cx.fetch.disabled(source))
                }
                _ => true,
            })
            .collect();
        let Some(header) = &item.header else {
            continue;
        };
        let id = header.protein.accession.clone();
        let mut selections = Vec::new();
        if wants(q, ProteinSection::Domains)
            && let Ok(query) = ProteinDomainsQuery::new(id.clone(), q.section_limit())
        {
            selections.push(Selection::Domains(query));
        }
        if wants(q, ProteinSection::Complexes)
            && let Ok(query) = ProteinRelationQuery::new(id, q.section_limit())
        {
            selections.push(Selection::Complexes(query));
        }
        for selection in selections {
            // Beside other sections InterPro keeps its short limit, so it never holds them up.
            let spec = match selection {
                Selection::Domains(_) if !domains_alone(q) => &interpro::SPEC,
                _ => selection.spec(),
            };
            apply(item, out, page(cx, &selection, spec, deadline));
        }
        if wants(q, ProteinSection::Interactions) {
            interactions(cx, q, item, out, deadline);
        }
    }
    if wants(q, ProteinSection::Chembl) {
        chembl::read(cx, q, items, out, deadline);
    }
}
/// Read STRING's whole partner list once; the card keeps its total and the strongest rows.
fn interactions(
    cx: &Ctx<'_>,
    q: &ProteinGet,
    item: &mut ProteinCardItem,
    out: &mut Outcome,
    deadline: Deadline<'_>,
) {
    let Some(header) = &item.header else {
        return;
    };
    let id = header.protein.accession.clone();
    let leg = cx.fetch.leg(&string_db::SPEC, deadline).fresh(cx.fresh);
    let result = if cx.fetch.disabled(Source::StringDb) {
        Err(SourceError::disabled(Source::StringDb).into())
    } else {
        string_db::partners(&leg, &id)
    };
    let error = result.as_ref().err().copied();
    let mut source = status::source(Source::StringDb, leg.finish(), error);
    if error.is_none() {
        source.guide(format!(
            "BioMCP shows up to {} partners per card. The total counts STRING partners at or above the stated minimum score.",
            ProteinGet::MAX_SECTION_LIMIT
        ));
    }
    out.sources.push(source);
    let section = match result {
        Ok(Some(mut data)) => {
            data.items = data
                .items
                .into_vec()
                .into_iter()
                .take(q.section_limit() as usize)
                .collect();
            Section::Data {
                source: Source::StringDb,
                data,
            }
        }
        Ok(None) => Section::Empty {
            source: Source::StringDb,
            record: biomcp_types::SourceRecord::asked(
                Some("UniProt"),
                biomcp_adapters::chembl::canonical(&id),
            ),
        },
        Err(e) => {
            super::reply_problem(out, Source::StringDb, &id, e);
            let reason = status::reason(e).unwrap_or(biomcp_types::Reason::Unavailable);
            if !matches!(
                reason,
                biomcp_types::Reason::Disabled | biomcp_types::Reason::NoKey
            ) {
                item.status = crate::status::item_status(true, false, true);
            }
            Section::unavailable(Source::StringDb, reason)
        }
    };
    if let Some(sections) = &mut item.sections {
        sections.interactions = Some(section);
    }
}
fn apply(item: &mut ProteinCardItem, out: &mut Outcome, result: Outcome) {
    let reason = reason(&result);
    let result_status = result.status();
    let asked = item.header.as_ref().and_then(|header| {
        biomcp_types::SourceRecord::asked(Some("UniProt"), &header.protein.accession)
    });
    if let Some(sections) = &mut item.sections {
        match result.body {
            ReplyData::ProteinDomains { body: data, .. } => {
                // The card states the note once for all its spans.
                let data = data.map(|mut data| {
                    data.coordinate_note = None;
                    data
                });
                sections.domains = Some(match data {
                    Some(data) if data.items.is_empty() => Section::Empty {
                        source: Source::InterPro,
                        record: asked.clone(),
                    },
                    Some(data) => Section::Data {
                        source: Source::InterPro,
                        data,
                    },
                    None => Section::unavailable(Source::InterPro, reason),
                })
            }
            ReplyData::ProteinComplexes { body: data, .. } => {
                sections.complexes = Some(match data {
                    Some(data) if data.items.is_empty() => Section::Empty {
                        source: Source::ComplexPortal,
                        record: asked.clone(),
                    },
                    Some(data) => Section::Data {
                        source: Source::ComplexPortal,
                        data,
                    },
                    None => Section::unavailable(Source::ComplexPortal, reason),
                })
            }
            _ => {}
        }
    }
    merge(
        item,
        out,
        result.sources,
        result.next,
        result.problems,
        result_status,
    );
}

/// Whether the question is one protein's domains and nothing else, which waits for a slow InterPro.
pub(super) fn domains_alone(q: &ProteinGet) -> bool {
    q.sections() == [ProteinSection::Domains] && q.input().len() == 1
}

/// Offer the command that waits for a slow InterPro where a card's short limit left domains unread.
pub(super) fn domains_next(
    q: &ProteinGet,
    items: &[ProteinCardItem],
    problems: &mut Vec<biomcp_types::Problem>,
) -> Vec<crate::next::Step> {
    if domains_alone(q) {
        return Vec::new();
    }
    items
        .iter()
        .filter(|item| {
            item.sections.as_ref().is_some_and(|sections| {
                matches!(
                    sections.domains,
                    Some(Section::Unavailable {
                        reason: Reason::DeadlineExceeded | Reason::Unavailable,
                        ..
                    })
                )
            })
        })
        .filter_map(|item| {
            let id = item.header.as_ref()?.protein.accession.clone();
            let query = ProteinDomainsQuery::new(id, q.section_limit());
            crate::next::checked(query, Source::InterPro, problems)
        })
        .map(|query| {
            crate::next::Step::run(
                biomcp_types::StepKind::Section,
                &[Source::InterPro],
                biomcp_types::Request::ProteinDomains(query),
                false,
            )
        })
        .collect()
}

fn page(
    cx: &Ctx<'_>,
    selection: &Selection,
    spec: &'static biomcp_fetch::SourceSpec,
    deadline: Deadline<'_>,
) -> Outcome {
    let mut out = super::empty(selection.empty());
    if let Err(e) = source_relations::read(cx, selection, spec, deadline, &mut out) {
        out.local = status::local(e);
    }
    out
}
fn reason(out: &Outcome) -> biomcp_types::Reason {
    out.sources
        .iter()
        .find_map(|s| s.reason)
        .unwrap_or(biomcp_types::Reason::Unavailable)
}
fn merge(
    item: &mut ProteinCardItem,
    out: &mut Outcome,
    sources: Vec<biomcp_types::SourceOutcome>,
    steps: Vec<crate::next::Step>,
    problems: Vec<biomcp_types::Problem>,
    state: Status,
) {
    out.sources.extend(sources);
    out.next.extend(steps);
    out.problems.extend(problems);
    if state != Status::Complete {
        item.status = crate::status::item_status(true, false, true);
    }
}
