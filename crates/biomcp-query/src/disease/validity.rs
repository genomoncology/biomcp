//! Page independent ClinGen and GenCC disease validity assertions.
use super::page::{empty, page_info, run, slice};
use super::validity_classification;
use crate::{Action, Bundle, Ctx, Outcome, status};
use biodata::Text;
use biomcp_adapters::{CurationLookup, CurationMatches, clingen, gencc, ols, received_date};
use biomcp_fetch::{Deadline, Leg, RequestError, SourceSpec};
use biomcp_types::{
    DiseaseCard, DiseaseCuration, DiseaseCurationCoverage, DiseaseGet, DiseaseId, DiseaseValidity,
    NumericDiseaseId, Reason, ReplyBody, Request, Source, SourceNotice, SourceOutcome, SourceState,
    SourceStatus, StepKind,
};

struct Publisher {
    bundle: Bundle,
    spec: &'static SourceSpec,
    read: fn(&Leg<'_>, CurationLookup<'_>) -> Result<CurationMatches, RequestError>,
}
type ReadResult = (Bundle, SourceOutcome, Result<CurationMatches, RequestError>);

// Leave time to read the curation exports even when the identity service stalls.
const IDENTITY_BUDGET_DIVISOR: u32 = 3;

static PUBLISHERS: [Publisher; 2] = [
    Publisher {
        bundle: Bundle::CLIN_GEN,
        spec: &clingen::SPEC,
        read: clingen::by_disease,
    },
    Publisher {
        bundle: Bundle::GENCC,
        spec: &gencc::SPEC,
        read: gencc::by_disease,
    },
];

pub(super) fn get(cx: &Ctx<'_>, query: &DiseaseGet, selected: &[Source]) -> Outcome {
    let listed = query
        .classification()
        .map(|label| validity_classification::listed(label, selected));
    let query = &match listed {
        Some(Err(error)) => return empty(biomcp_types::ReplyData::Usage(error)),
        Some(Ok(label)) => query.with_classification(label),
        None => query.clone(),
    };
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    let mut out = empty(body(query, Vec::new(), Vec::new()));
    let resolved = resolve(cx, query, selected, deadline, &mut out);
    if resolved
        .as_ref()
        .is_some_and(|card| super::obsolete::card(&mut out, query, card, Source::MyDisease))
    {
        command.finish(deadline.remaining());
        return out;
    }
    let resolved = resolved.map(|card| DiseaseId::Concept(card.returned_id));
    // A checked MONDO mapping takes precedence so that both identifiers page the same rows.
    let exact = resolved.as_ref().unwrap_or_else(|| query.id());
    let (expanded, hierarchy_issue) = if query.source_title_prefix().is_none()
        && selected.iter().any(|source| !cx.fetch.disabled(*source))
    {
        descendants(cx, query, exact, deadline, &mut out)
    } else {
        (None, None)
    };
    let lookup = match (query.source_title_prefix(), expanded.as_ref()) {
        (Some(prefix), _) => CurationLookup::TitlePrefix(prefix),
        (None, Some(scope)) => CurationLookup::Expanded {
            exact,
            root: &scope.root,
            descendants: &scope.ids,
        },
        (None, None) => CurationLookup::Exact(exact),
    };
    read(
        cx,
        query,
        selected,
        lookup,
        hierarchy_issue,
        deadline,
        &mut out,
    );
    command.finish(deadline.remaining());
    out
}

fn read(
    cx: &Ctx<'_>,
    query: &DiseaseGet,
    selected: &[Source],
    lookup: CurationLookup<'_>,
    hierarchy_issue: Option<String>,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) {
    let jobs = PUBLISHERS
        .iter()
        .filter(|publisher| selected.contains(&publisher.bundle.source()))
        .map(|publisher| {
            Box::new(move || publisher.fetch(cx, lookup, deadline))
                as Box<dyn FnOnce() -> ReadResult + Send>
        })
        .collect();

    let mut rows = Vec::new();
    let mut coverage = Vec::new();
    for (bundle, mut source, result) in crate::fan_out::run(jobs) {
        match result {
            Ok(result) => {
                let labels = result.rows.value.iter().filter_map(classification_of);
                let unlisted = unlisted_notice(source.source, labels.map(Text::as_str));
                let matched = result.rows.value.len() as u64;
                let before = rows.len();
                rows.extend(
                    result
                        .rows
                        .value
                        .into_iter()
                        .filter(|row| matches(query, row)),
                );
                source
                    .notices
                    .push(scope_notice(lookup, rows.iter().skip(before)));
                if coverage.is_empty() {
                    source.notices.push(order_notice(selected));
                }
                source.notices.extend(unlisted);
                source.count = Some((rows.len() - before) as u64);
                out.include_refusals(result.rows.refusals);
                out.problems.extend(result.rows.problems);
                coverage.push(DiseaseCurationCoverage {
                    source: source.source,
                    export_rows: result.snapshot.rows,
                    matched,
                    retrieved: received_date(result.snapshot.retrieved_at),
                });
                if !result.snapshot.fresh {
                    refresh(out, bundle);
                }
            }
            Err(error) => {
                out.local = out.local.or(status::local(error));
                if crate::next::wants_sync(&source) {
                    refresh(out, bundle);
                }
            }
        }
        if let Some(issue) = &hierarchy_issue {
            source.guide(issue.clone());
        }
        out.sources.push(source);
    }
    let (items, total) = slice(rows, query);
    count_returned(&mut out.sources, &items);
    let returned = items.len() as u32;
    out.page = Some(page_info(query.section_offset(), returned, total));
    out.next
        .extend(next_page(cx, query, selected, returned, total));
    out.body = body(query, items, coverage);
    status::search_for(out, selected);
}

