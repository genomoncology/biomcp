//! One rule for every command that takes a gene name (1421): look the name up in HGNC first,
//! as `get gene` does, then search the approved symbol, offer every candidate of an ambiguous
//! alias, or say the lookup failed. Exact reviewed human UniProt names take priority over
//! spelling changes, which remain available only to commands that already supported them.
use biodata::{Gene, GeneMatch, GeneSymbol, MatchKind};
use biomcp_adapters::{hgnc, uniprot};
use biomcp_fetch::{CommandDeadline, Deadline, Find, KeyKind, Leg, RequestError};
use biomcp_types::{Source, SourceOutcome, SourceState};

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
    /// UniProt's row, when HGNC listed nothing and its gene-name synonyms were asked for.
    pub(crate) synonyms: Option<SourceOutcome>,
    /// What kept UniProt's exact names from settling the name, even where one gene is searched.
    pub(crate) gap: Option<Gap>,
    /// Says that a switched-off UniProt was never asked, on HGNC's row: a skipped source's row
    /// carries no notice.
    pub(crate) unchecked: Option<String>,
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
        let open = matches!(self.name, GeneName::Failed) || self.gap.is_some();
        if let Some(source) = self.synonyms {
            out.sources.insert(0, source);
        }
        if let Some(mut source) = self.source {
            if let Some(unchecked) = self.unchecked {
                source.guide(unchecked);
            }
            out.sources.insert(0, source);
        }
        // A name searched as typed without knowing what it means is never settled either.
        let unsettled = match out.status() {
            biomcp_types::Status::Complete => several || open,
            biomcp_types::Status::Absent => open,
            _ => false,
        };
        if unsettled {
            status::item(out, true, false, true);
        }
        if several || unsettled || self.gap.is_some() {
            let (source, reason) = self.gap.unwrap_or((Source::Hgnc, None));
            status::missing(out, at, source, reason);
        }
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
    run_by_rule(cx, typed, at, found, run, offer, (NameUse::Gene, None))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NameUse {
    Gene,
    ProteinSearch,
    ExactOnly,
}

/// [`run_named`] for a command whose reply says what the name was used for.
pub(crate) fn run_named_for(
    cx: &Ctx<'_>,
    typed: &GeneSymbol,
    at: biodata::Text,
    found: impl Fn(&Outcome) -> bool,
    run: impl Fn(&GeneSymbol) -> Outcome,
    offer: impl Fn(&GeneSymbol) -> crate::next::Step,
    usage: NameUse,
) -> Outcome {
    run_by_rule(cx, typed, at, found, run, offer, (usage, None))
}

/// A source that can say in one request which previous symbols it lists (1677).
pub(crate) struct Listing<'a, 'f> {
    /// The command's one deadline: the HGNC reads take what the source's reads leave of it.
    pub(crate) deadline: Deadline<'a>,
    /// Keep the symbols the source lists, in the order given, and settle the approved symbol's
    /// reply when the source could not say.
    pub(crate) keep: &'f dyn Fn(&mut Outcome, Vec<GeneSymbol>) -> Vec<GeneSymbol>,
    /// The same question again, offered when HGNC could not check the previous symbols.
    pub(crate) retry: crate::next::Step,
}

/// [`run_named`] with the source's own listing of previous symbols, when it has one.
pub(crate) fn run_listed<'a>(
    cx: &Ctx<'a>,
    typed: &GeneSymbol,
    at: biodata::Text,
    found: impl Fn(&Outcome) -> bool,
    run: impl Fn(&GeneSymbol) -> Outcome,
    offer: impl Fn(&GeneSymbol) -> crate::next::Step,
    listing: Option<Listing<'a, '_>>,
) -> Outcome {
    run_by_rule(cx, typed, at, found, run, offer, (NameUse::Gene, listing))
}

