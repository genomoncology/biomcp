//! Batched ChEMBL human single-protein targets, counts and curated drug mechanisms.
use crate::{Ctx, Outcome, status};
use biodata::UniProtIsoform;
use biomcp_adapters::chembl;
use biomcp_fetch::{Deadline, Leg, RequestError, SourceError};
use biomcp_types::{
    ProteinCardItem, ProteinChembl, ProteinChemblMechanisms, ProteinGet, Reason, Request, Section,
    Source, SourceOutcome, SourceRecord, SourceState, StepKind,
};
use std::collections::BTreeSet;

struct Pending {
    index: usize,
    accession: UniProtIsoform,
    data: ProteinChembl,
}

/// Populate the `chembl` section across every resolved protein card item in one batched pass.
pub(super) fn read(
    cx: &Ctx<'_>,
    q: &ProteinGet,
    items: &mut [ProteinCardItem],
    out: &mut Outcome,
    deadline: Deadline<'_>,
) {
    if !items.iter().any(|item| item.header.is_some()) {
        return;
    }
    if cx.fetch.disabled(Source::Chembl) {
        disabled(cx, items, out, deadline);
        return;
    }
    let mut combined: Option<SourceOutcome> = None;
    let mut pending = read_targets(cx, q, items, out, deadline, &mut combined);
    if !pending.is_empty() {
        let leg = cx
            .fetch
            .leg(&chembl::TARGET_COUNTS, deadline)
            .fresh(cx.fresh);
        let mut batch_error = None;
        attach_mechanisms(&leg, q, items, &mut pending, out, &mut batch_error);
        enrich_drug_names(&leg, items, &mut pending, out, &mut batch_error);
        merge_source(
            &mut combined,
            status::source(Source::Chembl, leg.finish(), batch_error),
        );
    }
    commit(q, items, pending, out);
    finish_source(items, out, combined);
}

fn disabled(
    cx: &Ctx<'_>,
    items: &mut [ProteinCardItem],
    out: &mut Outcome,
    deadline: Deadline<'_>,
) {
    let leg = cx
        .fetch
        .leg(&chembl::TARGET_COUNTS, deadline)
        .fresh(cx.fresh);
    let error: RequestError = SourceError::disabled(Source::Chembl).into();
    out.sources
        .push(status::source(Source::Chembl, leg.finish(), Some(error)));
    for item in items.iter_mut().filter(|item| item.header.is_some()) {
        if let Some(sections) = &mut item.sections {
            sections.chembl = Some(Section::unavailable(Source::Chembl, Reason::Disabled));
        }
    }
}

fn read_targets(
    cx: &Ctx<'_>,
    q: &ProteinGet,
    items: &mut [ProteinCardItem],
    out: &mut Outcome,
    deadline: Deadline<'_>,
    combined: &mut Option<SourceOutcome>,
) -> Vec<Pending> {
    let mut pending = Vec::new();
    for (index, item) in items.iter_mut().enumerate() {
        let Some(header) = &item.header else {
            continue;
        };
        let id = header.protein.accession.clone();
        // Each protein gets its own per-source leg inside the shared command budget so a
        // multi-protein batch does not hit the 30 s single-leg cap after ~10 proteins.
        let leg = cx
            .fetch
            .leg(&chembl::TARGET_COUNTS, deadline)
            .fresh(cx.fresh);
        let result = chembl::protein_targets(&leg, &id, q.section_limit());
        let error = result.as_ref().err().copied();
        merge_source(
            combined,
            status::source(Source::Chembl, leg.finish(), error),
        );
        match result {
            Ok(data) if data.items.is_empty() => {
                if let Some(sections) = &mut item.sections {
                    sections.chembl = Some(Section::Empty {
                        source: Source::Chembl,
                        record: SourceRecord::asked(Some("UniProt"), chembl::canonical(&id)),
                    });
                }
            }
            Ok(data) => pending.push(Pending {
                index,
                accession: id,
                data,
            }),
            Err(error) => {
                super::super::reply_problem(out, Source::Chembl, &id, error);
                let reason = status::reason(error).unwrap_or(Reason::Unavailable);
                mark_failed_item(item, reason);
                if let Some(sections) = &mut item.sections {
                    sections.chembl = Some(Section::unavailable(Source::Chembl, reason));
                }
            }
        }
    }
    pending
}

fn finish_source(
    items: &mut [ProteinCardItem],
    out: &mut Outcome,
    combined: Option<SourceOutcome>,
) {
    if let Some(mut source) = combined {
        if source.state == SourceState::Stale {
            for item in items.iter_mut().filter(|item| item.header.is_some()) {
                item.status = status::item_status(true, false, true);
            }
        }
        source.guide(format!(
            "ChEMBL targets are filtered to {} {} targets for the canonical UniProt accession; \
             complexes, families and protein-protein interaction targets are not counted.",
            chembl::ORGANISM,
            chembl::TARGET_TYPE
        ));
        out.sources.push(source);
    }
}

fn merge_source(combined: &mut Option<SourceOutcome>, incoming: SourceOutcome) {
    match combined {
        Some(existing) => status::retain_source_state(existing, &incoming),
        None => *combined = Some(incoming),
    }
}

