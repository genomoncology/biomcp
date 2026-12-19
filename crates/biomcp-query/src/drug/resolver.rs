//! One drug-name resolver (1420): a typed name means the record `get drug` opens for it, and a
//! search widens with that record's names, whichever of the drug's names was typed. One
//! phrase request finds the structure that states the name; only a name that several
//! structures state, or that too many rows state to read at once, needs get drug's ranking;
//! a molecule and its own salt forms count as one structure, the molecule (1442).
//! A salt or ester form resolves to its base molecule, so a brand that names the salt, such as
//! Plavix for clopidogrel bisulfate, searches the molecule's names. The phrase request is read
//! once: when the record is not settled, its own names answer, as before 1420.
use super::search_names::{
    Found, FoundCombination, FoundNames, GUESSED, NAME_ROWS, phrase_found, with_other_names,
};
use crate::{Ctx, Outcome};
use biodata::Text;
use biomcp_types::{DrugGet, DrugSource, Reason, ReplyData, SourceState, Status};

/// The record for the typed name and its names, and why, when the record read did not finish
/// (it ran out of time or a source failed), the names are the phrase request's guess.
/// Every read, the base molecule's included, shares one budget: `cx.budget` from the start, so
/// the lookup ends within `drug_name_lookup_seconds` however many reads a name takes.
pub(super) fn record(
    cx: &Ctx<'_>,
    input: &Text,
    out: &mut Outcome,
) -> (Found, Option<&'static str>) {
    let deadline = super::resolve::lookup_deadline(cx);
    let left = || super::resolve::within(cx, deadline.remaining());
    let read = phrase_read(&left(), input);
    let stated = structure(&read);
    match &read.result {
        Ok(mapped) if mapped.refusals != biomcp_adapters::Refusal::Refused => {
            let single_structure = matches!(stated, Stated::One(_) | Stated::Molecule(_));
            let mut problems = mapped.problems.clone();
            match super::ingredients::classify(
                &mapped.value,
                input,
                single_structure,
                &mut problems,
            ) {
                super::ingredients::PageIngredients::Combination { ingredients, names } => {
                    let carried = super::components(cx, &read.parent, false, false);
                    let evidence = std::iter::once(read.parent).chain(carried).collect();
                    return (
                        Found::Combination(FoundCombination {
                            ingredients,
                            names,
                            evidence,
                            problems,
                        }),
                        None,
                    );
                }
                super::ingredients::PageIngredients::MultipleSets => {
                    let carried = super::components(cx, &read.parent, false, false);
                    let evidence = std::iter::once(read.parent).chain(carried).collect();
                    return (Found::MultipleSets(evidence), None);
                }
                super::ingredients::PageIngredients::Single
                | super::ingredients::PageIngredients::Unstated => {}
            }
        }
        Ok(_) => {}
        Err(_) => return (phrase_found(cx, read), None),
    }
    let (asked, one) = match stated {
        Stated::One(key) => (key, true),
        // The molecule's record is the one get drug reaches for the name through the salt form,
        // so its own names answer, as they do on that path (1442).
        Stated::Molecule(key) => (key, false),
        Stated::Several => (input.clone(), false),
        // A name no row states, or a request that failed, is answered by the phrase read.
        Stated::None => return (phrase_found(cx, read), None),
    };
    match settle(&left, &asked, input, out, true) {
        // One structure: the names its record's own row and its product rows state join the
        // record's, so a brand only a product row states, such as Ozempic for semaglutide, is
        // still searched. Another record of the same skeleton is another drug, as racepinephrine
        // is beside epinephrine, so its names stay out (1420 review).
        Settled::Names(found) if one => {
            let rows = phrase_found(cx, read.of_record(asked.as_str()));
            (joined(found, rows), None)
        }
        Settled::Names(found) => (found, None),
        Settled::Open { unfinished } => (phrase_found(cx, read), unfinished),
    }
}