fn run_by_rule<'a>(
    cx: &Ctx<'a>,
    typed: &GeneSymbol,
    at: biodata::Text,
    found: impl Fn(&Outcome) -> bool,
    run: impl Fn(&GeneSymbol) -> Outcome,
    offer: impl Fn(&GeneSymbol) -> crate::next::Step,
    (usage, listing): (NameUse, Option<Listing<'a, '_>>),
) -> Outcome {
    let within = listing.as_ref().map(|listing| listing.deadline);
    let (command, mut deadline) = opened(cx, within);
    let mut problems = Vec::new();
    let mut named = lookup(cx, typed, &mut deadline, &mut problems, usage);
    if let Some(command) = command {
        command.finish(deadline.remaining());
    }
    let mut out = run(named.symbol(typed));
    if let GeneName::One(gene) = &named.name
        && !found(&out)
    {
        let (mut names, read) = previous_symbols(cx, gene, typed, within);
        if let (Some(row), Some(read)) = (named.source.as_mut(), read.as_ref()) {
            status::retain_source_state(row, read);
        }
        // A previous symbol HGNC could not check may be the one the source lists.
        let mut unread = matches!(&read, Some(row) if row.state == SourceState::Failed);
        if let Some(listing) = &listing {
            names = (listing.keep)(&mut out, names);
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
                if usage == NameUse::ProteinSearch {
                    source.guide(format!(
                        "{name} is a previous HGNC symbol of {}. {}",
                        gene.symbol,
                        protein_note(&name)
                    ));
                } else {
                    source.guide(format!(
                        "{name} is a previous HGNC symbol of {}; the source lists nothing under {} \
                         and lists the gene as {name}, so this answer is for {name}.",
                        gene.symbol, gene.symbol
                    ));
                }
            }
            out = again;
            unread = false;
            break;
        }
        if let Some(listing) = listing.filter(|_| unread) {
            if let Some(source) = named.source.as_mut() {
                source.guide(format!(
                    "HGNC could not be read to check the previous symbols of {}, so the source \
                     may list the gene under one of them.",
                    gene.symbol
                ));
            }
            if out.status() == biomcp_types::Status::Complete {
                out.next.push(listing.retry);
            }
            named.name = GeneName::Failed;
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

/// The deadline a stage runs under: the command's own, or a new one to finish with the stage.
fn opened<'a>(
    cx: &Ctx<'a>,
    within: Option<Deadline<'a>>,
) -> (Option<CommandDeadline<'a>>, Deadline<'a>) {
    if let Some(deadline) = within {
        return (None, deadline);
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let deadline = command.deadline();
    (Some(command), deadline)
}

/// The gene's previous HGNC symbols that HGNC names this gene alone by, the typed one first,
/// and the HGNC row of the reads that checked them when any were read.
fn previous_symbols<'a>(
    cx: &Ctx<'a>,
    gene: &Gene,
    typed: &GeneSymbol,
    within: Option<Deadline<'a>>,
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
    let (command, deadline) = opened(cx, within);
    let leg = cx.fetch.leg(&hgnc::SPEC, deadline).fresh(cx.fresh);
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
    if let Some(command) = command {
        command.finish(remaining);
    }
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
    lookup(cx, typed, deadline, problems, NameUse::Gene)
}

pub(crate) fn protein_note(symbol: &GeneSymbol) -> String {
    format!(
        "UniProt was searched for {symbol}. Results can include genes that list {symbol} as a synonym."
    )
}

fn lookup<'a>(
    cx: &Ctx<'a>,
    typed: &GeneSymbol,
    deadline: &mut Deadline<'a>,
    problems: &mut Vec<biomcp_types::Problem>,
    usage: NameUse,
) -> NamedGene {
    if cx.fetch.disabled(Source::Hgnc) {
        return NamedGene {
            name: GeneName::Skipped,
            source: None,
            synonyms: None,
            gap: None,
            unchecked: None,
        };
    }
    let leg = cx.fetch.leg(&hgnc::SPEC, *deadline).fresh(cx.fresh);
    let started = leg.remaining();
    let text = typed.as_str();
    let (mut named, missing) = match super::lookup_name(&leg, text) {
        Ok((named, missing)) => {
            status::append(problems, named.problems);
            (Ok(named.value), missing)
        }
        Err(error) => (Err(error), false),
    };
    let mut synonyms = None;
    let (mut note, mut gap, mut open, mut unchecked) = (None, None, false, None);
    let mut error = named.as_ref().err().copied();
    *deadline = deadline.after_stage(started.saturating_sub(leg.remaining()));
    if missing {
        let names = cx.fetch.leg(&uniprot::SPEC, *deadline).fresh(cx.fresh);
        let started = names.remaining();
        let found = fallback(&leg, &names, text, usage);
        *deadline = deadline.after_stage(started.saturating_sub(names.remaining()));
        gap = found.gap();
        open = found.open;
        let read_error = match found.error {
            Some((Source::UniProt, failure)) => Some(failure),
            Some((_, failure)) => {
                error = Some(failure);
                None
            }
            None => None,
        };
        let mut row = status::source(Source::UniProt, names.finish(), read_error);
        for unsettled in found.unsettled {
            row.guide(unsettled);
        }
        synonyms = Some(row);
        status::append(problems, found.problems);
        note = found.note;
        unchecked = found.unchecked;
        named = Ok(found.genes);
    }
    let also = also(&leg, text, &mut named, usage);
    error = error.or(named.as_ref().err().copied());
    let mut source = status::source(Source::Hgnc, leg.finish(), error);
    let name = describe(
        typed,
        named.as_deref(),
        also.as_deref(),
        note,
        usage,
        open,
        &mut source,
    );
    let name = match name {
        GeneName::Unknown if gap.is_some() => GeneName::Failed,
        // An unsettled name offers even its only gene; none is searched as a guess.
        GeneName::One(gene) if open => GeneName::Several(vec![gene.symbol]),
        name => name,
    };
    if usage == NameUse::ProteinSearch && !matches!(name, GeneName::One(_)) {
        source.guide(protein_note(typed));
    }
    NamedGene {
        name,
        source: Some(source),
        synonyms,
        gap,
        unchecked,
    }
}

