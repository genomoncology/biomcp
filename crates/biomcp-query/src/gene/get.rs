use super::{next, resolve, sections};
use crate::{Ctx, Outcome, status};
use biodata::{Gene, HgncId, Text};
use biomcp_adapters::{clinvar::GENE_COUNTS, hgnc, mygene};
use biomcp_fetch::Deadline;
use biomcp_types::ReplyBody;
use biomcp_types::{
    GeneCards, GeneGet, GeneItem, Incomplete, Problem, ProblemCode, Source, SourceNotice,
    SourceState, Status,
};
use biomcp_types::{GeneIdentity, GeneResolution};

pub(crate) fn get(cx: &Ctx<'_>, query: &GeneGet) -> Outcome {
    // ClinVar gene counts declare a longer budget than the default; other legs keep their caps.
    let requested = sections::requested(query);
    let budget = if requested.contains(&biomcp_types::GeneSection::ClinVar) {
        cx.fetch.source_budget(&GENE_COUNTS, cx.budget)
    } else {
        cx.budget
    };
    // HGNC, then the sections side by side, all on one command clock (1038).
    let command = cx.fetch.command_deadline(budget);
    let deadline = command.deadline();
    let leg = cx.fetch.leg(&hgnc::SPEC, deadline).fresh(cx.fresh);
    let mut problems = Vec::new();
    let mut hgnc_error = None;
    let mut local = None;
    let (mut items, synonyms) = resolve_items(
        cx,
        (&leg, deadline),
        query,
        &mut problems,
        (&mut hgnc_error, &mut local),
    );
    let genes = sections::prepare(query, &mut items);
    let mappings = if requested.contains(&biomcp_types::GeneSection::Pathways) {
        sections::pathway_mappings(&leg, &genes, &mut hgnc_error, &mut local)
    } else {
        Vec::new()
    };
    let mut hgnc = status::source(Source::Hgnc, leg.finish(), hgnc_error);
    let (synonym_row, also_ids, unsettled) = synonyms.finish(&mut hgnc);
    let help = next::absence(query, &items, &mut hgnc, &mut problems);
    mark_stale_identity(hgnc.state, &mut items);
    let mut sources = vec![hgnc];
    sources.extend(synonym_row);
    let mut jobs = sections::jobs(cx, deadline, query, &genes, &mappings);
    if !query.section_only()
        && let Some(job) = mygene_job(cx, deadline, &genes)
    {
        jobs.insert(0, job);
    }
    let mut incomplete = left_open(&items, unsettled);
    for job in crate::fan_out::run(jobs) {
        match job {
            Job::MyGene(batches, report) => incomplete.extend(mygene_join(
                &mut items,
                batches,
                report,
                &mut sources,
                &mut problems,
                &mut local,
            )),
            Job::Section(result) => {
                sections::join(&mut items, &result);
                sources.push(result.source);
                status::append(&mut problems, result.problems);
                local = local.or(result.local);
            }
        }
    }
    sections::offer_oncokb(query, &mut items, &sources);
    let state = status::status(items.iter().map(|item| item.status));
    let mut next = next::get(query, &items, &sources, &also_ids, &mut problems);
    next::insert_absence_help(&mut next, help, state);
    if query.section_only() {
        retain_identities(&mut items);
    }
    let mut out = crate::status::finish(
        [state],
        crate::status::Parts {
            dropped: false,
            next,
            body: (GeneCards {
                items: items.into(),
            })
            .with_query(query.clone()),
            page: None,
            sources,
            problems,
            local,
        },
    );
    out.incomplete = incomplete;
    out
}