/// Reads the MONDO descendant set. When it cannot be used, the read falls back to exact matches and
/// returns the reason, which each publisher's notices carry.
fn descendants(
    cx: &Ctx<'_>,
    query: &DiseaseGet,
    exact: &DiseaseId,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> (Option<ols::Descendants>, Option<String>) {
    let hierarchy_deadline = deadline.child(deadline.remaining() / IDENTITY_BUDGET_DIVISOR);
    let leg = cx.fetch.leg(&ols::SPEC, hierarchy_deadline).fresh(cx.fresh);
    let found = match ols::descendants(&leg, exact) {
        Ok(ols::DescendantLookup::Checked(found)) if found.total == 0 => return (None, None),
        Ok(ols::DescendantLookup::Checked(found)) => found,
        Ok(ols::DescendantLookup::Ambiguous(candidates)) => {
            for id in candidates {
                if let Some(query) = crate::next::checked(
                    query.with_replacement_id(id),
                    Source::Ols,
                    &mut out.problems,
                ) {
                    out.next.push(crate::next::Step::new(
                        StepKind::Disambiguate,
                        &[Source::Ols],
                        run(Request::GetDisease(query)),
                    ));
                }
            }
            return unchecked(out, "Several MONDO terms match this disease name. Choose a MONDO ID to check its descendants.".into());
        }
        Ok(ols::DescendantLookup::NoMondo) => {
            return unchecked(
                out,
                "No unambiguous MONDO term could be resolved. Descendants were not checked.".into(),
            );
        }
        Err(error) => {
            let reason = status::reason(error).map(|reason| format!(" ({reason})"));
            return unchecked(
                out,
                format!(
                    "OLS could not check MONDO descendants{}.",
                    reason.unwrap_or_default()
                ),
            );
        }
    };
    let source = status::source(Source::Ols, leg.finish(), None);
    out.dropped |= source.state != SourceState::Ok;
    out.sources.push(source);
    if found.ids.is_empty() {
        let issue = format!(
            "{} has {} MONDO descendants, more than the {} one read expands. Query a narrower MONDO term for their curations.",
            found.root,
            found.total,
            ols::MAX_DESCENDANTS
        );
        return unchecked(out, issue);
    }
    (Some(found), None)
}

fn unchecked(out: &mut Outcome, issue: String) -> (Option<ols::Descendants>, Option<String>) {
    out.dropped = true;
    (None, Some(issue))
}

fn scope_notice<'a>(
    lookup: CurationLookup<'_>,
    rows: impl Iterator<Item = &'a DiseaseCuration>,
) -> SourceNotice {
    let CurationLookup::Expanded { root, .. } = lookup else {
        return guidance(match lookup {
            CurationLookup::TitlePrefix(_) => {
                "Title-prefix matches can include descendant diseases. No ontology expansion was applied."
            }
            _ => "Coverage excludes curations for descendant diseases.",
        }.into());
    };
    let count = rows
        .filter(|row| {
            let id = match row {
                DiseaseCuration::ClinGen { assertion, .. } => Some(assertion.mondo_id.as_str()),
                DiseaseCuration::Gencc { assertion, .. } => {
                    assertion.disease_id.as_ref().map(Text::as_str)
                }
            };
            id.is_some_and(|id| lookup.is_descendant(id))
        })
        .count();
    guidance(format!(
        "Matching curations on MONDO descendants of {root} total {count}."
    ))
}

fn count_returned(sources: &mut [SourceOutcome], items: &[DiseaseCuration]) {
    for source in sources {
        if source.count.is_some() {
            source.retrieved_count = Some(
                items
                    .iter()
                    .filter(|row| source.source == source_of(row))
                    .count() as u32,
            );
        }
    }
}

fn next_page(
    cx: &Ctx<'_>,
    query: &DiseaseGet,
    selected: &[Source],
    returned: u32,
    total: u64,
) -> Option<crate::next::Step> {
    let offset = query.section_offset().saturating_add(returned);
    if returned == 0 || u64::from(offset) >= total {
        return None;
    }
    let available: Vec<_> = selected
        .iter()
        .copied()
        .filter(|source| !cx.fetch.disabled(*source))
        .collect();
    Some(crate::next::Step::new(
        StepKind::Page,
        &available,
        run(Request::GetDisease(query.at_section_offset(offset))),
    ))
}

