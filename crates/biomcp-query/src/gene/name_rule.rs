//! One rule for every command that takes a gene name (1421): look the name up in HGNC first,
//! as `get gene` does, then search the approved symbol, offer every candidate of an ambiguous
//! alias, or say the lookup failed, in the same words everywhere. A name HGNC does not list at
//! all, such as HER1, is tried first in one other spelling (cMYC as MYC, MST-1 as MST1), then
//! against UniProt's human gene-name synonyms (PM, 2026-12-08).
use biodata::{Gene, GeneMatch, GeneSymbol, MatchKind};
use biomcp_adapters::{hgnc, uniprot};
use biomcp_fetch::{Deadline, Find, KeyKind, Leg, RequestError};
use biomcp_types::{Source, SourceOutcome};

use crate::{Ctx, Outcome, status};

/// What a typed gene name means to HGNC.
pub(crate) enum GeneName {
    /// One current gene: search its approved symbol.
    One(Box<Gene>),
    /// An alias or previous symbol of several current genes: search none of them as a guess.
    Several(Vec<GeneSymbol>),
    /// HGNC names no current gene: the name stands as typed.
    Unknown,
    /// HGNC could not be read: the name stands as typed and the answer is unsettled.
    Failed,
    /// The caller turned HGNC off: the name stands as typed, as asked.
    Skipped,
}

/// The meaning of a typed gene name and the HGNC source row that says how it was read.
pub(crate) struct NamedGene {
    pub(crate) name: GeneName,
    pub(crate) source: Option<SourceOutcome>,
    /// UniProt's row, when HGNC listed nothing and its gene-name synonyms were read.
    pub(crate) synonyms: Option<SourceOutcome>,
}

impl NamedGene {
    /// The symbol to send to a source: the approved one, or the name as typed.
    pub(crate) fn symbol<'a>(&'a self, typed: &'a GeneSymbol) -> &'a GeneSymbol {
        match &self.name {
            GeneName::One(gene) => &gene.symbol,
            _ => typed,
        }
    }

    /// Put the HGNC row first and settle the reply by the one rule: several genes leave an
    /// otherwise complete answer `partial`, naming the typed gene as what is missing; a failed
    /// lookup's row makes the reply `partial` where the reply is settled.
    pub(crate) fn settle(self, out: &mut Outcome, at: biodata::Text) {
        let several = matches!(self.name, GeneName::Several(_));
        let failed = matches!(self.name, GeneName::Failed);
        if let Some(source) = self.synonyms {
            out.sources.insert(0, source);
        }
        if let Some(source) = self.source {
            out.sources.insert(0, source);
        }
        // A name searched as typed without knowing what it means is never settled either.
        let unsettled = failed
            && matches!(
                out.status(),
                biomcp_types::Status::Complete | biomcp_types::Status::Absent
            );
        if !several && !unsettled {
            return;
        }
        if unsettled || out.status() == biomcp_types::Status::Complete {
            status::item(out, true, false, true);
        }
        status::missing(out, at, Source::Hgnc, None);
    }
}

