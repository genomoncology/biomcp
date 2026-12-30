use super::next;
use crate::{Action, Bundle, Ctx, Outcome, status};
use biodata::UniProtIsoform;
use biomcp_adapters::{hgnc, uniprot};
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::ReplyBody;
use biomcp_types::{
    ErrorMessage, ProteinCard, ProteinCardItem, ProteinGet, ProteinInput, ReplyData, Request,
    Section, Source, SourceNotice, SourceState, Status, StepKind,
};
/// ChEMBL target counts, and InterPro when only domains are asked for, declare a longer budget
/// than the default; other legs keep their caps.
fn budget(cx: &Ctx<'_>, q: &ProteinGet) -> std::time::Duration {
    if super::sections::wants(q, biomcp_types::ProteinSection::Chembl) {
        cx.fetch
            .source_budget(&biomcp_adapters::chembl::TARGET_COUNTS, cx.budget)
    } else if super::source_sections::domains_alone(q) {
        cx.fetch
            .source_budget(&biomcp_adapters::interpro::DOMAINS, cx.budget)
    } else {
        cx.budget
    }
}
/// Exact accessions resolve independently and remain in caller order.
pub(crate) fn get(cx: &Ctx<'_>, q: &ProteinGet) -> Outcome {
    let command = cx.fetch.command_deadline(budget(cx, q));
    let deadline = command.deadline();
    let hgnc_leg = cx.fetch.leg(&hgnc::SPEC, deadline).fresh(cx.fresh);
    let leg = cx.fetch.leg(&uniprot::SPEC, deadline).fresh(cx.fresh);
    let mut out = super::empty(
        (ProteinCard {
            items: Box::default(),
            coordinate_note: None,
        })
        .with_query(q.clone()),
    );
    let mut hgnc_error = None;
    let mut protein = ProteinReads::default();
    let mut items = Vec::new();
    let mut unread = Vec::new();
    let mut hgnc_asked = q.input().iter().any(|v| matches!(v, ProteinInput::Gene(_)));
    for input in q.input() {
        let legs = (&hgnc_leg, &leg);
        protein.several = false;
        protein.synonym_failed = false;
        protein.gap = None;
        let mut found = read_input(legs, q, input, &mut out, &mut protein, &mut hgnc_error);
        hgnc_asked |= found.2;
        leave_open(&mut out, &mut found.0, &protein, items.len());
        unread.extend(found.1);
        items.push(found.0);
    }
    if hgnc_asked {
        let mut source = status::source(Source::Hgnc, hgnc_leg.finish(), hgnc_error);
        for unchecked in std::mem::take(&mut protein.unchecked) {
            source.guide(unchecked);
        }
        out.sources.push(source);
    }
    if protein.asked {
        let mut source = status::source(Source::UniProt, leg.finish(), protein.error);
        source.notices.extend(protein.notices);
        out.sources.push(source);
    }
    if let Some(scope) = protein.scope
        && matches!(q.input(), [ProteinInput::Accession(_)])
    {
        super::refuse(&mut out, "input", scope);
        command.finish(deadline.remaining());
        return out;
    }
    if out
        .sources
        .iter()
        .any(|s| s.state == biomcp_types::SourceState::Stale)
    {
        for item in &mut items {
            if item.status == Status::Complete {
                item.status = crate::status::item_status(true, false, true);
            }
        }
    }
    super::source_sections::supplement(cx, q, &mut items, &mut out, deadline);
    status::get(&mut out, items.iter().map(|i| i.status));
    if out.next.is_empty() {
        out.next = next::cards(&items, &mut out.problems);
    }
    let domains = super::source_sections::domains_next(q, &items, &mut out.problems);
    out.next.splice(0..0, domains);
    let steps = next::unread(cx, q, &unread, &mut out.problems);
    out.next.extend(steps);
    recovery(q, &mut out);
    out.body = card(q, items);
    command.finish(deadline.remaining());
    out
}

/// A name of several genes offers each gene's protein; none is the answer (1421). A name that
/// UniProt's exact names did not settle is no miss either (1675).
fn leave_open(out: &mut Outcome, item: &mut ProteinCardItem, protein: &ProteinReads, at: usize) {
    let open = match item.status {
        Status::Complete => protein.several || protein.gap.is_some(),
        Status::Absent => protein.gap.is_some(),
        _ => false,
    };
    if !open {
        return;
    }
    item.status = crate::status::item_status(true, false, true);
    let field = if protein.several { "/candidates" } else { "" };
    let (source, reason) = protein.gap.unwrap_or((Source::Hgnc, None));
    status::missing(
        out,
        biodata::Text::new(&format!("/result/items/{at}{field}"))
            .unwrap_or_else(|_| biodata::text!("/result/items")),
        source,
        reason,
    );
}