fn attach_mechanisms(
    leg: &Leg<'_>,
    q: &ProteinGet,
    items: &mut [ProteinCardItem],
    pending: &mut [Pending],
    out: &mut Outcome,
    chembl_error: &mut Option<RequestError>,
) {
    let unique_targets: Vec<String> = pending
        .iter()
        .flat_map(|entry| entry.data.items.iter().map(|t| t.id.as_str().to_owned()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if unique_targets.is_empty() {
        return;
    }
    let limit = q.section_limit();
    let offset = q.section_offset();
    if let [single] = unique_targets.as_slice() {
        match chembl::target_mechanisms_page(leg, single, limit, offset) {
            Ok(mechs) => {
                for entry in pending.iter_mut() {
                    entry.data.mechanisms = Some(Section::Data {
                        source: Source::Chembl,
                        data: mechs.clone(),
                    });
                }
            }
            Err(error) => {
                fail_mechanisms(items, pending, out, chembl_error, error);
            }
        }
        return;
    }
    let target_refs: Vec<&str> = unique_targets.iter().map(String::as_str).collect();
    match chembl::targets_mechanisms_batch(leg, &target_refs) {
        Ok(grouped) => {
            for entry in pending.iter_mut() {
                let mut rows = Vec::new();
                for target in &entry.data.items {
                    if let Some(bucket) = grouped.get(target.id.as_str()) {
                        rows.extend(bucket.iter().cloned());
                    }
                }
                let total = rows.len() as u64;
                let page: Box<[_]> = rows
                    .into_iter()
                    .skip(offset as usize)
                    .take(limit as usize)
                    .collect();
                entry.data.mechanisms = Some(Section::Data {
                    source: Source::Chembl,
                    data: ProteinChemblMechanisms {
                        total,
                        offset,
                        items: page,
                    },
                });
            }
        }
        Err(error) => {
            fail_mechanisms(items, pending, out, chembl_error, error);
        }
    }
}

fn fail_mechanisms(
    items: &mut [ProteinCardItem],
    pending: &mut [Pending],
    out: &mut Outcome,
    chembl_error: &mut Option<RequestError>,
    error: RequestError,
) {
    *chembl_error = chembl_error.or(Some(error));
    let reason = status::reason(error).unwrap_or(Reason::Unavailable);
    for entry in pending.iter_mut() {
        super::super::reply_problem(out, Source::Chembl, &entry.accession, error);
        if let Some(item) = items.get_mut(entry.index) {
            mark_failed_item(item, reason);
        }
        entry.data.mechanisms = Some(Section::unavailable(Source::Chembl, reason));
    }
}

fn enrich_drug_names(
    leg: &Leg<'_>,
    items: &mut [ProteinCardItem],
    pending: &mut [Pending],
    out: &mut Outcome,
    chembl_error: &mut Option<RequestError>,
) {
    let mol_ids: Vec<String> = pending
        .iter()
        .filter_map(|entry| match &entry.data.mechanisms {
            Some(Section::Data { data, .. }) => Some(data.items.iter()),
            _ => None,
        })
        .flatten()
        .map(|row| row.molecule_chembl_id.to_string())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if mol_ids.is_empty() {
        return;
    }
    let refs: Vec<&str> = mol_ids.iter().map(String::as_str).collect();
    match chembl::molecule_names(leg, &refs) {
        Ok(names) => {
            for entry in pending.iter_mut() {
                if let Some(Section::Data { data, .. }) = &mut entry.data.mechanisms {
                    for row in &mut data.items {
                        row.drug = names.get(&row.molecule_chembl_id.to_string()).cloned();
                    }
                }
            }
        }
        Err(error) => {
            *chembl_error = chembl_error.or(Some(error));
            let reason = status::reason(error).unwrap_or(Reason::Unavailable);
            for entry in pending.iter() {
                let has_rows = matches!(
                    &entry.data.mechanisms,
                    Some(Section::Data { data, .. }) if !data.items.is_empty()
                );
                if has_rows {
                    super::super::reply_problem(out, Source::Chembl, &entry.accession, error);
                    if let Some(item) = items.get_mut(entry.index) {
                        mark_failed_item(item, reason);
                    }
                }
            }
        }
    }
}

fn commit(q: &ProteinGet, items: &mut [ProteinCardItem], pending: Vec<Pending>, out: &mut Outcome) {
    for entry in pending {
        if let Some(Section::Data { data: mechs, .. }) = &entry.data.mechanisms
            && let Some(next_offset) = mechs.offset.checked_add(mechs.items.len() as u32)
            && u64::from(next_offset) < mechs.total
            && let Some(request) = crate::next::checked(
                ProteinGet::chembl_page(entry.accession.clone(), q.section_limit(), next_offset),
                Source::Chembl,
                &mut out.problems,
            )
            .map(Request::GetProtein)
        {
            out.next.push(crate::next::Step::run(
                StepKind::Page,
                &[Source::Chembl],
                request,
                false,
            ));
        }
        if let Some(item) = items.get_mut(entry.index)
            && let Some(sections) = &mut item.sections
        {
            sections.chembl = Some(Section::Data {
                source: Source::Chembl,
                data: entry.data,
            });
        }
    }
}

fn mark_failed_item(item: &mut ProteinCardItem, reason: Reason) {
    if !matches!(reason, Reason::Disabled | Reason::NoKey) {
        item.status = status::item_status(true, false, true);
    }
}
