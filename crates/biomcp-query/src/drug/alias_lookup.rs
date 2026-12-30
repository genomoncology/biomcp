//! Read candidate names from other sources and try each unique, literal alias.
use super::{gate, name_evidence::Evidence};
use crate::drug::resolve::{lookup_deadline, within};
use crate::{Ctx, Outcome, status};
use biodata::{DrugId, Text};
use biomcp_adapters::ema;
use biomcp_types::{
    DrugCard, DrugGet, DrugNameMatch, DrugSource, Reason, ReplyData, SourceNotice, SourceState,
    SourceStatus,
};

/// One other source's record for a name, with the names it states.
pub(super) struct Stated {
    pub(super) source: DrugSource,
    pub(super) id: DrugId,
    names: Vec<Text>,
    /// Preferred and official names, even when the typed term displaced them.
    pub(super) own: Vec<String>,
    /// The source holds more than one record for the name.
    pub(super) ambiguous: bool,
    /// Whether the vocabulary identifies the input as a trade name.
    pub(super) trade: bool,
}
impl Stated {
    pub(super) fn supplies(&self, name: &Text) -> String {
        format!(
            "{} record {} supplies the name {:?}",
            self.source,
            self.id,
            name.as_str()
        )
    }

    pub(super) fn new(source: DrugSource, id: DrugId, names: Vec<Text>, ambiguous: bool) -> Self {
        Self {
            source,
            id,
            own: names.first().map(Text::to_string).into_iter().collect(),
            names,
            ambiguous,
            trade: false,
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
            trade: false,
            ambiguous: card
                .header
                .name_resolution
                .as_ref()
                .is_none_or(|r| r.total != 1),
        }
    }
    pub(super) fn substance(&self, input: &Text) -> bool {
        self.source != DrugSource::OpenfdaLabel
            && (self
                .own
                .iter()
                .any(|n| DrugNameMatch::same_identity(n, input.as_str()))
                || !self.trade && !self.ambiguous && self.literal(input))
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
            .any(|name| DrugNameMatch::same_identity(name.as_str(), input.as_str()))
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
    mut attempt: impl FnMut(Option<&Stated>, &Text, &mut Evidence) -> Option<T>,
) -> (Option<T>, Option<Stated>, Evidence) {
    if gate::by_drug(selected) && selected != DrugSource::Mychem {
        return gate::retry(cx, input, selected, retry, attempt);
    }
    let (found, stated, mut evidence) = stated_aliases(cx, input, selected, retry, &mut attempt);
    if selected == DrugSource::Mychem && evidence.substance && evidence.components.is_empty() {
        evidence.name = Some(gate::Name::own(input));
    }
    (found, stated, evidence)
}

/// The original record lookup. Its choice is independent of any product
/// listing, including when the spelling occurs on several different products.
pub(super) fn stated_aliases<T>(
    cx: &Ctx<'_>,
    input: &Text,
    selected: DrugSource,
    retry: Retry<'_>,
    mut attempt: impl FnMut(Option<&Stated>, &Text, &mut Evidence) -> Option<T>,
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
        if selected == DrugSource::Ddinter && source == DrugSource::Chembl {
            evidence.vocabulary.push(stated.own.clone());
        }
        evidence.substance |= stated.substance(input);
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
                if let Some(found) = attempt(Some(&stated), name, &mut evidence) {
                    return (Some(found), None, evidence);
                }
            }
        }
        // The eEML gets one search under the preferred name, even on a miss.
        if exact && matches!(retry, Retry::Preferred) {
            return (None, Some(stated), evidence);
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

fn trade(card: &DrugCard, input: &Text) -> bool {
    let typed = |n: &Text| n.as_str().eq_ignore_ascii_case(input.as_str());
    card.header.source() == DrugSource::OpenfdaLabel
        || card
            .header
            .name_resolution
            .as_ref()
            .is_some_and(|r| r.basis == DrugNameMatch::Brand)
        || (card.brand_names.iter().any(typed) && !card.official_names.iter().any(typed))
}

/// A generic search hit can still be a trade synonym on the selected record.
pub(super) fn substance_card(card: &DrugCard, input: &Text) -> bool {
    let typed = |n: &Text| n.as_str().eq_ignore_ascii_case(input.as_str());
    if card
        .official_names
        .iter()
        .chain(card.code_names.iter())
        .any(typed)
    {
        return true;
    }
    if card.header.source() != DrugSource::Mychem {
        return false;
    }
    if let Some(own) = &card.header.name
        && DrugNameMatch::generic_name(input.as_str(), own.as_str())
    {
        return true;
    }
    !trade(card, input)
        && card.header.name_resolution.as_ref().is_some_and(|r| {
            matches!(r.basis, DrugNameMatch::Generic | DrugNameMatch::Both)
                && (r.total == 1 || card.alternate_names.iter().any(typed))
        })
}

/// The record a source's own name resolution chooses for the name.
pub(super) fn card(
    cx: &Ctx<'_>,
    input: &Text,
    source: DrugSource,
    evidence: &mut Evidence,
) -> Option<Stated> {
    let query = crate::next::checked(
        DrugGet::named(input.clone(), source),
        source.source(),
        &mut evidence.problems,
    )?;
    let (out, unsettled) = super::super::resolve::get_with_name_state(cx, &query, evidence);
    evidence.observe(&out, source, unsettled);
    let ReplyData::DrugCard {
        body: Some(card), ..
    } = &out.body
    else {
        return None;
    };
    let mut stated = Stated::card(card);
    if source == DrugSource::Mychem {
        evidence.vocabulary.push(stated.own.clone());
    }
    stated.trade = trade(card, input);
    evidence.substance |= substance_card(card, input);
    if unsettled || !usable(&out, source) || out.dropped {
        return None;
    }
    if source == DrugSource::OpenfdaLabel {
        stated.own = card
            .alternate_names
            .iter()
            .filter(|n| !card.brand_names.contains(n))
            .map(Text::to_string)
            .collect();
    }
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
pub(super) fn chembl(cx: &Ctx<'_>, input: &Text, evidence: &mut Evidence) -> Option<Stated> {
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
    if evidence.components.is_empty()
        && let Some(parts) = copy.components
    {
        evidence.components = parts;
    }
    let molecules = copy.molecules?;
    let ambiguous = molecules.len() > 1;
    // Different salts can suggest the same ingredient (Vistaril). Preserve
    // the full spelling for the first lookup. The source must verify the base.
    if ambiguous
        && evidence.components.is_empty()
        && let Some(full) = molecules.first().and_then(|m| m.preferred().first())
        && let Some(base) = super::super::search_names::salt_base(full)
        && molecules.iter().all(|m| {
            m.preferred()
                .first()
                .is_some_and(|n| super::super::search_names::salt_base(n) == Some(base))
        })
    {
        evidence.components.push(full.clone());
    }
    let molecule = molecules.into_iter().next()?;
    let trade = molecule.trade_name();
    let (record, names, mut own, official) = molecule.into_parts();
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
        trade,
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
    Interaction,
    Preferred,
    Exact(Option<&'a SourceNotice>),
}

impl<'a> Retry<'a> {
    pub(super) fn for_get(source: DrugSource, out: &'a Outcome) -> Self {
        match source {
            DrugSource::FdaDrugRecall => Self::Exact(searched_group(out, source)),
            _ => Self::Plain,
        }
    }

    pub(super) fn for_search(source: DrugSource, group: Option<&'a SourceNotice>) -> Self {
        if source.searches_name_groups() {
            Self::Exact(group)
        } else {
            Self::Plain
        }
    }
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