/// Where a typed approved symbol is also another gene's HGNC alias or previous symbol, as TTF1
/// is NKX2-1's, the answer stays the symbol's gene by HGNC's rules; the notes say so and the
/// other genes are offered (1430).
fn also(
    leg: &biomcp_fetch::Leg<'_>,
    items: &[GeneItem],
    notes: &mut Vec<String>,
    error: &mut Option<biomcp_fetch::RequestError>,
) -> Vec<HgncId> {
    let mut ids = Vec::new();
    for item in items {
        let (biomcp_types::GeneInput::Text(text), Some(GeneResolution::Resolved { gene, r#match })) =
            (&item.input, &item.answer)
        else {
            continue;
        };
        if r#match.kind != biodata::MatchKind::Symbol
            || !text.as_str().eq_ignore_ascii_case(gene.symbol.as_str())
        {
            continue;
        }
        match super::also_named(leg, gene) {
            Ok(others) => {
                notes.extend(super::also_note(gene, &others, true));
                ids.extend(others.iter().map(|(other, _)| other.hgnc_id));
            }
            Err(failure) => *error = Some(failure),
        }
    }
    ids
}

/// Where an item names several genes, its answer is what is left open (1421), unless a name that
/// UniProt left `unsettled` already says so.
fn left_open(items: &[GeneItem], mut unsettled: Vec<Incomplete>) -> Vec<Incomplete> {
    for (at, item) in items.iter().enumerate() {
        let at = answer_at(at);
        if matches!(item.answer, Some(GeneResolution::Ambiguous { .. }))
            && !unsettled.iter().any(|gap| gap.at == at)
        {
            unsettled.push(Incomplete {
                at,
                source: Source::Hgnc,
                reason: None,
                code: None,
            });
        }
    }
    unsettled
}
fn answer_at(item: usize) -> Text {
    Text::new(&format!("/result/items/{item}/answer"))
        .unwrap_or_else(|_| biodata::text!("/result/items"))
}
fn mark_stale_identity(state: SourceState, items: &mut [GeneItem]) {
    if state == SourceState::Stale {
        for item in items
            .iter_mut()
            .filter(|item| item.status == Status::Complete)
        {
            item.status = status::item_status(true, false, true);
        }
    }
}

fn mygene_job<'a>(
    cx: &'a Ctx<'a>,
    deadline: Deadline<'a>,
    genes: &[(HgncId, Gene)],
) -> Option<SourceJob<'a>> {
    let ids: Vec<_> = genes
        .iter()
        .filter_map(|(_, gene)| gene.entrez_id)
        .collect();
    if ids.is_empty() {
        return None;
    }
    Some(Box::new(move || {
        let leg = cx.fetch.leg(&mygene::SPEC, deadline).fresh(cx.fresh);
        let batches = mygene::genes(&leg, &ids);
        Job::MyGene(batches, leg.finish())
    }))
}

fn retain_identities(items: &mut [GeneItem]) {
    for item in items {
        if let Some(GeneResolution::Resolved { gene, r#match }) = &item.answer {
            item.answer = Some(GeneResolution::ResolvedIdentity {
                gene: GeneIdentity {
                    hgnc_id: gene.hgnc_id,
                    symbol: gene.symbol.clone(),
                },
                r#match: r#match.clone(),
            });
        }
    }
}
fn join(
    item: &mut GeneItem,
    extras: &[biomcp_adapters::Mapped<mygene::GeneExtras>],
    ids: &[biodata::NcbiGeneId],
    problems: &mut Vec<Problem>,
    notices: &mut Vec<String>,
) {
    let Some(GeneResolution::Resolved { gene, .. }) = &mut item.answer else {
        return;
    };
    let Some(id) = gene.entrez_id.filter(|id| ids.contains(id)) else {
        return;
    };
    let matching = extras.iter().find(|extra| extra.value.query_id == id);
    if let Some(extra) = matching {
        status::append(problems, extra.problems.clone());
    }
    if let Some(extra) = matching
        .filter(|extra| extra.value.hgnc_id == Some(gene.hgnc_id) && extra.value.entrez_id == id)
    {
        gene.summary = extra.value.summary.clone();
        let filtered =
            super::spans::filter(&gene.symbol, gene.location.as_ref(), &extra.value.spans);
        gene.spans = filtered.spans;
        for notice in filtered.notices {
            if !notices.contains(&notice) {
                notices.push(notice);
            }
        }
        if extra.refusals == biomcp_adapters::Refusal::Refused {
            item.status = crate::status::item_status(true, false, true);
        }
    } else {
        item.status = crate::status::item_status(true, false, true);
        status::append(
            problems,
            [Problem {
                source: Source::MyGene,
                record: Text::new(&id.to_string()).ok(),
                field: "hgnc_id".into(),
                code: ProblemCode::ValueUnknown,
            }],
        );
    }
}

/// Each input read by HGNC, then by UniProt's gene-name synonyms when HGNC lists nothing.
fn resolve_items<'a>(
    cx: &Ctx<'a>,
    (leg, deadline): (&biomcp_fetch::Leg<'_>, Deadline<'a>),
    query: &GeneGet,
    problems: &mut Vec<Problem>,
    (hgnc_error, local): (
        &mut Option<biomcp_fetch::RequestError>,
        &mut Option<biomcp_fetch::RequestError>,
    ),
) -> (Vec<GeneItem>, Synonyms<'a>) {
    let mut synonyms = Synonyms::new(cx, deadline);
    let items: Vec<_> = query
        .input()
        .iter()
        .enumerate()
        .map(|(at, input)| {
            let mut item = resolve_item(leg, input, problems, hgnc_error, local);
            let gap = synonyms.resolve(
                leg,
                &mut item,
                (hgnc_error, &mut *problems),
                super::NameUse::Gene,
            );
            if let Some((source, reason)) = gap {
                synonyms.unsettled.push(Incomplete {
                    at: answer_at(at),
                    source,
                    reason,
                    code: None,
                });
            }
            item
        })
        .collect();
    synonyms.also = also(leg, &items, &mut synonyms.notes, hgnc_error);
    (items, synonyms)
}

/// UniProt's human gene-name synonyms, read only for a name HGNC does not list (1421).
struct Synonyms<'a> {
    leg: biomcp_fetch::Leg<'a>,
    used: bool,
    error: Option<biomcp_fetch::RequestError>,
    notes: Vec<String>,
    /// What UniProt's names did not settle, for its own row.
    gaps: Vec<String>,
    /// The answers those gaps leave open.
    unsettled: Vec<Incomplete>,
    /// Other genes a typed symbol is also an alias or previous symbol of, to offer (1430).
    also: Vec<HgncId>,
}