fn describe(
    typed: &GeneSymbol,
    named: Result<&[(Gene, GeneMatch)], &RequestError>,
    also: Option<&[(Gene, GeneMatch)]>,
    note: Option<String>,
    usage: NameUse,
    open: bool,
    source: &mut SourceOutcome,
) -> GeneName {
    let text = typed.as_str();
    let genes = match named {
        Ok(genes) => genes,
        Err(_) => {
            source.guide(format!(
                "HGNC could not be read to check whether {text} is another name of a gene; this \
                 answer is for {text} as typed."
            ));
            return GeneName::Failed;
        }
    };
    match (genes, note) {
        ([], Some(note)) => {
            source.guide(format!("{note} This answer is for {text} as typed."));
            GeneName::Unknown
        }
        ([], None) => {
            source.guide(format!(
                "HGNC names no current gene {text}; this answer is for {text} as typed."
            ));
            GeneName::Unknown
        }
        ([(gene, matched)], note) if usage == NameUse::ProteinSearch && !open => {
            let mut facts: Vec<String> = note.into_iter().collect();
            if facts.is_empty() && text != gene.symbol.as_str() {
                facts.push(super::resolve::name_fact(text, gene, matched));
            }
            facts.extend(also.and_then(|others| super::resolve::also_fact(gene, others)));
            if !facts.is_empty() {
                facts.push(protein_note(&gene.symbol));
                source.guide(facts.join(". "));
            }
            one_or_several(genes)
        }
        (_, Some(note)) => {
            source.guide(note);
            one_or_several(genes)
        }
        ([(gene, _)], None) => {
            let note = super::named_note(text, genes);
            let also = also.and_then(|others| super::also_note(gene, others, false));
            for note in note.into_iter().chain(also) {
                source.guide(note);
            }
            one_or_several(genes)
        }
        (_, None) => {
            source.guide(several_note(text, genes));
            one_or_several(genes)
        }
    }
}