fn resolve(
    cx: &Ctx<'_>,
    query: &DiseaseGet,
    selected: &[Source],
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Option<DiseaseCard> {
    let DiseaseId::Concept(id) = query.id() else {
        return None;
    };
    let alias = gencc::has_submitted_disease_namespace(id.as_str());
    let mondo = matches!(
        NumericDiseaseId::parse(id.as_str()),
        Some(NumericDiseaseId::Mondo(_))
    );
    if !(mondo || alias) || selected.iter().all(|source| cx.fetch.disabled(*source)) {
        return None;
    }
    let identity_deadline = deadline.child(deadline.remaining() / IDENTITY_BUDGET_DIVISOR);
    let resolved = super::mydisease::mondo(cx, query, id, identity_deadline, out);
    let source = out.sources.last_mut()?;
    if source.reason == Some(Reason::NotFound) {
        source.set_status(SourceStatus::Ok);
    }
    if resolved.is_none() {
        let message = if alias {
            format!(
                "No MONDO mapping was available for {id}. Coverage is limited to the requested identifier."
            )
        } else if source.state != SourceState::Ok {
            format!("MyDisease could not check whether MONDO marks {id} obsolete.")
        } else {
            format!("MyDisease has no MONDO record for {id}.")
        };
        source.notices.push(guidance(message));
    }
    out.dropped |= source.state != SourceState::Ok;
    resolved
}

fn guidance(message: String) -> SourceNotice {
    SourceNotice::RequestGuidance {
        data_date: None,
        message: message.into(),
        retry_after_seconds: None,
    }
}

fn order_notice(selected: &[Source]) -> SourceNotice {
    let message = if selected.len() > 1 {
        "Rows are ordered by publisher, ClinGen first and then GenCC, in each publisher's export order."
    } else {
        "Rows follow the publisher's export order."
    };
    guidance(message.into())
}

fn unlisted_notice<'a>(
    source: Source,
    labels: impl Iterator<Item = &'a str>,
) -> Option<SourceNotice> {
    let mut unlisted: Vec<&str> = labels
        .filter(|label| !validity_classification::is_listed(source, label))
        .collect();
    unlisted.sort_unstable();
    unlisted.dedup();
    (!unlisted.is_empty()).then(|| {
        guidance(format!(
            "The export uses classification labels that --classification does not accept yet: {}. These rows are returned when --classification is not given.",
            unlisted.join(", ")
        ))
    })
}

impl Publisher {
    fn fetch(
        &self,
        cx: &Ctx<'_>,
        lookup: CurationLookup<'_>,
        deadline: Deadline<'_>,
    ) -> ReadResult {
        let leg = cx.fetch.leg(self.spec, deadline).fresh(cx.fresh);
        let result = (self.read)(&leg, lookup);
        let source = status::source(
            self.bundle.source(),
            leg.finish(),
            result.as_ref().err().copied(),
        );
        (self.bundle, source, result)
    }
}

fn refresh(out: &mut Outcome, bundle: Bundle) {
    out.next.push(crate::next::Step::new(
        StepKind::Sync,
        &[bundle.source()],
        Action::Sync { bundle },
    ));
}

fn matches(query: &DiseaseGet, row: &DiseaseCuration) -> bool {
    let submitter = match row {
        DiseaseCuration::ClinGen { assertion: row, .. } => row.expert_panel.as_ref(),
        DiseaseCuration::Gencc { assertion: row, .. } => row.submitter.as_ref(),
    };
    same(query.classification(), classification_of(row)) && same(query.submitter(), submitter)
}

fn classification_of(row: &DiseaseCuration) -> Option<&Text> {
    match row {
        DiseaseCuration::ClinGen { assertion: row, .. } => row.classification.as_ref(),
        DiseaseCuration::Gencc { assertion: row, .. } => row.classification.as_ref(),
    }
}

fn same(requested: Option<&Text>, stated: Option<&Text>) -> bool {
    requested.is_none_or(|requested| {
        stated.is_some_and(|stated| requested.as_str().eq_ignore_ascii_case(stated.as_str()))
    })
}

fn source_of(row: &DiseaseCuration) -> Source {
    match row {
        DiseaseCuration::ClinGen { .. } => Source::ClinGen,
        DiseaseCuration::Gencc { .. } => Source::Gencc,
    }
}

fn body(
    query: &DiseaseGet,
    items: Vec<DiseaseCuration>,
    coverage: Vec<DiseaseCurationCoverage>,
) -> biomcp_types::ReplyData {
    DiseaseValidity {
        items: items.into(),
        coverage: coverage.into(),
    }
    .with_query(query.clone())
}