/// The record's names, then each name the phrase read's rows add.
fn joined(record: Found, rows: Found) -> Found {
    match (record, rows) {
        (
            Found::Names(FoundNames {
                mut names,
                preferred,
                mut official,
                record,
                evidence,
                problems,
                scope,
            }),
            Found::Names(FoundNames {
                names: more,
                official: more_official,
                ..
            }),
        ) => {
            for name in more {
                if !names
                    .iter()
                    .any(|known| biomcp_types::same_spelling(known.as_str(), name.as_str()))
                {
                    names.push(name);
                }
            }
            for name in more_official {
                if !official
                    .iter()
                    .any(|known| known.eq_ignore_ascii_case(&name))
                {
                    official.push(name);
                }
            }
            Found::Names(FoundNames {
                names,
                preferred,
                official,
                record,
                evidence,
                problems,
                scope,
            })
        }
        (record, _) => record,
    }
}

/// Why names came from the fallback: get drug's record read failed (1420 review).
pub(super) const UNREAD: &str = "name lookup failed";
/// Why names came from the fallback: the caller disabled MyChem, which holds get drug's
/// record (1416).
pub(super) const DISABLED: &str = "drug record source is disabled";
/// Why names came from the fallback in a replay: the record read has no recorded reply. Only
/// replay reaches this, and the case runner fails any step whose reply says it, so a recorded
/// case cannot pass on the fallback's names unnoticed (1420 review).
const UNRECORDED: &str = "name lookup has no recorded record read";

/// Whether a lookup notice says its names are the fallback's guess.
pub(crate) fn guessed(message: &str) -> bool {
    [GUESSED, UNREAD, UNRECORDED, DISABLED]
        .iter()
        .any(|why| message.contains(why))
}

/// The source reason a fallback note stands for.
pub(super) fn guess_reason(note: &str) -> Reason {
    match note {
        GUESSED => Reason::DeadlineExceeded,
        UNRECORDED => Reason::ReplayMiss,
        DISABLED => Reason::Disabled,
        _ => Reason::Unavailable,
    }
}

/// What a lookup notice adds when its names are the fallback's guess, so every page says why.
pub(super) fn guess_note(guessed: Option<&str>) -> String {
    guessed.map_or_else(String::new, |note| {
        format!(
            " The {note}: these are the names this source states for the typed name, and the \
             drug's other names may be missing."
        )
    })
}

/// What the get-drug read settled.
enum Settled {
    /// The record's names.
    Names(Found),
    /// No settled record; why, when the read did not finish.
    Open { unfinished: Option<&'static str> },
}

fn settle<'a>(
    left: &dyn Fn() -> Ctx<'a>,
    asked: &Text,
    input: &Text,
    out: &mut Outcome,
    salt: bool,
) -> Settled {
    let cx = &left();
    let Some(query) = crate::next::checked(
        DrugGet::named(asked.clone(), DrugSource::Mychem),
        DrugSource::Mychem.source(),
        &mut out.problems,
    ) else {
        return Settled::Open { unfinished: None };
    };
    // A structure's key is read as the native record it names; only a name goes through get
    // drug's name ranking. Reading an InChIKey as a name found no record, so every one-structure
    // name fell back to the phrase read's names (1420 review).
    let found = super::get(cx, &query);
    // A read that ran out of time or failed leaves the record unsettled, not absent: the
    // phrase read's names are then a guess, and the search says partial (1420 review).
    // The shared deadline itself says a read ran out of time, however the read reports it.
    let unfinished =
        why_unfinished(&found.sources).or_else(|| left().budget.is_zero().then_some(GUESSED));
    // A replay missing any of the record read's replies has not shown what get drug opens.
    if unfinished == Some(UNRECORDED) {
        return Settled::Open { unfinished };
    }
    let ReplyData::DrugCard {
        body: Some(card), ..
    } = &found.body
    else {
        return Settled::Open { unfinished };
    };
    if found.status() != Status::Complete {
        // A record get drug could not settle is left to the phrase read, which says when the
        // name fits several drugs.
        return Settled::Open { unfinished };
    }
    let names = super::aliases::names(card);
    // A record of a salt form names it so in its own name or its first-ranked names, as
    // Coumadin's record does with "Warfarin sodium".
    let base = card
        .header
        .name
        .iter()
        .chain(card.official_names.iter())
        // Only the first-ranked name: a later synonym may be another drug's salt, as
        // polyestradiol phosphate is among estradiol's names (1420, the 1411 brand pairs).
        .chain(names.first().copied())
        .find_map(molecule)
        .filter(|base| {
            // A base record that lists its salts as synonyms is already the molecule.
            card.header
                .name
                .as_ref()
                .is_none_or(|own| !biomcp_types::same_spelling(own.as_str(), base.as_str()))
        });
    if salt
        && let Some(base) = base
        && let Some(based) = based(left, base, input, out)
    {
        return based;
    }
    let preferred = names
        .first()
        .map(|name| name.to_string())
        .into_iter()
        .collect();
    let mut names: Vec<Text> = names.into_iter().cloned().collect();
    for brand in bracketed_brands(&names, card.header.name.as_ref()) {
        if !names
            .iter()
            .any(|name| biomcp_types::same_spelling(name.as_str(), brand.as_str()))
        {
            names.push(brand);
        }
    }
    let official = card.official_names.iter().map(Text::to_string).collect();
    let record = card.header.id.to_string();
    let found = with_other_names(
        (names, preferred, official),
        input,
        record,
        found.sources,
        found.problems,
    );
    if matches!(found, Found::Names { .. }) {
        Settled::Names(found)
    } else {
        Settled::Open { unfinished: None }
    }
}