/// The other genes a typed approved symbol is also an alias or previous symbol of (1430); a
/// failed read leaves the name unsettled, as any failed HGNC read does. A protein search shows
/// those genes' proteins too, so it names them however the symbol was reached.
fn also(
    leg: &Leg<'_>,
    text: &str,
    named: &mut Result<Vec<(Gene, GeneMatch)>, RequestError>,
    usage: NameUse,
) -> Option<Vec<(Gene, GeneMatch)>> {
    let gene = match named.as_deref() {
        Ok([(gene, matched)])
            if usage == NameUse::ProteinSearch
                || matched.kind == MatchKind::Symbol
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

/// The source that left a name unsettled, and why when it failed.
pub(crate) type Gap = (Source, Option<biomcp_types::Reason>);

/// What UniProt's exact gene names, or another spelling, say of a name HGNC does not list.
#[derive(Default)]
pub(crate) struct Unlisted {
    /// The genes to offer. One is the answer unless the name is `open`.
    pub(crate) genes: Vec<(Gene, GeneMatch)>,
    /// Another gene may carry the name, so no gene is chosen, however few are offered.
    pub(crate) open: bool,
    /// What the reply says of the name on HGNC's row.
    pub(crate) note: Option<String>,
    /// What UniProt's exact names did not settle, for its own row.
    pub(crate) unsettled: Vec<String>,
    /// Says that UniProt is switched off, for HGNC's row.
    pub(crate) unchecked: Option<String>,
    pub(crate) error: Option<(Source, RequestError)>,
    pub(crate) problems: Vec<biomcp_types::Problem>,
}

impl Unlisted {
    /// The gap that leaves the reply `partial` when the name is not settled.
    pub(crate) fn gap(&self) -> Option<Gap> {
        if self.unsettled.is_empty() && self.unchecked.is_none() {
            return None;
        }
        Some(
            self.error
                .map_or((Source::UniProt, None), |(source, error)| {
                    (source, status::reason(error))
                }),
        )
    }

    fn leave_open(&mut self, why: String) {
        self.open = true;
        self.unsettled.push(why);
    }
}

/// Read a name HGNC does not list through UniProt's exact names, then in another spelling. Only
/// a current, whole and readable read that finds nothing, or a source the caller switched off,
/// lets another spelling be tried (1675).
pub(crate) fn fallback(hgnc: &Leg<'_>, uniprot: &Leg<'_>, text: &str, usage: NameUse) -> Unlisted {
    let mut out = Unlisted::default();
    // Free text is no gene name UniProt could hold, unless another spelling of it is one.
    if text.parse::<GeneSymbol>().is_err()
        && (usage == NameUse::ExactOnly || matches!(respelled(hgnc, text), Ok(None)))
    {
        return out;
    }
    if uniprot.disabled_source(Source::UniProt) {
        out.unchecked = Some(format!(
            "UniProt's exact gene names were not checked for {text} because the source is \
             switched off."
        ));
        out.error = Some((
            Source::UniProt,
            biomcp_fetch::SourceError::disabled(Source::UniProt).into(),
        ));
    } else {
        exact_names(hgnc, uniprot, text, &mut out);
    }
    if !out.genes.is_empty() {
        out.note = Some(match (usage, out.genes.as_slice()) {
            _ if out.open => open_note(text, &out.genes),
            (NameUse::ProteinSearch, [(gene, _)]) => format!(
                "UniProt lists {text} as a gene-name synonym of {}",
                gene.symbol
            ),
            _ => synonym_note(text, &out.genes),
        });
        return out;
    }
    if !out.open && usage != NameUse::ExactOnly {
        match respelled(hgnc, text) {
            Ok(Some((form, genes))) => {
                out.note = Some(match (usage, genes.as_slice()) {
                    (NameUse::ProteinSearch, [(gene, _)]) => format!(
                        "HGNC does not list {text}. Spelled {form}, it names {}",
                        gene.symbol
                    ),
                    _ => respelled_note(text, &form, &genes),
                });
                out.genes = genes;
                return out;
            }
            Ok(None) => {}
            Err(error) => {
                out.leave_open(format!(
                    "HGNC could not be read for another spelling of {text}."
                ));
                out.error = Some((Source::Hgnc, error));
            }
        }
    }
    if out.gap().is_some() {
        out.note = Some(format!(
            "HGNC does not list {text}, and whether it is another name of a gene is not settled."
        ));
    }
    out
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
fn respelled_note(text: &str, form: &str, genes: &[(Gene, GeneMatch)]) -> String {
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

/// The current HGNC genes that UniProt's reviewed human entries give the name to, synonyms
/// included, for a name HGNC itself does not list (PM, 2026-12-08: HER1). An entry can hold
/// several genes; only the one that carries the name counts, by its own symbol (1675).
fn exact_names(hgnc_leg: &Leg<'_>, uniprot_leg: &Leg<'_>, text: &str, out: &mut Unlisted) {
    let read = uniprot::gene_name(uniprot_leg, text);
    out.problems = read.problems;
    if let Some(error) = read.gap {
        out.leave_open(format!(
            "UniProt's gene names could not be read in full to check {text}."
        ));
        out.error = Some((Source::UniProt, error));
    }
    for found in read.genes {
        let Some(primary) = found.symbol else {
            out.leave_open(format!(
                "UniProt record {} lists {text} for a gene it gives no symbol, so that gene \
                 could not be matched in HGNC.",
                found.record
            ));
            continue;
        };
        let rows = match hgnc::lookup(hgnc_leg, Find::Exact(KeyKind::Symbol, primary.as_str())) {
            Ok(rows) => rows,
            Err(error) => {
                out.genes.clear();
                out.leave_open(format!(
                    "HGNC could not be read to match {primary}, a gene UniProt gives the name \
                     {text}."
                ));
                out.error = Some((Source::Hgnc, error));
                return;
            }
        };
        let gene = rows
            .value
            .into_iter()
            .find(|gene| gene.symbol.as_str().eq_ignore_ascii_case(primary.as_str()));
        match gene {
            None => out.leave_open(format!(
                "UniProt record {} gives the name {text} to {primary}, which HGNC does not list \
                 as an approved symbol.",
                found.record
            )),
            Some(gene)
                if out
                    .genes
                    .iter()
                    .any(|(seen, _)| seen.hgnc_id == gene.hgnc_id) => {}
            // HGNC lists no such alias, and biodata has no UniProt-synonym kind: the match is
            // what HGNC matched, the symbol UniProt gave; the notice says where it came from.
            Some(gene) => out
                .genes
                .push((gene, GeneMatch::new(MatchKind::Symbol, primary))),
        }
    }
    if read.stale {
        // An old copy can still show a gene that carries the name, never that none does.
        let why = format!(
            "UniProt's gene names for {text} come from an older copy that could not be refreshed."
        );
        if out.genes.is_empty() {
            out.leave_open(why);
        } else {
            out.unsettled.push(why);
        }
    }
}

/// Offer the genes of a name that another gene may also carry.
fn open_note(text: &str, genes: &[(Gene, GeneMatch)]) -> String {
    let symbols: Vec<&str> = genes.iter().map(|(gene, _)| gene.symbol.as_str()).collect();
    format!(
        "HGNC does not list {text}; UniProt lists it as a gene-name synonym of {}, but whether \
         another gene carries it is not settled, so none is chosen; ask again with {}.",
        symbols.join(", "),
        if symbols.len() == 1 {
            "that symbol"
        } else {
            "one of them"
        }
    )
}

/// Say that a name came from UniProt's gene-name synonyms, not from HGNC.
fn synonym_note(text: &str, genes: &[(Gene, GeneMatch)]) -> String {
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
