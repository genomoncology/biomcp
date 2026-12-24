//! A gene with a variant name in another form, such as CFTR F508del, TP53 R213X, MTHFR C677T or
//! DPYD*2A, resolves only through the names ClinVar itself files for its records. Nothing is
//! translated: one record ClinVar names this way is the answer, several are candidates, and a
//! name ClinVar does not carry is absent with a notice saying so.
use crate::{Ctx, Outcome, next::Step, status};
use biodata::{GeneSymbol, VariantId};
use biomcp_adapters::clinvar::{self, NameMatch};
use biomcp_fetch::Deadline;
use biomcp_types::{
    ReplyData, Request, Source, SourceNotice, Status, StepKind, VariantCard, VariantGet,
    VariantHeader, VariantInput, VariantResolution,
};

/// Read a gene and name in another form through ClinVar's own names, under the gene HGNC names
/// by the one rule every gene-taking command shares (1427): GBA N370S is read as GBA1 N370S, as
/// ClinVar files it, and the reply says so; an alias of several genes, or a failed lookup,
/// leaves the answer `partial`.
pub(super) fn by_gene<'a>(
    cx: &Ctx<'a>,
    query: &VariantGet,
    gene: &GeneSymbol,
    name: &str,
    deadline: &mut Deadline<'a>,
) -> Outcome {
    let mut problems = Vec::new();
    let named = crate::gene::gene_name(cx, gene, deadline, &mut problems);
    let symbol = named.symbol(gene).clone();
    let mut out = get(cx, query, &symbol, name, deadline);
    status::append(&mut out.problems, problems);
    named.settle(&mut out, biodata::text!("/query/input"));
    out
}

