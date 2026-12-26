//! Read candidate names from other sources and try each unique, literal alias.
use super::name_evidence::Evidence;
use crate::drug::resolve::{lookup_deadline, within};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::ema;
use biomcp_types::{
    DrugCard, DrugGet, DrugSource, Reason, ReplyData, SourceNotice, SourceState, SourceStatus,
};

/// One other source's record for a name, with the names it states.
pub(super) struct Stated {
    pub(super) source: DrugSource,
    pub(super) id: DrugId,
    names: Vec<Text>,
    /// Preferred and official names, even when the typed term displaced them.
    own: Vec<String>,
    /// The source holds more than one record for the name.
    pub(super) ambiguous: bool,
}
impl Stated {
    pub(super) fn new(source: DrugSource, id: DrugId, names: Vec<Text>, ambiguous: bool) -> Self {
        Self {
            source,
            id,
            own: names.first().map(Text::to_string).into_iter().collect(),
            names,
            ambiguous,
        }
    }

    /// The source's main name, ahead of any alternate names.
    pub(super) fn preferred(&self) -> Option<&Text> {
        self.names.first()
    }

    /// All names stated by this source record, preferred name first.
    pub(super) fn names(&self) -> &[Text] {
        &self.names
    }

    fn card(card: &DrugCard) -> Self {
        Self {
            source: card.header.source(),
            id: card.header.id.clone(),
            names: names(card).into_iter().cloned().collect(),
            own: card
                .header
                .name
                .iter()
                .chain(card.official_names.iter())
                .map(Text::to_string)
                .collect(),
            ambiguous: card
                .header
                .name_resolution
                .as_ref()
                .is_none_or(|r| r.total != 1),
        }
    }
    /// The record states a name for veterinary use, as ChEMBL's "Carprofen for veterinary use".
    pub(super) fn veterinary(&self) -> bool {
        self.names.iter().any(|name| {
            name.as_str()
                .split(|c: char| !c.is_alphanumeric())
                .any(|word| word.eq_ignore_ascii_case("veterinary"))
        })
    }
    /// The record states the name itself, ignoring letter case.
    pub(super) fn literal(&self, input: &Text) -> bool {
        self.names
            .iter()
            .any(|name| biomcp_types::DrugNameMatch::same_identity(name.as_str(), input.as_str()))
    }
}

/// Try each exact name another source states for `input`; the caller adds the evidence to
/// what `attempt` found. ChEMBL's record is read from MyChem's copy of ChEMBL, so a stalled
/// ChEMBL API never holds the search.
pub(super) fn with_aliases<T>(
    cx: &Ctx<'_>,
    input: &Text,
    selected: DrugSource,
    retry: Retry<'_>,
    mut attempt: impl FnMut(&Stated, &Text, &mut Evidence) -> Option<T>,
) -> (Option<T>, Option<Stated>, Evidence) {
    let deadline = lookup_deadline(cx);
    let mut evidence = Evidence::default();
    let mut alternatives = None;
    let mut ema_names = None;
    let mut tried = std::collections::BTreeSet::from([input.as_str().to_lowercase()]);
    for source in [
        DrugSource::Mychem,
        DrugSource::OpenfdaLabel,
        DrugSource::Chembl,
    ] {
        if source == selected {
            continue;
        }
        if deadline.remaining().is_zero() {
            let provider = if source == DrugSource::Chembl {
                DrugSource::Mychem
            } else {
                source
            };
            if !cx.fetch.disabled(source.source()) && !cx.fetch.disabled(provider.source()) {
                evidence.deadline(provider.source());
            }
            continue;
        }
        let lookup = within(cx, deadline.remaining());
        let found = if source == DrugSource::Chembl {
            chembl(&lookup, input, &mut evidence)
        } else {
            card(&lookup, input, source, &mut evidence)
        };
        let Some(stated) = found else {
            continue;
        };
        let exact = !stated.ambiguous && stated.literal(input);
        evidence.veterinary |= exact && stated.veterinary();
        if exact {
            for name in &stated.names {
                // A later record may state a short synonym as its own preferred name.
                let key = name.as_str().to_lowercase();
                if tried.contains(&key) || !retry.eligible(selected, &stated, name) {
                    continue;
                }
                tried.insert(key);
                if deadline.remaining().is_zero() {
                    evidence.deadline(selected.source());
                    break;
                }
                if selected == DrugSource::Ema {
                    let leg = cx.fetch.leg(&ema::SPEC, deadline).fresh(cx.fresh);
                    let words = matches!(retry, Retry::Exact(_));
                    // On a read error the ordinary retry reports the failure.
                    if matches!(
                        ema::alias_may_match(&leg, name.as_str(), words, &mut ema_names),
                        Ok(false)
                    ) {
                        continue;
                    }
                }
                if let Some(found) = attempt(&stated, name, &mut evidence) {
                    return (Some(found), None, evidence);
                }
            }
        }
        if alternatives.as_ref().is_none_or(|previous: &Stated| {
            exact && (previous.ambiguous || !previous.literal(input))
        }) {
            alternatives = Some(stated);
        }
    }
    (None, alternatives, evidence)
}