/// A gene symbol shaped like an accession, such as P2RY12, reads as its gene when UniProt holds
/// no active entry under it, by the one HGNC rule (1421). The flag says HGNC was asked.
fn read_input(
    legs: (&Leg<'_>, &Leg<'_>),
    q: &ProteinGet,
    input: &ProteinInput,
    out: &mut Outcome,
    protein: &mut ProteinReads,
    hgnc_error: &mut Option<RequestError>,
) -> (ProteinCardItem, Vec<UniProtIsoform>, bool) {
    let before = (protein.scope, protein.notices.len());
    let found = read(legs, q, input, out, protein, hgnc_error);
    let ProteinInput::Accession(id) = input else {
        return (found.0, found.1, false);
    };
    let Ok(symbol) = id.to_string().parse::<biodata::GeneSymbol>() else {
        return (found.0, found.1, false);
    };
    // UniProt holds no active reviewed human entry under the name (missing, deleted, non-human
    // or unreviewed, as B4GAT1 is): it is read as a gene only when HGNC names one for it.
    if found.0.status != Status::Absent {
        return (found.0, found.1, false);
    }
    let after = std::mem::replace(&mut protein.scope, before.0);
    let notices = protein.notices.split_off(before.1);
    let kept = (*hgnc_error, out.local, out.problems.len());
    let gene = ProteinInput::Gene(symbol);
    let mut again = read(legs, q, &gene, out, protein, hgnc_error);
    if again.0.header.is_none() && again.0.candidates.is_empty() {
        // HGNC names no gene for it either: the accession's own answer stands unchanged.
        protein.scope = after;
        protein.notices.truncate(before.1);
        protein.notices.extend(notices);
        (*hgnc_error, out.local) = (kept.0, kept.1);
        out.problems.truncate(kept.2);
        return (found.0, found.1, false);
    }
    protein.notice(format!(
        "{id} is an HGNC gene symbol, not a UniProt accession; this answer is for the gene's \
         protein."
    ));
    again.0.input = input.clone();
    (again.0, again.1, true)
}

/// One input's card item and the accessions whose entries could not be read.
fn read(
    (hgnc_leg, leg): (&Leg<'_>, &Leg<'_>),
    q: &ProteinGet,
    input: &ProteinInput,
    out: &mut Outcome,
    protein: &mut ProteinReads,
    hgnc_error: &mut Option<RequestError>,
) -> (ProteinCardItem, Vec<UniProtIsoform>) {
    let mut item = empty_item(input.clone());
    let mut unread = Vec::new();
    match ids(hgnc_leg, leg, input, out, protein) {
        Ok(ids) => {
            protein.asked |= !ids.is_empty();
            unread = hydrate(leg, ids, q, &mut item, out, protein);
        }
        Err((source, e)) => {
            if protein.synonym_failed {
                item.status = status::item_status(true, false, true);
                status::missing(
                    out,
                    biodata::text!("/query/input"),
                    source,
                    status::reason(e),
                );
            }
            if source == Source::UniProt {
                protein.error = Some(e);
            } else {
                *hgnc_error = Some(e);
            }
            out.local = out.local.or(status::local(e));
        }
    }
    (item, unread)
}

fn card(q: &ProteinGet, items: Vec<ProteinCardItem>) -> ReplyData {
    let spans = items
        .iter()
        .filter_map(|item| item.sections.as_ref())
        .any(|sections| {
            matches!(&sections.features, Some(Section::Data { data, .. }) if !data.items.is_empty())
                || matches!(&sections.domains, Some(Section::Data { data, .. }) if super::source_relations::spans(&data.items))
        });
    (ProteinCard {
        items: items.into(),
        coordinate_note: biomcp_types::coordinate_note(spans),
    })
    .with_query(q.clone())
}