/// Read a gene and name in another form through ClinVar's own names.
fn get<'a>(
    cx: &Ctx<'a>,
    query: &VariantGet,
    gene: &GeneSymbol,
    name: &str,
    deadline: &mut Deadline<'a>,
) -> Outcome {
    let leg = cx.fetch.leg(&clinvar::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let result = clinvar::names(&leg, gene, name, query.limit() as usize);
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let error = result.as_ref().err().copied();
    let mut source = status::source(Source::ClinVar, leg.finish(), error);
    let found = match result {
        Ok(found) => found,
        Err(error) => return failed(query, source, error),
    };
    let ids: Vec<_> = found.rows.value.iter().filter_map(variation).collect();
    let settled = found.matched == NameMatch::Named;
    let mut unbuilt = Vec::new();
    if let [id] = ids.as_slice()
        && let Some(mut exact) = named(
            cx,
            query,
            *id,
            deadline,
            &mut source,
            one(settled, gene, name, *id),
            &mut unbuilt,
        )
    {
        if settled {
            chosen(&mut exact, *id, &found.rows.value);
        } else {
            offered(&mut exact);
        }
        return exact;
    }
    if ids.is_empty() {
        source.guide(format!(
            "ClinVar files no single variant named {name} for {gene}. Other names, legacy or \
             DNA-level ones included, resolve only when ClinVar carries them; search variant \
             --gene {gene} lists the gene's variants."
        ));
        let mut out = card(query, VariantResolution::Absent, Vec::new(), vec![source]);
        status::append(&mut out.problems, found.rows.problems);
        status::item(&mut out, false, false, false);
        return out;
    }
    source.guide(format!(
        "ClinVar files {name} for {gene} under {} records; none is chosen. Read one with get \
         variant and its ClinVar ID.",
        ids.len()
    ));
    let steps = choices(query, &ids, &mut unbuilt);
    let mut rows = found.rows.value;
    let mut out = card(
        query,
        VariantResolution::Candidates,
        Vec::new(),
        vec![source],
    );
    status::append(&mut out.problems, found.rows.problems);
    out.problems.extend(unbuilt);
    out.next = steps;
    let few = super::each::few(query, rows.len(), ids.len() as u64);
    if few {
        let exact = |row: &VariantHeader| candidate(query, variation(row)?, &mut Vec::new());
        super::each::read(cx, query, &mut rows, exact, deadline, &mut out);
        super::continuations::collect(cx.fetch, &rows, &mut out.next);
    }
    if let ReplyData::VariantCard {
        body: Some(card), ..
    } = &mut out.body
    {
        card.candidates = rows.into();
    }
    status::item(&mut out, true, false, true);
    status::missing(
        &mut out,
        biodata::text!("/result/resolution"),
        Source::ClinVar,
        None,
    );
    out
}

fn failed(
    query: &VariantGet,
    source: biomcp_types::SourceOutcome,
    error: biomcp_fetch::RequestError,
) -> Outcome {
    let mut out = card(
        query,
        VariantResolution::Unavailable,
        Vec::new(),
        vec![source],
    );
    out.local = status::local(error);
    out.next.push(Step::run(
        StepKind::Fresh,
        &[Source::ClinVar],
        Request::GetVariant(query.clone()),
        true,
    ));
    status::item(&mut out, false, true, false);
    out
}

/// ClinVar's names settle the record, so that record is the answer whatever the allele lookup
/// that follows does (1496). When MyVariant does not answer in time, the lookup reads the
/// ClinVar record but leaves it unresolved; when no time is left for that either, the answer is
/// ClinVar's own row for the name. The failed sources keep the reply partial.
fn chosen(exact: &mut Outcome, id: biodata::ClinVarVariationId, named: &[VariantHeader]) {
    let carries = |row: &VariantHeader| row.identity.ids.contains(&VariantId::ClinVarVariation(id));
    let ReplyData::VariantCard {
        body: Some(card), ..
    } = &mut exact.body
    else {
        return;
    };
    let row = match (card.resolution, &*card.candidates) {
        (VariantResolution::Unresolved, [one]) if carries(one) => None,
        (VariantResolution::Unavailable, []) => match named.iter().find(|row| carries(row)) {
            Some(row) => Some(row.clone()),
            None => return,
        },
        _ => return,
    };
    if let Some(row) = row {
        card.candidates = Box::new([row]);
    }
    card.resolution = VariantResolution::Resolved;
    // Found, and partial only when a source failed or a field was dropped.
    status::item(exact, true, false, false);
}

/// ClinVar's text finds one record but none of its names is this one: it is read so the reply
/// shows which allele it is, and offered as the one candidate, not chosen.
fn offered(exact: &mut Outcome) {
    if let ReplyData::VariantCard {
        body: Some(card), ..
    } = &mut exact.body
    {
        card.resolution = VariantResolution::Candidates;
    }
    status::item(exact, true, false, true);
    status::missing(
        exact,
        biodata::text!("/result/resolution"),
        Source::ClinVar,
        None,
    );
}

/// A gene-and-protein phrase MyVariant has no allele for, such as MTHFR C677T (a DNA-level
/// name) or F5 R506Q (older numbering), is read again as a name ClinVar may carry.
pub(super) fn after_absent<'a>(
    cx: &Ctx<'a>,
    query: &VariantGet,
    absent: Outcome,
    deadline: &mut Deadline<'a>,
) -> Outcome {
    let Some((gene, change)) = query
        .input()
        .protein_words()
        .map(|(gene, change)| (gene.clone(), change.to_owned()))
    else {
        return absent;
    };
    if absent.status() != Status::Absent || cx.fetch.disabled(Source::ClinVar) {
        return absent;
    }
    let mut named = by_gene(cx, query, &gene, &change, deadline);
    if named.status() == Status::Absent || named.status() == Status::Failed {
        // ClinVar adds nothing: the protein reading's absence stands, with ClinVar's report.
        let mut absent = absent;
        // HGNC was read for the protein reading too; its row is kept once.
        let fresh: Vec<_> = named
            .sources
            .into_iter()
            .filter(|n| {
                n.source != Source::Hgnc || absent.sources.iter().all(|s| s.source != n.source)
            })
            .collect();
        absent.sources.extend(fresh);
        absent.local = absent.local.or(named.local);
        return absent;
    }
    let mut sources = absent.sources;
    if let Some(report) = sources.iter_mut().find(|s| s.source == Source::MyVariant) {
        report.guide(format!(
            "MyVariant holds no {gene} allele with the protein change {change}; it may be a \
             legacy or DNA-level name, so ClinVar's names were read."
        ));
    }
    sources.retain(|s| !named.sources.iter().any(|n| n.source == s.source));
    named.sources.splice(0..0, sources);
    named
}

