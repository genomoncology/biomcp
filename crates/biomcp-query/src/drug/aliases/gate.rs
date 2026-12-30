//! Qualify a drug reply without replacing its source records. Keep substance
//! matches intact and identify the coverage of products with several ingredients.
mod identity;
mod settlement;
use super::{name_evidence::Evidence, named_get::notice};
use crate::drug::{resolve, search_names::salt_base};
use crate::{Ctx, Outcome, status};
use biodata::Text;
use biomcp_types::{
    DrugGet, DrugNameMatch, DrugSearch, DrugSource, Paged, ReplyData, Request, SourceState, Status,
    StepKind,
};
use identity::{Identity, Lookup, Record};
use settlement::identify;
pub(super) use settlement::retry;

pub(super) fn by_drug(source: DrugSource) -> bool {
    matches!(
        source,
        DrugSource::Mychem
            | DrugSource::Chembl
            | DrugSource::Opentargets
            | DrugSource::Civic
            | DrugSource::WhoPq
            | DrugSource::WhoEml
            | DrugSource::Ddinter
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::drug) enum Basis {
    Own,
    Current,
    Missing,
    Line,
    Incomplete,
    Description,
    Unavailable,
}

/// The same evidence travels with a retry, including when it found zero rows.
#[derive(Clone, Debug)]
pub(crate) struct Name {
    input: Text,
    basis: Basis,
    ingredients: Vec<String>,
    asked: Option<Text>,
    resolved: std::collections::BTreeMap<String, Record>,
    choices: std::collections::BTreeMap<String, Vec<Record>>,
    pub(super) failed: bool,
}

impl Name {
    // The listing distinguishes a PEG-only product from the formulation
    // containing extra ingredients. A plain substance name has no such evidence.
    pub(in crate::drug) fn verified_peg(&self, typed: &Text) -> bool {
        self.input == *typed
            && self.basis == Basis::Current
            && matches!(self.ingredients.as_slice(),[part] if part == "polyethylene glycol 3350" && !part.eq_ignore_ascii_case(typed.as_str()))
    }

    fn visible(&self) -> &[String] {
        match self.basis {
            Basis::Line => self
                .ingredients
                .get(..LINE_LIMIT)
                .unwrap_or(&self.ingredients),
            _ => &self.ingredients,
        }
    }

    pub(super) fn has_choices(&self) -> bool {
        !self.choices.is_empty()
    }

    fn terms(&self, part: &str, fallback: &str) -> Vec<String> {
        if let Some(rows) = self.choices.get(part) {
            return rows.iter().map(Record::term).collect();
        }
        vec![
            self.resolved
                .get(part)
                .map(Record::term)
                .unwrap_or_else(|| fallback.to_owned()),
        ]
    }

    fn unknown(&self) -> bool {
        self.basis == Basis::Missing && self.ingredients.is_empty()
    }

    // Both alias and ingredient retries retain the actual query on the page.
    // A second drug named in a hit was not itself searched.
    fn searched_ingredient(&self, body: &ReplyData, has_records: bool) -> Option<(usize, Text)> {
        if !has_records || self.ingredients.len() < 2 || self.basis == Basis::Line {
            return None;
        }
        let term = match body {
            ReplyData::DrugPage { query, .. } | ReplyData::DrugWhoPage { query, .. } => {
                query.query()?
            }
            _ => return None,
        };
        if *term == self.input {
            return None;
        }
        let index = self.ingredients.iter().position(|part| {
            self.resolved
                .get(part)
                .is_some_and(|record| record.name.eq_ignore_ascii_case(term.as_str()))
                || DrugNameMatch::generic_name(part, term.as_str())
                || DrugNameMatch::generic_name(term.as_str(), part)
        });
        let index = index.or_else(|| (self.asked.as_ref() == Some(term)).then_some(0))?;
        Some((index, term.clone()))
    }

    /// Substance identity ends the question before any product request.
    /// Only a successful check can leave a prior product hit unqualified.
    pub(in crate::drug) fn settle(
        input: &Text,
        substance: bool,
        existing: bool,
        product: impl FnOnce() -> Self,
    ) -> Self {
        if substance {
            return Self::own(input);
        }
        let name = product();
        if existing
            && !name.has_choices()
            && name.ingredients.len() <= 1
            && matches!(
                name.basis,
                Basis::Missing | Basis::Current | Basis::Incomplete
            )
        {
            Self::own(input)
        } else {
            name
        }
    }

    pub(in crate::drug) fn own(input: &Text) -> Self {
        Self::new(input, Basis::Own, Vec::new())
    }

    pub(in crate::drug) fn new(input: &Text, basis: Basis, ingredients: Vec<String>) -> Self {
        Self {
            input: input.clone(),
            basis,
            ingredients,
            asked: None,
            resolved: Default::default(),
            choices: Default::default(),
            failed: false,
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::drug) enum Question<'a> {
    Get(&'a DrugGet),
    Partner(&'a DrugGet),
    Search(&'a DrugSearch),
}
impl Question<'_> {
    fn source(self) -> DrugSource {
        match self {
            Self::Get(q) | Self::Partner(q) => q.source(),
            Self::Search(q) => q.source(),
        }
    }
    fn call(self, name: Text) -> Result<Request, biomcp_types::QueryInvalid> {
        match self {
            Self::Get(q) | Self::Partner(q) => q
                .for_ingredient(name, matches!(self, Self::Partner(_)))
                .map(Request::GetDrug),
            Self::Search(q) => Ok(Request::SearchDrug(q.with_name(name).restart())),
        }
    }
    fn records(self, out: &mut Outcome) -> Vec<Record> {
        let partner = matches!(self, Self::Partner(_));
        match &mut out.body {
            ReplyData::DrugPage {
                body: Some(page), ..
            } => page.items.iter().filter_map(Record::header).collect(),
            ReplyData::DrugWhoPage {
                body: Some(page), ..
            } => page
                .items
                .iter()
                .map(|r| Record {
                    id: None,
                    others: Vec::new(),
                    name: r.inn_dosage_form_strength.to_string(),
                })
                .collect(),
            ReplyData::DrugInteractions {
                body: Some(body), ..
            } if partner => body.partners.iter().filter_map(Record::header).collect(),
            _ if partner => Vec::new(),
            _ => resolve::header_mut(&mut out.body)
                .and_then(|h| Record::header(h))
                .into_iter()
                .collect(),
        }
    }
}

/// Apply the question's scope to each section, with the original selectors.
/// A direct primary name never needs a second read.
pub(crate) fn finish_names(
    cx: &Ctx<'_>,
    gets: &[DrugGet],
    search: Option<&DrugSearch>,
    outs: &mut [Outcome],
) {
    for (query, out) in gets.iter().zip(outs.iter_mut()) {
        if crate::drug::ddinter::offer_forms(cx, query, out) {
            // The ranked pair notices replace the generic list of other forms.
            for name in &mut out.drug_names {
                for record in name.resolved.values_mut() {
                    record.others.clear();
                }
            }
        }
    }
    finish_with(gets, search, outs, |input, question, evidence| {
        identify(cx, input, question.source(), evidence)
    });
}

pub(in crate::drug) fn finish_with(
    gets: &[DrugGet],
    search: Option<&DrugSearch>,
    outs: &mut [Outcome],
    mut lookup: impl FnMut(&Text, Question<'_>, &mut Evidence) -> Name,
) {
    if let Some(search) = search {
        if let Some(input) = search.query() {
            finish_one(&mut lookup, input, Question::Search(search), gets, outs);
        }
    } else if let Some(query) = gets.first() {
        if query.is_name() {
            finish_one(&mut lookup, query.input(), Question::Get(query), gets, outs);
        }
        if let Some(input) = query.partner()
            && !input
                .as_str()
                .parse::<biodata::DrugId>()
                .is_ok_and(|id| DrugSource::Ddinter.accepts(&id))
        {
            finish_one(&mut lookup, input, Question::Partner(query), gets, outs);
        }
    }
}

fn finish_one(
    lookup: &mut impl FnMut(&Text, Question<'_>, &mut Evidence) -> Name,
    input: &Text,
    question: Question<'_>,
    gets: &[DrugGet],
    outs: &mut [Outcome],
) {
    let Some(first) = outs.first_mut() else {
        return;
    };
    let source = question.source();
    if !by_drug(source)
        || first.status() == Status::Failed && first.drug_names.is_empty()
        || matches!(first.body, ReplyData::Usage(_))
        || !first.sources.iter().any(|r| {
            r.source == source.source() && matches!(r.state, SourceState::Ok | SourceState::Stale)
        })
    {
        return;
    }
    let records = question.records(first);
    let mut evidence = Evidence::default();
    let mut name = first
        .drug_names
        .iter()
        .find(|n| n.input == *input)
        .cloned()
        .unwrap_or_else(|| {
            let own = match &first.body {
                // Keep a refused or nameless native hit, and respect a literal ChEMBL miss.
                ReplyData::DrugPage { query, .. } if records.is_empty() => {
                    first.dropped
                        || first.page.as_ref().is_some_and(|p| p.returned > 0)
                        || source == DrugSource::Chembl && query.exact_term()
                }
                ReplyData::DrugCard {
                    body: Some(card), ..
                } if !first.drug_line && super::alias_lookup::substance_card(card, input) => true,
                _ => {
                    records
                        .iter()
                        .any(|record| matches_record(source, &record.name, input.as_str()))
                        || resolve::header_mut(&mut first.body)
                            .is_some_and(|h| h.id.to_string().eq_ignore_ascii_case(input.as_str()))
                }
            };
            Name::settle(input, own, !records.is_empty(), || {
                lookup(input, question, &mut evidence)
            })
        });
    if name.basis == Basis::Own {
        return;
    }
    if name.basis == Basis::Line {
        // Count the ingredient shown among the five choices (Advil).
        name.ingredients
            .sort_by_key(|part| shown(source, &records, part, name.resolved.get(part)).is_none());
    }
    for (index, out) in outs.iter_mut().enumerate() {
        let part = match question {
            Question::Get(_) => gets.get(index).map(Question::Get).unwrap_or(question),
            _ => question,
        };
        qualify(out, part, &name, &records, &evidence);
    }
}

const LINE_LIMIT: usize = 5;

fn line(name: &Name, covered: Option<&str>) -> String {
    let mut text = format!(
        "{} names several products in FDA's current listing.",
        name.input
    );
    if let Some(record) = covered {
        text.push_str(&format!(" This reply covers only {record}."));
    }
    let count = name.ingredients.len();
    let visible = name.visible();
    let list = if count > LINE_LIMIT {
        format!("{} and {} more", visible.join(", "), count - LINE_LIMIT)
    } else {
        resolve::listed(visible)
    };
    text.push_str(&format!(" Ingredients across the products include {list}."));
    text
}

fn scope(
    name: &Name,
    records: &[Record],
    searched: Option<(usize, Text)>,
    covered: bool,
) -> String {
    if let Some((index, term)) = searched {
        let others = name
            .ingredients
            .iter()
            .enumerate()
            .filter_map(|(i, part)| (i != index).then_some(part.as_str()))
            .collect::<Vec<_>>()
            .join(" or ");
        return format!(
            " This reply shows records found by {term}; records with only {others} are not shown."
        );
    }
    if covered {
        return String::new();
    }
    match records.first() {
        Some(first) => format!(
            " Could not tell which ingredient the record for {} covers.",
            first.name
        ),
        None if name.basis != Basis::Unavailable => {
            " No matching ingredient record is shown.".to_owned()
        }
        None => String::new(),
    }
}

fn describe_forms(text: &mut String, name: &Name) {
    for part in name.visible() {
        if let Some(choices) = name.choices.get(part) {
            let names = choices.iter().map(|r| r.name.clone()).collect::<Vec<_>>();
            text.push_str(&format!(
                " Could not tell which DDInter record covers {part}. Choose from {}.",
                resolve::listed(&names)
            ));
        } else if let Some(record) = name.resolved.get(part)
            && record.name.contains(" (")
            && !text.to_lowercase().contains(&record.name.to_lowercase())
        {
            text.push_str(&format!(" DDInter lists {part} as {}.", record.name));
        } else if part.contains(',') && !name.resolved.contains_key(part) {
            text.push_str(&format!(
                " Could not tell which DDInter record covers {part}."
            ));
        }
    }
}

fn explanation(
    name: &Name,
    covered: Option<&str>,
    records: &[Record],
    searched: Option<(usize, Text)>,
) -> String {
    let input = &name.input;
    let ingredients = &name.ingredients;
    let several = ingredients.len() > 1;
    let unknown = name.unknown();
    let empty = records.is_empty();
    let mut text = match name.basis {
        Basis::Own => return String::new(),
        Basis::Missing if unknown => format!(
            "{input} was not found under this name at the sources asked. Ask by another name or by its ingredients."
        ),
        Basis::Missing => format!("FDA's current listing has no product named {input}."),
        Basis::Line => return line(name, covered),
        Basis::Unavailable => {
            format!(
                "FDA's current listing could not be read, so other ingredients of {input} may be missing."
            )
        }
        Basis::Description => format!(
            "FDA describes {input} as one product. Its description does not establish a list of ingredients."
        ),
        Basis::Incomplete => format!(
            "FDA's current listing could not establish a single ingredient list for {input}."
        ),
        Basis::Current => String::new(),
    };
    match ingredients.as_slice() {
        [] => {
            if !unknown && covered.is_none() {
                text.push_str(" Ask by the active ingredients.");
            }
        }
        [_] if name.basis == Basis::Unavailable && covered.is_some() => (),
        [part] if name.choices.contains_key(part) && part.eq_ignore_ascii_case(input.as_str()) => {}
        [part] => {
            let read = name.asked.as_ref().map_or(part.as_str(), Text::as_str);
            let sentence = if name.basis == Basis::Description {
                format!(" Searched for {read}.")
            } else if empty && name.asked.is_some() {
                format!(" Searched for {read} as the ingredient of {input}.")
            } else {
                format!(" Read {input} as {read}.")
            };
            text.push_str(&sentence);
        }
        parts => {
            let list = resolve::listed(parts);
            if name.basis == Basis::Current {
                text.push_str(&format!("{input} is a combination product of {list}."));
            } else {
                text.push_str(&format!(" Other sources associate {input} with {list}."));
            }
            text.push_str(&scope(name, records, searched, covered.is_some()));
        }
    }
    if (several || name.basis == Basis::Unavailable)
        && let Some(record) = covered
    {
        text.push_str(&format!(" This reply covers only {record}."));
    }
    if !ingredients.is_empty() && !matches!(name.basis, Basis::Current | Basis::Unavailable) {
        text.push_str(" The same brand can contain a different drug in another country.");
    }
    if empty
        && several
        && let Some(term) = &name.asked
    {
        text.push_str(&format!(" Searched for {term}."));
    }
    text.trim().to_owned()
}

fn matches_record(source: DrugSource, record: &str, part: &str) -> bool {
    DrugNameMatch::generic_name(record, part)
        || (source == DrugSource::WhoEml && biomcp_adapters::who_eml::alternate_name(record, part))
        || (source == DrugSource::WhoPq
            && record
                .get(..part.len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(part))
            && record
                .get(part.len()..)
                .is_some_and(|tail| tail.starts_with([' ', '/'])))
        || salt_base(record).is_some_and(|base| DrugNameMatch::same_identity(base, part))
}

fn shown(
    source: DrugSource,
    records: &[Record],
    part: &str,
    resolved: Option<&Record>,
) -> Option<String> {
    if source == DrugSource::Ddinter {
        let id = resolved?.id.as_ref()?;
        return records
            .iter()
            .find(|r| r.id.as_ref() == Some(id))
            .map(|r| r.name.clone());
    }
    match identity::resolve(Lookup::Page(source, records), part) {
        Identity::Found(record) => Some(record.name),
        _ => None,
    }
}

/// The single decision about status, explanation and next calls. The native
/// answer can already be incomplete for other reasons. Never promote it.
fn qualify(
    out: &mut Outcome,
    q: Question<'_>,
    name: &Name,
    records: &[Record],
    evidence: &Evidence,
) {
    let selected = q.source();
    let source = selected.source();
    let several = name.ingredients.len() > 1;
    let line = name.basis == Basis::Line;
    let partial = !name.unknown()
        && (name.basis != Basis::Current || several || name.failed || name.has_choices());
    let searched = name.searched_ingredient(&out.body, !records.is_empty());
    let mut covered = Vec::new();
    let mut calls = Vec::new();
    let mut offered = std::collections::BTreeSet::new();
    for (i, part) in name.visible().iter().enumerate() {
        // A synonym retry can open the first ingredient under another
        // main name (albuterol and salbutamol).
        let asked = name.asked.as_ref().map(Text::as_str).filter(|_| i == 0);
        if let Some((index, _)) = &searched {
            if i == *index {
                continue;
            }
        } else if let Some(found) = shown(selected, records, part, name.resolved.get(part))
            .or_else(|| asked.and_then(|term| shown(selected, records, term, None)))
        {
            covered.push(found);
            if several && !line {
                continue;
            }
        }
        let fallback = if several { part } else { asked.unwrap_or(part) };
        for term in name.terms(part, fallback) {
            if partial
                && (matches!(q, Question::Search(_)) || !term.contains(','))
                && !term.eq_ignore_ascii_case(name.input.as_str())
                && offered.insert(term.to_lowercase())
                && let Some(term) =
                    crate::next::checked(Text::new(&term), source, &mut out.problems)
                && let Some(call) = crate::next::checked(q.call(term), source, &mut out.problems)
            {
                calls.push(crate::next::Step::run(
                    StepKind::Disambiguate,
                    &[source],
                    call,
                    false,
                ));
            }
        }
    }
    if several
        && name.basis == Basis::Current
        && !name.failed
        && covered.len() == name.ingredients.len()
    {
        if selected == DrugSource::Ddinter {
            together(out, name, records);
        }
        return;
    }
    evidence.append(out, selected);
    if name.basis == Basis::Unavailable
        && name.ingredients.is_empty()
        && let [only] = records
    {
        covered.push(only.name.clone());
    }
    out.next.splice(..0, calls);
    let record = (!covered.is_empty()).then(|| resolve::listed(&covered));
    let mut text = explanation(name, record.as_deref(), records, searched);
    if selected == DrugSource::Ddinter && name.basis != Basis::Description {
        describe_forms(&mut text, name);
        text = text.trim().to_owned();
    }
    apply_notice(out, selected, text, partial);
    if selected == DrugSource::Ddinter {
        separate_forms(out, name, records);
    }
}

fn together(out: &mut Outcome, name: &Name, records: &[Record]) {
    if let [record] = records {
        let list = resolve::listed(&name.ingredients);
        notice(
            out,
            DrugSource::Ddinter,
            format!(
                "DDInter lists the ingredients of {} ({list}) together under {}.",
                name.input, record.name
            ),
        );
    }
}

// A different formulation can have Major partners missing from the
// selected record. Keep the distinction separate from the name reading.
fn separate_forms(out: &mut Outcome, name: &Name, records: &[Record]) {
    for record in records {
        if let Some(picked) = name
            .resolved
            .values()
            .find(|r| r.id == record.id && !r.others.is_empty())
        {
            notice(
                out,
                DrugSource::Ddinter,
                format!(
                    "DDInter lists {} separately from {}.",
                    resolve::listed(&picked.others),
                    picked.name
                ),
            );
        }
    }
}

fn apply_notice(out: &mut Outcome, selected: DrugSource, text: String, partial: bool) {
    let source = selected.source();
    if let Some(index) = out.sources.iter().position(|row| row.source == source) {
        let position = out.sources.get(index).map_or(0, |row| row.notices.len());
        notice(out, selected, text);
        if partial {
            status::item(out, true, false, true);
            crate::drug::search_names::unfinished(out, source, index, position);
        }
    } else if partial && out.status() != Status::Failed {
        status::item(out, true, false, true);
    }
}