/// The base molecule's record for a salt record, or why its read did not finish; `None` when
/// the base was read and not found, so the salt record's names stand in.
fn based<'a>(
    left: &dyn Fn() -> Ctx<'a>,
    base: Text,
    input: &Text,
    out: &mut Outcome,
) -> Option<Settled> {
    let read = phrase_read(&left(), &base);
    if let Some(why) = why_unfinished(std::slice::from_ref(&read.parent)) {
        return Some(Settled::Open {
            unfinished: Some(why),
        });
    }
    let asked = match structure(&read) {
        Stated::One(key) | Stated::Molecule(key) => key,
        Stated::Several => base,
        Stated::None => return None,
    };
    match settle(left, &asked, input, out, false) {
        Settled::Open { unfinished: None } => None,
        settled => Some(settled),
    }
}

/// The brands a record states only with its own name in brackets, as semaglutide's
/// "Ozempic (injectable semaglutide)": the bracket names this drug, so the brand alone is this
/// drug's name, and a search that skips bracketed names still searches it (1420 review).
fn bracketed_brands(names: &[Text], own: Option<&Text>) -> Vec<Text> {
    let Some(own) = own.map(|own| own.as_str().to_lowercase()) else {
        return Vec::new();
    };
    names
        .iter()
        .filter_map(|name| {
            let (brand, qualifier) = name.as_str().split_once(" (")?;
            let qualifier = qualifier.strip_suffix(')')?.to_lowercase();
            let names_own = qualifier
                .split(|c: char| !c.is_alphanumeric() && c != '-')
                .collect::<Vec<_>>()
                .windows(own.split(' ').count())
                .any(|words| words.join(" ") == own);
            // A bracket naming another drug too is a combination product's, not this drug's.
            let combined = [" and ", " with ", "/", "+", ","]
                .iter()
                .any(|joint| qualifier.contains(joint));
            (names_own && !combined && !brand.contains(['(', ')']))
                .then(|| Text::new(brand.trim()).ok())?
        })
        .collect()
}

/// Why a read left the record unsettled: it ran out of time, or a source failed.
fn why_unfinished(rows: &[biomcp_types::SourceOutcome]) -> Option<&'static str> {
    let reason = |reason| rows.iter().any(|row| row.reason == Some(reason));
    if reason(Reason::DeadlineExceeded) {
        Some(GUESSED)
    } else if reason(Reason::ReplayMiss) {
        Some(UNRECORDED)
    } else {
        rows.iter()
            .any(|row| row.state == SourceState::Failed)
            .then_some(UNREAD)
    }
}