fn empty_item(input: ProteinInput) -> ProteinCardItem {
    ProteinCardItem {
        input,
        status: crate::status::item_status(false, true, false),
        header: None,
        candidates: Box::default(),
        audit: None,
        sections: None,
        more: Box::default(),
    }
}
#[derive(Default)]
struct ProteinReads {
    asked: bool,
    synonym_failed: bool,
    /// The last gene name read names several HGNC genes, or may name one that is not listed.
    several: bool,
    /// What left the last gene name unsettled.
    gap: Option<crate::gene::Gap>,
    /// Names a switched-off UniProt was never asked about, for HGNC's row.
    unchecked: Vec<String>,
    error: Option<RequestError>,
    notices: Vec<SourceNotice>,
    scope: Option<ErrorMessage>,
}

impl ProteinReads {
    fn notice(&mut self, message: String) {
        let notice = SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        };
        if !self.notices.contains(&notice) {
            self.notices.push(notice);
        }
    }
}

fn ids(
    hgnc_leg: &Leg<'_>,
    leg: &Leg<'_>,
    input: &ProteinInput,
    out: &mut Outcome,
    protein: &mut ProteinReads,
) -> Result<Vec<UniProtIsoform>, (Source, RequestError)> {
    let symbol = match input {
        ProteinInput::Gene(symbol) => symbol,
        ProteinInput::Accession(id) => return Ok(vec![id.clone()]),
        ProteinInput::EntryName(name) => {
            protein.asked = true;
            let mapped =
                uniprot::entry_name(leg, name.as_str()).map_err(|e| (Source::UniProt, e))?;
            status::append(&mut out.problems, mapped.problems);
            let ids: Vec<_> = mapped
                .value
                .iter()
                .filter_map(|id| UniProtIsoform::new(id.as_str()))
                .collect();
            if let [id] = ids.as_slice() {
                protein.notice(format!("UniProt names {id} by the entry name {name}."));
            }
            return Ok(ids);
        }
    };
    let genes = genes((hgnc_leg, leg), symbol, out, protein)?;
    if genes.is_empty()
        && let Some(id) = UniProtIsoform::new(symbol.as_str().to_ascii_uppercase())
    {
        // A lowercase accession reads as a symbol HGNC does not know.
        return Ok(vec![id]);
    }
    let mut ids = Vec::new();
    for gene in genes {
        let links = if crate::gene::needs_uniprot_lookup(&gene) {
            protein.asked = true;
            let mapped = uniprot::gene_candidates(leg, &gene.symbol)
                .map_err(|error| (Source::UniProt, error))?;
            status::append(&mut out.problems, mapped.problems);
            mapped.value.into_boxed_slice()
        } else {
            gene.uniprot
        };
        for id in links {
            if let Some(id) = UniProtIsoform::new(id.as_str())
                && !ids.contains(&id)
            {
                ids.push(id);
            }
        }
    }
    Ok(ids)
}
/// The approved genes a typed symbol names, as `get gene` resolves it, with a notice when the
/// text was an alias, a previous symbol, another letter case, or a UniProt gene-name synonym
/// HGNC does not list (1421).
fn genes(
    (hgnc_leg, leg): (&Leg<'_>, &Leg<'_>),
    symbol: &biodata::GeneSymbol,
    out: &mut Outcome,
    protein: &mut ProteinReads,
) -> Result<Vec<biodata::Gene>, (Source, RequestError)> {
    let text = symbol.as_str();
    let (named, missing) =
        crate::gene::lookup_name(hgnc_leg, text).map_err(|e| (Source::Hgnc, e))?;
    status::append(&mut out.problems, named.problems);
    let mut genes = named.value;
    if missing && UniProtIsoform::new(text.to_ascii_uppercase()).is_none() {
        protein.asked = true;
        let found = crate::gene::fallback(hgnc_leg, leg, text, crate::gene::NameUse::Gene);
        protein.gap = found.gap();
        status::append(&mut out.problems, found.problems);
        for note in found.note.into_iter().chain(found.unsettled) {
            protein.notice(note);
        }
        protein.unchecked.extend(found.unchecked);
        if let Some((source, error)) = found.error {
            if found.genes.is_empty() {
                protein.synonym_failed = true;
                return Err((source, error));
            }
            protein.error = Some(error);
        }
        protein.several = found.open;
        genes = found.genes;
    } else if let Some(note) = crate::gene::named_note(text, &genes) {
        protein.notice(note);
    }
    protein.several = genes.len() > 1 || protein.several && !genes.is_empty();
    Ok(genes.into_iter().map(|(gene, _)| gene).collect())
}
/// Return the accessions whose entries failed; their other sources can still answer.
fn hydrate(
    leg: &Leg<'_>,
    ids: Vec<UniProtIsoform>,
    q: &ProteinGet,
    item: &mut ProteinCardItem,
    out: &mut Outcome,
    protein: &mut ProteinReads,
) -> Vec<UniProtIsoform> {
    let ambiguous = ids.len() > 1 || protein.several;
    let mut missed = Vec::new();
    item.status = crate::status::item_status(false, false, false);
    let mut failed = false;
    for id in ids {
        match uniprot::lookup(leg, &id) {
            Ok(uniprot::Lookup::Outside(reason)) => {
                let (message, reason) = super::scope_message(reason);
                protein.scope = Some(message);
                protein.notice(format!(
                    "{id} {reason}. BioMCP covers active reviewed human proteins only."
                ));
            }
            Ok(uniprot::Lookup::Card(mapped)) => {
                failed |= mapped.refusals == biomcp_adapters::Refusal::Refused;
                if mapped.value.is_none() && mapped.refusals == biomcp_adapters::Refusal::Refused {
                    protein.error = Some(biomcp_fetch::bad_reply(Source::UniProt, Some(200)));
                }
                status::append(&mut out.problems, mapped.problems);
                if let Some(entry) = mapped.value {
                    let primary = &entry.header.protein.accession;
                    if let Some(notice) = super::merge_notice(&id, primary) {
                        protein.notice(notice);
                    }
                    if let Some(e) = apply_entry(entry, ambiguous, leg, q, item, out) {
                        failed = true;
                        protein.error = Some(e);
                        out.local = out.local.or(status::local(e));
                    }
                }
            }
            Err(e) => {
                super::reply_problem(out, Source::UniProt, &id, e);
                failed = true;
                if !q.sections().is_empty() {
                    item.sections = Some(super::sections::failed(
                        q,
                        crate::status::reason(e).unwrap_or(biomcp_types::Reason::Unavailable),
                    ));
                }
                missed.push(id);
                protein.error = Some(e);
                out.local = out.local.or(status::local(e));
            }
        }
    }
    if failed {
        item.status = if item.header.is_some() || !item.candidates.is_empty() {
            crate::status::item_status(true, false, true)
        } else {
            crate::status::item_status(false, true, false)
        };
    }
    missed
}