impl<'a> Synonyms<'a> {
    fn new(cx: &Ctx<'a>, deadline: Deadline<'a>) -> Self {
        Self {
            leg: cx
                .fetch
                .leg(&biomcp_adapters::uniprot::SPEC, deadline)
                .fresh(cx.fresh),
            used: false,
            error: None,
            notes: Vec::new(),
            gaps: Vec::new(),
            unsettled: Vec::new(),
            also: Vec::new(),
        }
    }

    /// A lookup that did not settle the name leaves the item `partial`, never `absent` (1421
    /// review), and says what is missing. Only a settled name opens its one gene; any other
    /// offers its genes as candidates (1675).
    fn resolve(
        &mut self,
        hgnc_leg: &biomcp_fetch::Leg<'_>,
        item: &mut GeneItem,
        (hgnc_error, problems): (&mut Option<biomcp_fetch::RequestError>, &mut Vec<Problem>),
        usage: super::NameUse,
    ) -> Option<super::Gap> {
        if item.status == Status::Partial
            && matches!(item.answer, Some(GeneResolution::NotFound {}))
        {
            self.notes.push(format!(
                "An HGNC row for {} could not be read, so no gene is chosen.",
                item.input
            ));
            return Some((Source::Hgnc, Some(biomcp_types::Reason::BadReply)));
        }
        let (biomcp_types::GeneInput::Text(text), Some(GeneResolution::NotFound {})) =
            (&item.input, &item.answer)
        else {
            return None;
        };
        let found = super::fallback(hgnc_leg, &self.leg, text.as_str(), usage);
        let gap = found.gap();
        self.used |= gap.is_some() || !self.leg.disabled_source(Source::UniProt);
        match found.error {
            Some((Source::UniProt, error)) => self.error = Some(error),
            Some((_, error)) => *hgnc_error = Some(error),
            None => {}
        }
        status::append(problems, found.problems);
        self.notes.extend(found.note);
        self.notes.extend(found.unchecked);
        self.gaps.extend(found.unsettled);
        let answer = match found.genes.as_slice() {
            [] => None,
            [(gene, matched)] if !found.open => Some(GeneResolution::Resolved {
                gene: Box::new(gene.clone()),
                r#match: matched.clone(),
            }),
            genes => Some(GeneResolution::Ambiguous {
                candidates: genes
                    .iter()
                    .map(|(gene, matched)| biomcp_types::GeneHeader {
                        gene: gene.into(),
                        r#match: Some(matched.clone()),
                    })
                    .collect(),
            }),
        };
        if answer.is_some() || gap.is_some() {
            let several = matches!(answer, Some(GeneResolution::Ambiguous { .. }));
            item.status = status::item_status(true, false, several || gap.is_some());
        }
        if answer.is_some() {
            item.answer = answer;
        }
        gap
    }