/// Run a command that takes one gene by the rule (1427): look the typed name up first, run the
/// command for the gene it names (or the name as typed), offer one step per gene when the name
/// is an alias of several, and settle the reply. `at` is where the reply echoes the typed gene.
///
/// A source can still list a gene under a symbol HGNC has retired, as CPIC lists GBA1 as GBA.
/// When the approved symbol finds nothing (`found` says no), the gene's previous HGNC symbols
/// are tried in turn, the typed one first, and the reply says which name answered. A previous
/// symbol is tried only when HGNC names this gene alone by it, so no other gene's rows answer.
pub(crate) fn run_named(
    cx: &Ctx<'_>,
    typed: &GeneSymbol,
    at: biodata::Text,
    found: impl Fn(&Outcome) -> bool,
    run: impl Fn(&GeneSymbol) -> Outcome,
    offer: impl Fn(&GeneSymbol) -> crate::next::Step,
) -> Outcome {
    let command = cx.fetch.command_deadline(cx.budget);
    let mut deadline = command.deadline();
    let mut problems = Vec::new();
    let mut named = gene_name(cx, typed, &mut deadline, &mut problems);
    command.finish(deadline.remaining());
    let mut out = run(named.symbol(typed));
    if let GeneName::One(gene) = &named.name
        && !found(&out)
    {
        let (names, read) = previous_symbols(cx, gene, typed);
        if let (Some(row), Some(read)) = (named.source.as_mut(), read.as_ref()) {
            status::retain_source_state(row, read);
        }
        for name in names {
            let again = run(&name);
            if !found(&again) {
                continue;
            }
            if let Some(source) = named.source.as_mut() {
                source.notices.retain(|notice| {
                    !matches!(notice, biomcp_types::SourceNotice::RequestGuidance { .. })
                });
                source.guide(format!(
                    "{name} is a previous HGNC symbol of {}; the source lists nothing under {} \
                     and lists the gene as {name}, so this answer is for {name}.",
                    gene.symbol, gene.symbol
                ));
            }
            out = again;
            break;
        }
    }
    status::append(&mut out.problems, problems);
    if let GeneName::Several(genes) = &named.name {
        out.next.splice(0..0, genes.iter().map(offer));
        // A source that knows no gene by the typed name finds nothing or refuses it; the answer
        // is then the candidates, not a failure or an absence.
        if matches!(
            out.status(),
            biomcp_types::Status::Failed | biomcp_types::Status::Absent
        ) {
            status::item(&mut out, true, false, true);
        }
    }
    named.settle(&mut out, at);
    out
}

/// The gene's previous HGNC symbols that HGNC names this gene alone by, the typed one first,
/// and the HGNC row of the reads that checked them when any were read.
fn previous_symbols(
    cx: &Ctx<'_>,
    gene: &Gene,
    typed: &GeneSymbol,
) -> (Vec<GeneSymbol>, Option<SourceOutcome>) {
    let mut names: Vec<&GeneSymbol> = gene
        .previous_symbols
        .iter()
        .filter(|name| !name.as_str().eq_ignore_ascii_case(gene.symbol.as_str()))
        .collect();
    names.sort_by_key(|name| !name.as_str().eq_ignore_ascii_case(typed.as_str()));
    if names.is_empty() || cx.fetch.disabled(Source::Hgnc) {
        return (Vec::new(), None);
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&hgnc::SPEC, command.deadline())
        .fresh(cx.fresh);
    let mut kept = Vec::new();
    let mut error = None;
    for name in names {
        match super::named_genes(&leg, name.as_str()) {
            Ok(named) => {
                if let [(only, _)] = named.value.as_slice()
                    && only.hgnc_id == gene.hgnc_id
                {
                    kept.push(name.clone());
                }
            }
            Err(failed) => {
                // A name HGNC could not check is never tried: it might name another gene.
                error = Some(failed);
                break;
            }
        }
    }
    let remaining = leg.remaining();
    let read = status::source(Source::Hgnc, leg.finish(), error);
    command.finish(remaining);
    (kept, Some(read))
}

/// Whether a reply holds anything: not absent, and a counted page counts some rows.
pub(crate) fn found(out: &Outcome) -> bool {
    out.status() != biomcp_types::Status::Absent
        && out.page.as_ref().is_none_or(|page| page.total > 0)
}