/// The MyChem record for a name without product-line or Drugs@FDA combination fallbacks.
pub(super) fn mychem_card(cx: &Ctx<'_>, input: &Text, evidence: &mut Evidence) -> Option<Stated> {
    let source = DrugSource::Mychem;
    let query = crate::next::checked(
        DrugGet::named(input.clone(), source),
        source.source(),
        &mut evidence.problems,
    )?;
    let (out, unsettled) = super::super::resolve::get_direct_with_name_state(cx, &query);
    evidence.observe(&out, source, unsettled);
    if unsettled || !usable(&out, source) || out.dropped {
        return None;
    }
    let ReplyData::DrugCard {
        body: Some(card), ..
    } = &out.body
    else {
        return None;
    };
    Some(Stated::card(card))
}

/// The record a source's own name resolution chooses for the name.
fn card(cx: &Ctx<'_>, input: &Text, source: DrugSource, evidence: &mut Evidence) -> Option<Stated> {
    let query = crate::next::checked(
        DrugGet::named(input.clone(), source),
        source.source(),
        &mut evidence.problems,
    )?;
    let (out, unsettled) = super::super::resolve::get_with_name_state(cx, &query);
    evidence.observe(&out, source, unsettled);
    if unsettled || !usable(&out, source) || out.dropped {
        return None;
    }
    let ReplyData::DrugCard {
        body: Some(card), ..
    } = &out.body
    else {
        return None;
    };
    let stated = Stated::card(card);
    if source == DrugSource::OpenfdaLabel && stated.literal(input) {
        for number in card.header.application_numbers.iter() {
            let raw = number.as_str();
            if !["NDA", "ANDA", "BLA"]
                .iter()
                .any(|prefix| raw.starts_with(prefix))
            {
                continue;
            }
            if let Some(id) = crate::next::checked(
                raw.parse::<DrugId>(),
                DrugSource::OpenfdaLabel.source(),
                &mut evidence.problems,
            ) && DrugSource::Drugsfda.accepts(&id)
                && !evidence.label_applications.contains(&id)
            {
                evidence.label_applications.push(id);
            }
        }
    }
    Some(stated)
}

/// The ChEMBL molecule stating the name, from MyChem's copy of ChEMBL rather than ChEMBL's API.
fn chembl(cx: &Ctx<'_>, input: &Text, evidence: &mut Evidence) -> Option<Stated> {
    if cx.fetch.disabled(DrugSource::Chembl.source()) {
        evidence.sources.push(biomcp_adapters::registry::outcome(
            DrugSource::Chembl.source(),
            SourceStatus::Skipped(Some(Reason::Disabled)),
        ));
        return None;
    }
    // MyChem holds the copy, so with MyChem off ChEMBL's record is not read, as for search names.
    if cx.fetch.disabled(DrugSource::Mychem.source()) {
        return None;
    }
    let copy = super::super::search_names::chembl_copy(cx, input);
    evidence.observe_sources(copy.evidence, DrugSource::Mychem, copy.molecules.is_none());
    evidence.problems.extend(copy.problems);
    evidence.local = evidence.local.or(copy.error.and_then(status::local));
    let molecules = copy.molecules?;
    let ambiguous = molecules.len() > 1;
    let (record, names, mut own, official) = molecules.into_iter().next()?.into_parts();
    own.extend(official);
    // The record's ID becomes the follow-up command's input.
    let id = crate::next::checked(
        record.parse::<DrugId>(),
        DrugSource::Chembl.source(),
        &mut evidence.problems,
    )?;
    Some(Stated {
        source: DrugSource::Chembl,
        id,
        names,
        own,
        ambiguous,
    })
}

pub(in crate::drug) fn names(card: &DrugCard) -> Vec<&Text> {
    let mut seen = std::collections::BTreeSet::new();
    card.header
        .name
        .iter()
        .chain(card.alternate_names.iter())
        .filter(|name| seen.insert(name.as_str().to_lowercase()))
        .collect()
}

pub(super) fn usable(out: &Outcome, source: DrugSource) -> bool {
    out.local.is_none()
        && out
            .sources
            .iter()
            .any(|s| s.source == source.source() && s.state == SourceState::Ok)
}

// The structured notice records the actual group, including the typed name alone
// when the provider refused a wider request.
pub(super) fn searched_group(out: &Outcome, source: DrugSource) -> Option<&SourceNotice> {
    out.sources
        .iter()
        .filter(|row| row.source == source.source())
        .flat_map(|row| &row.notices)
        .find(|notice| matches!(notice, SourceNotice::DrugNameSearch { .. }))
}

/// A group only rules out an alias when the individual search uses the same selector.
#[derive(Clone, Copy)]
pub(super) enum Retry<'a> {
    Plain,
    Exact(Option<&'a SourceNotice>),
}

impl Retry<'_> {
    fn eligible(self, source: DrugSource, stated: &Stated, name: &Text) -> bool {
        let Self::Exact(group) = self else {
            return true;
        };
        if !crate::drug::name_fit::retry_alias(name, stated.names(), &stated.own) {
            return false;
        }
        // EMA can match joined spellings missed by its word index. A label
        // application number has a dedicated native selector outside groups.
        if source == DrugSource::Ema
            || (source == DrugSource::OpenfdaLabel
                && name
                    .as_str()
                    .parse::<DrugId>()
                    .is_ok_and(|id| DrugSource::Drugsfda.accepts(&id)))
        {
            return true;
        }
        !matches!(group, Some(SourceNotice::DrugNameSearch { names, .. })
            if names.iter().any(|sent| sent.as_str().eq_ignore_ascii_case(name.as_str())))
    }
}