fn apply_entry(
    entry: uniprot::Entry,
    ambiguous: bool,
    leg: &Leg<'_>,
    q: &ProteinGet,
    item: &mut ProteinCardItem,
    out: &mut Outcome,
) -> Option<RequestError> {
    item.status = status::item_status(true, false, false);
    if ambiguous {
        let mut candidates = std::mem::take(&mut item.candidates).into_vec();
        if !candidates
            .iter()
            .any(|row| row.protein.accession == entry.header.protein.accession)
        {
            candidates.push(entry.header);
        }
        item.candidates = candidates.into_boxed_slice();
        return None;
    }
    item.more = super::sections::NAMES
        .into_iter()
        .filter(|name| !super::sections::wants(q, *name))
        .collect();
    let error = if q.sections().is_empty() {
        None
    } else {
        let mut sections = super::sections::first(q, &entry);
        super::sections::continuations(q, &entry, out);
        let error = super::sections::alternative_sequence(q, &entry, leg, &mut sections, out);
        item.sections = Some(sections);
        error
    };
    item.header = Some(entry.header);
    item.audit = Some(entry.audit);
    error
}

fn recovery(q: &ProteinGet, out: &mut Outcome) {
    let fresh = out
        .sources
        .iter()
        .any(|s| matches!(s.state, SourceState::Failed | SourceState::Stale));
    let sync = out.sources.iter().any(|s| {
        s.source == Source::Hgnc
            && matches!(
                s.state,
                SourceState::Syncing | SourceState::Failed | SourceState::Stale
            )
    });
    out.next
        .truncate(5 - usize::from(fresh) - usize::from(sync));
    if sync {
        out.next.push(crate::next::Step::new(
            StepKind::Sync,
            &[biomcp_types::Source::Hgnc],
            Action::Sync {
                bundle: Bundle::HGNC,
            },
        ));
    }
    if fresh {
        out.next.push(crate::next::Step::run(
            StepKind::Fresh,
            &[biomcp_types::Source::UniProt],
            Request::GetProtein(q.clone()),
            true,
        ));
    }
}