    /// Put the notes on the HGNC row; return UniProt's row when its synonyms were asked for, the
    /// other genes to offer and the answers left open.
    fn finish(
        self,
        hgnc: &mut biomcp_types::SourceOutcome,
    ) -> (
        Option<biomcp_types::SourceOutcome>,
        Vec<HgncId>,
        Vec<Incomplete>,
    ) {
        for note in self.notes {
            hgnc.guide(note);
        }
        let report = self.leg.finish();
        let row = self.used.then(|| {
            let mut row = status::source(Source::UniProt, report, self.error);
            for gap in self.gaps {
                row.guide(gap);
            }
            row
        });
        (row, self.also, self.unsettled)
    }
}

/// Article and trial filters require a checked identity. They accept exact synonyms
/// but never retry a different spelling or search an unchecked name.
pub(crate) fn search_identity<'a>(
    cx: &Ctx<'a>,
    input: &biomcp_types::GeneInput,
    deadline: &mut Deadline<'a>,
    out: &mut Outcome,
) -> Result<Option<GeneResolution>, biomcp_fetch::RequestError> {
    let leg = cx.fetch.leg(&hgnc::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let mut error = None;
    let mut item = resolve_item(&leg, input, &mut out.problems, &mut error, &mut out.local);
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let mut synonyms = Synonyms::new(cx, *deadline);
    let initial_error = error;
    let started = synonyms.leg.remaining();
    let gap = synonyms.resolve(
        &leg,
        &mut item,
        (&mut error, &mut out.problems),
        super::NameUse::ExactOnly,
    );
    *deadline = deadline.after_stage(started.saturating_sub(synonyms.leg.remaining()));
    let mut hgnc = status::source(Source::Hgnc, leg.finish(), error);
    let failed = synonyms.error.or(error);
    let (row, _, _) = synonyms.finish(&mut hgnc);
    out.sources.push(hgnc);
    let several = row.is_some() && matches!(item.answer, Some(GeneResolution::Ambiguous { .. }));
    if several || gap.is_some() {
        status::item(out, true, false, true);
        let (source, reason) = gap.unwrap_or((Source::UniProt, None));
        status::missing(out, biodata::text!("/query/gene"), source, reason);
    }
    out.sources.extend(row);
    if let Some(error) = initial_error {
        return Err(error);
    }
    if let Some(error) = failed {
        out.local = status::local(error);
    }
    // A name that nothing settled is not a miss; the candidates it has are still offered.
    if gap.is_some() && matches!(item.answer, Some(GeneResolution::NotFound {})) {
        return Ok(None);
    }
    Ok(item.answer)
}

fn resolve_item(
    leg: &biomcp_fetch::Leg<'_>,
    input: &biomcp_types::GeneInput,
    problems: &mut Vec<Problem>,
    error: &mut Option<biomcp_fetch::RequestError>,
    local: &mut Option<biomcp_fetch::RequestError>,
) -> GeneItem {
    let (answer, state) = match resolve(leg, input) {
        Ok(mapped) => {
            status::append(problems, mapped.problems);
            let refused = mapped.refusals == biomcp_adapters::Refusal::Refused;
            let state = if matches!(mapped.value, GeneResolution::NotFound {}) {
                // A row HGNC sent that could not be read may be the gene: no miss (1675).
                crate::status::item_status(refused, false, refused)
            } else if matches!(mapped.value, GeneResolution::Ambiguous { .. }) {
                // Several genes answer the name: candidates, not one settled gene (1421).
                crate::status::item_status(true, false, true)
            } else {
                crate::status::item_status(true, false, refused)
            };
            (Some(mapped.value), state)
        }
        Err(failure) => {
            *error = Some(failure);
            *local = local.or(status::local(failure));
            (None, crate::status::item_status(false, true, false))
        }
    };
    GeneItem {
        oncokb: None,
        input: input.clone(),
        status: state,
        answer,
        sections: None,
        more: Box::default(),
    }
}

pub(super) type SourceJob<'a> = Box<dyn FnOnce() -> Job + Send + 'a>;

pub(super) enum Job {
    MyGene(Vec<mygene::GeneBatch>, biomcp_fetch::LegReport),
    Section(sections::SectionResult),
}
fn mygene_join(
    items: &mut [GeneItem],
    batches: Vec<mygene::GeneBatch>,
    report: biomcp_fetch::LegReport,
    sources: &mut Vec<biomcp_types::SourceOutcome>,
    problems: &mut Vec<Problem>,
    local: &mut Option<biomcp_fetch::RequestError>,
) -> Vec<Incomplete> {
    let mut error = None;
    let mut missing = Vec::new();
    let mut notices = Vec::new();
    for batch in batches {
        status::append(problems, batch.problems);
        match batch.result {
            Ok(extras) => {
                for item in &mut *items {
                    join(item, &extras, &batch.ids, problems, &mut notices);
                }
            }
            Err(failure) => {
                error = Some(failure);
                *local = local.or(status::local(failure));
                for item in &mut *items {
                    if matches!(&item.answer, Some(GeneResolution::Resolved { gene, .. }) if gene.entrez_id.is_some_and(|id| batch.ids.contains(&id)))
                    {
                        item.status = crate::status::item_status(true, false, true);
                    }
                }
                missing.push((batch.ids, status::reason(failure)));
            }
        }
    }
    let mut source = status::source(Source::MyGene, report, error);
    for notice in notices {
        source.guide(notice);
    }
    if source.state == SourceState::Stale {
        for item in items {
            if matches!(&item.answer, Some(GeneResolution::Resolved { gene, .. }) if gene.entrez_id.is_some())
            {
                item.status = crate::status::item_status(true, false, true);
            }
        }
    }
    let mut incomplete = Vec::new();
    for (ids, reason) in missing {
        let at = Text::new(&format!(
            "/sources/{}/notices/{}",
            sources.len(),
            source.notices.len()
        ))
        .unwrap_or_else(|_| biodata::text!("/sources"));
        let ids = ids
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        source.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: format!(
                "MyGene did not supply gene summaries or genomic spans for NCBI Gene IDs {ids}."
            )
            .into(),
            retry_after_seconds: None,
        });
        incomplete.push(Incomplete {
            at,
            source: Source::MyGene,
            reason,
            code: None,
        });
    }
    sources.push(source);
    incomplete
}