/// An rsID dbSNP merged into another, such as rs4134713 into rs1801133, that the variant
/// sources do not hold is read again under the rsID dbSNP now files it under, and says so.
pub(super) fn after_merge<'a>(
    cx: &Ctx<'a>,
    query: &VariantGet,
    out: Outcome,
    deadline: &mut Deadline<'a>,
) -> Outcome {
    let Some(VariantId::Rs(id)) = query.input().identity() else {
        return out;
    };
    let missing = match out.status() {
        Status::Absent => true,
        Status::Failed => !matches!(
            &out.body,
            ReplyData::VariantCard { body: Some(card), .. } if !card.candidates.is_empty()
        ),
        _ => false,
    };
    if !missing || cx.fetch.disabled(Source::Dbsnp) {
        return out;
    }
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::dbsnp::SPEC, *deadline)
        .fresh(cx.fresh);
    let started = leg.remaining();
    let result = biomcp_adapters::dbsnp::merged_into(&leg, id);
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let mut source = status::source(Source::Dbsnp, leg.finish(), result.as_ref().err().copied());
    let mut out = out;
    let current = match result {
        Ok(Some(current)) => current,
        // dbSNP files no other rsID for it: the variant sources' answer stands, with dbSNP's report.
        Ok(None) => {
            out.sources.push(source);
            return out;
        }
        // Whether dbSNP moved the rsID is unknown, so the reply cannot read as absent.
        Err(error) => {
            out.sources.push(source);
            out.local = out.local.or(status::local(error));
            out.next.push(Step::run(
                StepKind::Fresh,
                &[Source::Dbsnp],
                Request::GetVariant(query.clone()),
                true,
            ));
            status::item(&mut out, false, true, false);
            return out;
        }
    };
    source.guide(format!(
        "dbSNP merged {id} into {current}; this answer is for {current}."
    ));
    let Some(again) = rerun(
        query,
        VariantId::Rs(current),
        Source::Dbsnp,
        &mut out.problems,
    ) else {
        out.sources.push(source);
        return out;
    };
    let mut merged = super::get(cx, &again, deadline);
    merged.sources.insert(0, source);
    if let ReplyData::VariantCard {
        body: Some(card), ..
    } = merged.body
    {
        merged.body = super::reply(query, card, &merged.sources, None);
    }
    merged
}

fn named<'a>(
    cx: &Ctx<'a>,
    query: &VariantGet,
    id: biodata::ClinVarVariationId,
    deadline: &mut Deadline<'a>,
    source: &mut biomcp_types::SourceOutcome,
    message: String,
    unbuilt: &mut Vec<biomcp_types::Problem>,
) -> Option<Outcome> {
    let candidate = candidate(query, id, unbuilt)?;
    let mut exact = super::get(cx, &candidate, deadline);
    let notice = SourceNotice::RequestGuidance {
        data_date: None,
        message: message.into(),
        retry_after_seconds: None,
    };
    match exact
        .sources
        .iter_mut()
        .find(|s| s.source == Source::ClinVar)
    {
        Some(report) => report.notices.push(notice),
        None => {
            source.notices.push(notice);
            exact.sources.insert(0, source.clone());
        }
    }
    let ReplyData::VariantCard {
        body: Some(card), ..
    } = exact.body
    else {
        return None;
    };
    exact.body = super::reply(query, card, &exact.sources, None);
    Some(exact)
}

/// The notice for one ClinVar record: chosen when it carries the name, offered otherwise.
fn one(settled: bool, gene: &GeneSymbol, name: &str, id: biodata::ClinVarVariationId) -> String {
    if settled {
        format!(
            "ClinVar files {name} for {gene} under one variant, {id}; this answer is that record."
        )
    } else {
        format!(
            "ClinVar's text search finds one {gene} variant for {name}, {id}, but does not list \
             {name} among its names, so it is offered, not chosen."
        )
    }
}

/// One step per candidate, each a lookup by its ClinVar ID.
fn choices(
    query: &VariantGet,
    ids: &[biodata::ClinVarVariationId],
    unbuilt: &mut Vec<biomcp_types::Problem>,
) -> Vec<Step> {
    ids.iter()
        .filter_map(|id| candidate(query, *id, unbuilt))
        .map(|q| {
            Step::run(
                StepKind::Disambiguate,
                &[Source::ClinVar],
                Request::GetVariant(q),
                false,
            )
        })
        .collect()
}

/// The lookup by ClinVar ID for one candidate; one that cannot be built is a reply problem.
fn candidate(
    query: &VariantGet,
    id: biodata::ClinVarVariationId,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<VariantGet> {
    rerun(
        query,
        VariantId::ClinVarVariation(id),
        Source::ClinVar,
        problems,
    )
}

pub(super) fn rerun(
    query: &VariantGet,
    id: VariantId,
    source: Source,
    problems: &mut Vec<biomcp_types::Problem>,
) -> Option<VariantGet> {
    let built = match VariantInput::from_identity(id) {
        Ok(input) => query.for_candidate(input).map_err(|_| ()),
        Err(_) => Err(()),
    };
    crate::next::checked(built, source, problems)
}

fn variation(row: &biomcp_types::VariantHeader) -> Option<biodata::ClinVarVariationId> {
    row.identity.ids.iter().find_map(|id| match id {
        VariantId::ClinVarVariation(id) => Some(*id),
        _ => None,
    })
}

fn card(
    query: &VariantGet,
    resolution: VariantResolution,
    candidates: Vec<biomcp_types::VariantHeader>,
    sources: Vec<biomcp_types::SourceOutcome>,
) -> Outcome {
    let mut out = status::empty(super::reply(
        query,
        VariantCard {
            source: Source::ClinVar,
            resolution,
            candidates: candidates.into(),
            rejection: None,
        },
        &sources,
        None,
    ));
    out.sources = sources;
    out
}
