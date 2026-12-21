use super::{Selection, restart};
use crate::{Ctx, Outcome, source_snapshot, status};
use biomcp_adapters::uniprot::{self, Entry};
use biomcp_fetch::{Deadline, RequestError, SourceError};
use biomcp_types::{PoolInfo, Source};
pub(super) fn load(
    cx: &Ctx<'_>,
    q: &Selection,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Result<Option<(Entry, Option<PoolInfo>)>, RequestError> {
    let leg = cx.fetch.leg(&uniprot::SPEC, deadline).fresh(cx.fresh);
    if cx.fetch.disabled(Source::UniProt) {
        let e = RequestError::Source(SourceError::disabled(Source::UniProt));
        out.sources
            .push(status::source(Source::UniProt, leg.finish(), Some(e)));
        return Err(e);
    }
    let (_, _, selected) = q.window();
    // An offset without a pool reads the current copy, or starts one, as a first page does (1061).
    if selected.is_some() && cx.fresh {
        restart(q, out, false);
        return Ok(None);
    }
    let key = q.key()?;
    type Saved = (Entry, Vec<biomcp_types::Problem>, bool);
    let (saved, mismatch) = if cx.fresh {
        (None, false)
    } else {
        source_snapshot::find::<Saved>(cx, &key, selected, deadline)?
    };
    if let Some(((entry, problems, dropped), pool)) = saved {
        out.sources = pool.sources;
        out.problems = problems;
        out.dropped = dropped;
        return Ok(Some((entry, Some(pool.info))));
    }
    if selected.is_some() {
        restart(q, out, mismatch);
        return Ok(None);
    }
    let mut result = uniprot::lookup(&leg, q.accession());
    let error = result.as_ref().err().copied();
    out.sources
        .push(status::source(Source::UniProt, leg.finish(), error));
    // Only an accession UniProt does not hold may be a gene symbol; one it holds outside the
    // reviewed human set keeps its refusal.
    let missing = match &result {
        Ok(uniprot::Lookup::Outside(_)) => false,
        Ok(uniprot::Lookup::Card(mapped)) => {
            mapped.value.is_none() && mapped.refusals != biomcp_adapters::Refusal::Refused
        }
        Err(_) => false,
    };
    if missing && let Some(found) = super::super::symbol_entry(cx, deadline, q.accession(), out) {
        result = found;
    }
    let mapped = match result? {
        uniprot::Lookup::Card(mapped) => mapped,
        uniprot::Lookup::Outside(scope) => {
            super::super::refuse(out, "accession", super::super::scope_message(scope).0);
            return Ok(None);
        }
    };
    out.include_refusals(mapped.refusals);
    out.problems = mapped.problems;
    let Some(entry) = mapped.value else {
        if !out.dropped {
            crate::status::item(out, false, false, false);
        }
        return Ok(None);
    };
    if let Some(notice) = super::super::merge_notice(q.accession(), &entry.header.protein.accession)
        && !missing
        && let Some(source) = out.sources.last_mut()
    {
        source.guide(notice);
    }
    let size = q.total(&entry) as u32;
    let pool = crate::publish::keep(
        source_snapshot::publish(
            cx,
            &key,
            &(&entry, &out.problems, out.dropped),
            size,
            &out.sources,
            None,
            deadline,
        ),
        out,
    )?;
    Ok(Some((entry, pool.map(|p| p.info))))
}