/// Look a typed gene name up in HGNC once, before any source is asked.
pub(crate) fn gene_name<'a>(
    cx: &Ctx<'a>,
    typed: &GeneSymbol,
    deadline: &mut Deadline<'a>,
    problems: &mut Vec<biomcp_types::Problem>,
) -> NamedGene {
    if cx.fetch.disabled(Source::Hgnc) {
        return NamedGene {
            name: GeneName::Skipped,
            source: None,
            synonyms: None,
        };
    }
    let leg = cx.fetch.leg(&hgnc::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let text = typed.as_str();
    let mut named = super::named_genes(&leg, text).map(|named| {
        status::append(problems, named.problems);
        named.value
    });
    let respelling = respell(&leg, text, &mut named);
    let also = also(&leg, text, &mut named);
    let mut synonyms = None;
    if matches!(&named, Ok(genes) if genes.is_empty()) && !cx.fetch.disabled(Source::UniProt) {
        let names = cx.fetch.leg(&uniprot::SPEC, *deadline).fresh(cx.fresh);
        let found = uniprot_synonyms(&leg, &names, text);
        let error = found.as_ref().err().copied();
        synonyms = Some((
            status::source(Source::UniProt, names.finish(), error),
            found,
        ));
    }
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    let error: Option<RequestError> = named.as_ref().err().copied();
    let mut source = status::source(Source::Hgnc, leg.finish(), error);
    let mut by_uniprot = false;
    let synonyms = synonyms.map(|(row, found)| {
        match found {
            Ok(genes) => {
                by_uniprot = !genes.is_empty();
                named = Ok(genes);
            }
            Err(_) => named = Err(biomcp_fetch::bad_reply(Source::UniProt, None)),
        }
        row
    });
    let genes = named.as_ref().map(Vec::as_slice).unwrap_or_default();
    let name = match genes {
        _ if named.is_err() => {
            source.guide(format!(
                "HGNC or UniProt could not be read to check whether {text} is another name of a \
                 gene; this answer is for {text} as typed."
            ));
            GeneName::Failed
        }
        [] => {
            source.guide(format!(
                "HGNC names no current gene {text}; this answer is for {text} as typed."
            ));
            GeneName::Unknown
        }
        _ if by_uniprot || respelling.is_some() => {
            source.guide(respelling.unwrap_or_else(|| synonym_note(text, genes)));
            one_or_several(genes)
        }
        [(gene, _)] => {
            let note = super::named_note(text, genes);
            let also = also.and_then(|others| super::also_note(gene, &others, false));
            for note in note.into_iter().chain(also) {
                source.guide(note);
            }
            one_or_several(genes)
        }
        _ => {
            source.guide(several_note(text, genes));
            one_or_several(genes)
        }
    };
    NamedGene {
        name,
        source: Some(source),
        synonyms,
    }
}

/// The other genes a typed approved symbol is also an alias or previous symbol of (1430); a
/// failed read leaves the name unsettled, as any failed HGNC read does.
fn also(
    leg: &Leg<'_>,
    text: &str,
    named: &mut Result<Vec<(Gene, GeneMatch)>, RequestError>,
) -> Option<Vec<(Gene, GeneMatch)>> {
    let gene = match named.as_deref() {
        Ok([(gene, matched)])
            if matched.kind == MatchKind::Symbol
                && text.eq_ignore_ascii_case(gene.symbol.as_str()) =>
        {
            gene
        }
        _ => return None,
    };
    match super::also_named(leg, gene) {
        Ok(others) => Some(others),
        Err(error) => {
            *named = Err(error);
            None
        }
    }
}

/// Read the name in its one other spelling when HGNC named nothing for it as typed, and return
/// the note that says which spelling matched.
fn respell(
    leg: &Leg<'_>,
    text: &str,
    named: &mut Result<Vec<(Gene, GeneMatch)>, RequestError>,
) -> Option<String> {
    if !matches!(named, Ok(genes) if genes.is_empty()) {
        return None;
    }
    match respelled(leg, text) {
        Ok(Some((form, genes))) => {
            let note = respelled_note(text, &form, &genes);
            *named = Ok(genes);
            Some(note)
        }
        Ok(None) => None,
        Err(error) => {
            *named = Err(error);
            None
        }
    }
}

/// A name's other spelling and the genes HGNC names for it.
pub(crate) type Respelled = (String, Vec<(Gene, GeneMatch)>);

fn one_or_several(genes: &[(Gene, GeneMatch)]) -> GeneName {
    match genes {
        [(gene, _)] => GeneName::One(Box::new(gene.clone())),
        _ => GeneName::Several(genes.iter().map(|(gene, _)| gene.symbol.clone()).collect()),
    }
}

/// The one other spelling HGNC is asked for, when the name as typed names no gene, and the
/// genes it names: hyphens and spaces dropped (MST-1 as MST1), then a leading c dropped before a
/// symbol (cMYC and c-MYC as MYC). Letter case is already ignored by the HGNC lookup.
pub(crate) fn respelled(hgnc_leg: &Leg<'_>, text: &str) -> Result<Option<Respelled>, RequestError> {
    let joined: String = text
        .chars()
        .filter(|ch| *ch != '-' && !ch.is_whitespace())
        .collect();
    let mut forms = Vec::new();
    if !joined.eq_ignore_ascii_case(text) {
        forms.push(joined.clone());
    }
    if let Some(rest) = joined.strip_prefix(['c', 'C'])
        && rest.starts_with(|ch: char| ch.is_ascii_alphabetic())
        && rest.len() > 1
    {
        forms.push(rest.to_owned());
    }
    for form in forms {
        let genes = super::named_genes(hgnc_leg, &form)?.value;
        if !genes.is_empty() {
            return Ok(Some((form, genes)));
        }
    }
    Ok(None)
}

/// Say which spelling of a name HGNC matched, and for which gene or genes.
pub(crate) fn respelled_note(text: &str, form: &str, genes: &[(Gene, GeneMatch)]) -> String {
    let symbols: Vec<&str> = genes.iter().map(|(gene, _)| gene.symbol.as_str()).collect();
    match symbols.as_slice() {
        [symbol] => format!(
            "HGNC does not list {text}; spelled {form}, it names {symbol}, so this answer is for \
             {symbol}."
        ),
        _ => format!(
            "HGNC does not list {text}; spelled {form}, it names {} HGNC genes: {}; ask again \
             with one of them.",
            symbols.len(),
            symbols.join(", ")
        ),
    }
}

/// The current HGNC genes whose reviewed human UniProt entries list the text among their gene
/// names, synonyms included, for a name HGNC itself does not list (PM, 2026-12-08: HER1).
pub(crate) fn uniprot_synonyms(
    hgnc_leg: &Leg<'_>,
    uniprot_leg: &Leg<'_>,
    text: &str,
) -> Result<Vec<(Gene, GeneMatch)>, RequestError> {
    let Ok(symbol) = text.parse::<GeneSymbol>() else {
        return Ok(Vec::new());
    };
    let entries = uniprot::gene_name_entries(uniprot_leg, &symbol)?;
    let mut genes: Vec<(Gene, GeneMatch)> = Vec::new();
    for entry in entries.value {
        let names = &entry.gene_names;
        if !names
            .iter()
            .any(|name| name.as_str().eq_ignore_ascii_case(text))
        {
            continue;
        }
        let Some(primary) = names.first() else {
            continue;
        };
        let rows = hgnc::lookup(hgnc_leg, Find::Exact(KeyKind::Symbol, primary.as_str()))?;
        for gene in rows.value {
            if gene.symbol.as_str() == primary.as_str()
                && !genes.iter().any(|(seen, _)| seen.hgnc_id == gene.hgnc_id)
            {
                // HGNC lists no such alias, and biodata has no UniProt-synonym kind: the match is
                // what HGNC matched, the symbol UniProt gave; the notice says where it came from.
                genes.push((
                    gene,
                    GeneMatch {
                        kind: MatchKind::Symbol,
                        text: primary.clone(),
                    },
                ));
            }
        }
    }
    Ok(genes)
}

/// Say that a name came from UniProt's gene-name synonyms, not from HGNC.
pub(crate) fn synonym_note(text: &str, genes: &[(Gene, GeneMatch)]) -> String {
    let symbols: Vec<&str> = genes.iter().map(|(gene, _)| gene.symbol.as_str()).collect();
    match symbols.as_slice() {
        [symbol] => format!(
            "HGNC does not list {text}; UniProt lists it as a gene-name synonym of {symbol}, \
             so this answer is for {symbol}."
        ),
        _ => format!(
            "HGNC does not list {text}; UniProt lists it as a gene-name synonym of {} genes: \
             {}; ask again with one of them.",
            symbols.len(),
            symbols.join(", ")
        ),
    }
}

fn several_note(text: &str, genes: &[(Gene, GeneMatch)]) -> String {
    let symbols: Vec<&str> = genes.iter().map(|(gene, _)| gene.symbol.as_str()).collect();
    format!(
        "{text} names {} HGNC genes: {}; ask again with one of them.",
        symbols.len(),
        symbols.join(", ")
    )
}