/// The base molecule's name of a name given as a salt or ester form.
fn molecule(own: &Text) -> Option<Text> {
    super::search_names::salt_base(own.as_str()).and_then(|base| Text::new(base).ok())
}

/// What one phrase request says about the structures stating a name.
enum Stated {
    /// One structure states it: its MyChem key.
    One(Text),
    /// One molecule and its salt or ester forms state it, as melphalan flufenamide and its
    /// hydrochloride state Pepaxto: the molecule's MyChem key.
    Molecule(Text),
    /// Several structures state it, or more rows than one page, so get drug's ranking decides.
    Several,
    /// No row states it, or the request failed.
    None,
}

fn structure(read: &PhraseRead) -> Stated {
    let Ok(page) = &read.result else {
        return Stated::None;
    };
    if page.refusals == biomcp_adapters::Refusal::Refused {
        return Stated::None;
    }
    if u64::from(page.value.received) != page.value.total {
        return Stated::Several;
    }
    let rows = || {
        page.value
            .records
            .iter()
            .filter(|row| row.structure().is_some())
    };
    let structures: std::collections::BTreeSet<_> =
        rows().filter_map(|row| row.structure()).collect();
    match (structures.len(), rows().next()) {
        (0, _) | (_, None) => Stated::None,
        (1, Some(row)) => Text::new(row.id()).map_or(Stated::None, Stated::One),
        _ => salt_family(rows()).map_or(Stated::Several, |key| {
            Text::new(key).map_or(Stated::Several, Stated::Molecule)
        }),
    }
}

/// The molecule's key when the rows are one molecule and salt or ester forms of it, each named
/// so: every other structure's main name is a salt form of the molecule's main name. A salt
/// record resolves to its molecule anyway (`based`), so reaching the molecule through get drug's
/// ranking and the salt's record only spends MyChem's paced reads on what this one read already
/// states: eight reads for Pepaxto, more than its share of the lookup fits (1442). Only main
/// names count, as for the salt rule: a synonym may be another drug's salt (1420).
fn salt_family<'a>(
    rows: impl Iterator<Item = &'a biomcp_adapters::mychem::NameRecord>,
) -> Option<&'a str> {
    let (forms, bases): (Vec<_>, Vec<_>) = rows.partition(|row| {
        row.preferred()
            .iter()
            .any(|name| super::search_names::salt_base(name).is_some())
    });
    let base = *bases.first()?;
    let one_base = bases.iter().all(|row| row.structure() == base.structure());
    let own = |name: &str| {
        base.preferred()
            .iter()
            .any(|main| biomcp_types::DrugNameMatch::same_identity(main, name))
    };
    let of_base = forms.iter().all(|row| {
        row.preferred()
            .iter()
            .all(|name| super::search_names::salt_base(name).is_some_and(own))
    });
    (one_base && of_base).then_some(base.id())
}

/// One phrase request for the rows stating a name, and its source row.
pub(super) struct PhraseRead {
    pub(super) input: Text,
    pub(super) result: Result<
        biomcp_adapters::Mapped<biomcp_adapters::mychem::NamePage>,
        biomcp_fetch::RequestError,
    >,
    pub(super) parent: biomcp_types::SourceOutcome,
}

impl PhraseRead {
    /// Only the rows of one record and the product rows, which describe no structure.
    fn of_record(mut self, key: &str) -> Self {
        if let Ok(page) = &mut self.result {
            page.value
                .records
                .retain(|row| row.id() == key || row.structure().is_none());
        }
        self
    }
}

pub(super) fn phrase_read(cx: &Ctx<'_>, input: &Text) -> PhraseRead {
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::mychem::SPEC, command.deadline())
        .fresh(cx.fresh);
    let result = biomcp_adapters::mychem::name_records(&leg, input.as_str(), NAME_ROWS);
    let error = result.as_ref().err().copied();
    let remaining = leg.command_remaining();
    let parent = crate::status::source(DrugSource::Mychem.source(), leg.finish(), error);
    command.finish(remaining);
    PhraseRead {
        input: input.clone(),
        result,
        parent,
    }
}
