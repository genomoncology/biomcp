//! Which stated names one provider searches, and why each other name was left out.
use biodata::Text;
use biomcp_types::SearchName;

pub(crate) use super::abbreviations::Corpus;

/// Most official names one search keeps past the name limit, so one OR group stays bounded.
const OFFICIAL_NAME_CEILING: usize = 10;

/// Why the searching provider cannot take a name, or `None` when it can.
pub(crate) type Fit = fn(&str) -> Option<&'static str>;

/// Every name fits a provider that takes any literal text.
pub(crate) fn any(_: &str) -> Option<&'static str> {
    None
}

/// openFDA refuses a whole query holding non-ASCII text or an entity such as `Eliquis&reg;`,
/// and ChEMBL's "X component of Y" and bracketed product names are not names of the drug alone.
pub(crate) fn openfda(name: &str) -> Option<&'static str> {
    let lowered = name.to_ascii_lowercase();
    if !name.is_ascii() {
        Some("non-ascii")
    } else if name.contains(['&', '<', '>']) {
        Some("markup")
    } else if component(&lowered) {
        Some("component of another product")
    } else if name.contains(['(', ')', '[', ']']) {
        Some("bracketed")
    } else if lowered.split_whitespace().any(|word| word == "or") {
        Some("boolean")
    } else {
        None
    }
}

fn component(lowered: &str) -> bool {
    lowered.contains(" component of ")
}

/// An exact retry can carry a spelling the group could not, but a name with another
/// meaning still cannot stand for this drug. Judge short names against the stating record.
pub(super) fn retry_alias(name: &Text, names: &[Text], own: &[String]) -> bool {
    let stated = names.iter().map(lowered).collect();
    !component(&lowered(name))
        && unusable(name.as_str()).is_none()
        && other_meaning(name, (own, &[]), &stated, Corpus::Openfda).is_none()
}

/// Labels a source states only in the context of one paper or patent name no drug on their own
/// and match unrelated records in every provider, so no widened search takes them. MyChem states
/// them as "COMPOUND 20", "(R)-38", "KRAS G12C INHIBITOR 9", "compound 20 [PMID: 32250617]" and
/// "Embodiment 3A [US10414756]". Development codes such as "MRTX849" or "AMG 510" stay, as do
/// systematic names, whose brackets never follow a space.
fn context_only(name: &str) -> Option<&'static str> {
    let lowered = name.to_lowercase();
    if lowered.contains(" [") || lowered.contains("pmid") {
        return Some("citation label");
    }
    let words: Vec<&str> = lowered.split_whitespace().collect();
    let placeholder = match words.as_slice() {
        [only] => numbered(only),
        [.., word, last] => PLACEHOLDER_WORDS.contains(word) && numbered(last),
        [] => false,
    };
    placeholder.then_some("placeholder label")
}

/// A code of fewer than three letters and digits that holds a digit, such as MyChem's "J1" and
/// "J-1" for melphalan flufenamide, names no drug: every provider matches it in unrelated
/// records, so openFDA found 400 nasal spray and other labels for it. Longer codes such as
/// "PH-7" or "E7080" stay, as do short words without a digit.
fn short_code(name: &str) -> Option<&'static str> {
    let kept = || name.chars().filter(char::is_ascii_alphanumeric);
    (kept().count() < 3 && kept().any(|c| c.is_ascii_digit())).then_some("short code")
}

/// Characters no provider's quoting makes literal: PubMed reads `#1` as an earlier search even
/// inside quotes and fails the whole term, as it did for ChEMBL's "Hc #1" for hydrocortisone,
/// and `*` truncates, so ClinicalTrials.gov and PubMed match every word with that start. Such a
/// name is left out of every widened search. A quote is escaped where the provider allows it and
/// made a space for PubMed, which has no escape ([`super::search_names::pubmed_alternatives`]).
fn query_syntax(name: &str) -> Option<&'static str> {
    name.contains(['#', '*']).then_some("query syntax")
}

/// A piece of a longer name a source split apart, such as "CIS-" and ":PRALSETINIB" from
/// pralsetinib's "PRALSETINIB, CIS-": it starts or ends with a joining mark. openFDA matched no
/// label for an exact group holding such pieces, Gavreto's own label among them, and the word
/// step's "CIS-" matched unrelated labels (1420 review).
fn fragment(name: &str) -> Option<&'static str> {
    const JOINS: [char; 5] = [':', '-', ',', ';', '/'];
    (name.starts_with(JOINS) || name.ends_with(JOINS)).then_some("fragment")
}

/// Why no provider takes a stated name: a context-only label, a short code, query syntax or a
/// fragment.
pub(super) fn unusable(name: &str) -> Option<&'static str> {
    context_only(name)
        .or_else(|| short_code(name))
        .or_else(|| query_syntax(name))
        .or_else(|| fragment(name))
}

/// Why a source-stated name means mostly something else where it is sent: a common word, or a
/// short name of two to four letters not measured mostly naming the drug in the searched
/// provider's corpus ([`super::abbreviations`], 1465, 1473, 1476). A record's own main or
/// official name stays, as the typed name does, so water's own record keeps "water".
fn other_meaning(
    name: &Text,
    (preferred, official): (&[String], &[String]),
    stated: &std::collections::BTreeSet<String>,
    corpus: Corpus,
) -> Option<&'static str> {
    let own = preferred
        .iter()
        .chain(official)
        .any(|main| main.eq_ignore_ascii_case(name.as_str()));
    if own {
        return None;
    }
    common_word(name).or_else(|| super::abbreviations::left_out(name.as_str(), stated, corpus))
}

/// A stated name that is one common English word, such as ChEMBL's trade name "Choice" for
/// warfarin, names no drug in any provider: PubMed matched it in 489,816 articles, and the reply
/// said complete (1451). Words are read from SCOWL's size 10 ([`super::common_words`]), which
/// holds no medicine's name but does hold plain substances such as water and air.
fn common_word(name: &Text) -> Option<&'static str> {
    let word = name.as_str().to_ascii_lowercase();
    let common = word.chars().all(|c| c.is_ascii_lowercase())
        && super::common_words::COMMON_WORDS
            .split(' ')
            .any(|common| common == word);
    common.then_some("common word")
}

/// A paper's own number for a molecule, such as "20", "3a" or "(r)-38".
fn numbered(word: &str) -> bool {
    let number = word
        .strip_prefix('(')
        .and_then(|rest| rest.split_once(")-"))
        .map_or(word, |(_, number)| number);
    let digits = number.trim_end_matches(|c: char| c.is_ascii_lowercase());
    number.len() - digits.len() <= 1
        && (1..=3).contains(&digits.len())
        && digits.chars().all(|c| c.is_ascii_digit())
}

/// Words that name a molecule only by its number within one paper or patent.
const PLACEHOLDER_WORDS: &[&str] = &[
    "compound",
    "cpd",
    "example",
    "embodiment",
    "analog",
    "analogue",
    "inhibitor",
];

fn lowered(name: &Text) -> String {
    name.as_str().to_lowercase()
}

/// The names one provider will search, and how many the record stated beyond them.
pub(crate) struct Capped {
    pub(crate) names: Vec<Text>,
    left_out: usize,
    /// Names left out because they are context-only labels or the provider cannot take them,
    /// each with its reason.
    unfit: Vec<(Text, &'static str)>,
    /// Official names past [`OFFICIAL_NAME_CEILING`], named in the notice.
    official_left_out: Vec<Text>,
}

impl Capped {
    /// The names left out, grouped by reason in first-seen order, then the counts past each
    /// limit, for a compact notice.
    pub(crate) fn left_out(&self) -> Vec<String> {
        let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
        for (name, reason) in &self.unfit {
            match groups.iter_mut().find(|(seen, _)| seen == reason) {
                Some((_, names)) => names.push(name.as_str()),
                None => groups.push((reason, vec![name.as_str()])),
            }
        }
        let mut out: Vec<String> = groups
            .into_iter()
            .map(|(reason, names)| format!("skipped {reason}: {}", names.join(", ")))
            .collect();
        if self.left_out > 0 {
            out.push(format!("{} past drug_search_name_limit", self.left_out));
        }
        if !self.official_left_out.is_empty() {
            out.push(format!(
                "{} official past {OFFICIAL_NAME_CEILING}",
                self.official_left_out.len()
            ));
        }
        out
    }
    pub(crate) fn message(&self, source: biomcp_types::Source, record: &str) -> String {
        let total = self.names.len() + self.left_out + self.unfit.len();
        let mut message = format!("Searched the names stated by {source} record {record}.");
        if !self.unfit.is_empty() {
            let names: Vec<_> = self
                .unfit
                .iter()
                .map(|(name, reason)| format!("{:?} ({reason})", name.as_str()))
                .collect();
            message.push_str(&format!(
                " Left out {} of {total} names: {}.",
                self.unfit.len(),
                names.join(", ")
            ));
        }
        if self.left_out > 0 {
            message.push_str(&format!(
                " Left out {} of {total} names, past the drug_search_name_limit setting.",
                self.left_out
            ));
        }
        if !self.official_left_out.is_empty() {
            let names: Vec<_> = self.official_left_out.iter().map(Text::as_str).collect();
            message.push_str(&format!(
                " Left out official names past the ceiling of {OFFICIAL_NAME_CEILING}: {}.",
                names.join(", ")
            ));
        }
        message
    }
}

/// One spelling per name, the typed one kept when the provider can take it. Official names
/// pass the limit up to [`OFFICIAL_NAME_CEILING`]; the record's preferred names rank next and then the shortest, so the same
/// drug keeps the same names whichever of them was typed. `corpus` says where the provider's
/// short names were measured.
pub(crate) fn capped(
    names: Vec<Text>,
    (preferred, official): (&[String], &[String]),
    input: &Text,
    limit: usize,
    (fit, corpus): (Fit, Corpus),
) -> Capped {
    let mut seen = std::collections::BTreeSet::new();
    let mut unfit = Vec::new();
    let own = (preferred, official);
    let stated: std::collections::BTreeSet<_> =
        std::iter::once(input).chain(&names).map(lowered).collect();
    let mut names: Vec<_> = std::iter::once(input.clone())
        .chain(names)
        .filter(|name| seen.insert(lowered(name)))
        .filter(|name| {
            // The typed name is always searched when the provider can take it.
            let label = if name == input {
                None
            } else {
                unusable(name.as_str()).or_else(|| other_meaning(name, own, &stated, corpus))
            };
            match label.or_else(|| fit(name.as_str())) {
                Some(reason) => {
                    unfit.push((name.clone(), reason));
                    false
                }
                None => true,
            }
        })
        .collect();
    let lowered_set = |names: &[String]| -> std::collections::BTreeSet<_> {
        names.iter().map(|name| name.to_lowercase()).collect()
    };
    let preferred = lowered_set(preferred);
    let official = lowered_set(official);
    names.sort_by_key(|name| {
        (
            !official.contains(&lowered(name)),
            !preferred.contains(&lowered(name)),
            name.as_str().chars().count(),
            lowered(name),
        )
    });
    let kept_official = names
        .iter()
        .filter(|name| official.contains(&lowered(name)))
        .count();
    let limit = limit.max(kept_official.min(OFFICIAL_NAME_CEILING));
    let left_out = names.len().saturating_sub(limit);
    let mut cut = names.split_off(limit.min(names.len()));
    // The typed name stays, in place of the last name that is not official, else the last one.
    if let Some(at) = cut.iter().position(|name| name == input) {
        let typed = cut.remove(at);
        let slot = names
            .iter()
            .rposition(|name| !official.contains(&lowered(name)))
            .or(names.len().checked_sub(1));
        if let Some(kept) = slot.and_then(|slot| names.get_mut(slot)) {
            cut.push(std::mem::replace(kept, typed));
        }
    }
    let official_left_out = cut
        .into_iter()
        .filter(|name| official.contains(&lowered(name)))
        .collect();
    Capped {
        names,
        left_out,
        unfit,
        official_left_out,
    }
}

/// Most names sent to a provider that takes one request per name, under its request pacing.
const NAME_REQUESTS: usize = 4;

/// Providers taking one request per name get the typed name, then the others in `names` order.
pub(crate) fn one_request_each(input: Option<&Text>, names: &[SearchName]) -> Vec<SearchName> {
    let terms = ranked_terms(input, names);
    let mut picked: Vec<_> = terms.iter().collect();
    picked.sort_by_key(|name| Some(name.text()) != input);
    picked.truncate(NAME_REQUESTS);
    // Request order sets result order, so it must not depend on which name was typed.
    picked.sort_by_key(|name| name.as_str().to_lowercase());
    picked.into_iter().cloned().collect()
}

/// The distinct terms a ranked provider is sent, one request each. Semantic Scholar takes plain
/// text and LitSense ranks sentences by meaning; neither holds a phrase, so a salt form's salt
/// word is a term of its own: LitSense returned 100 sentences for "AP-32788 SUCCINATE", the rest
/// about succinate, against 38 for "AP-32788" (1450). A stated salt form is sent as its molecule,
/// once; the typed name stays as typed.
pub(crate) fn ranked_terms(input: Option<&Text>, names: &[SearchName]) -> Vec<SearchName> {
    let mut terms: Vec<SearchName> = Vec::new();
    for name in names {
        let term = if Some(name.text()) == input {
            Some(name.clone())
        } else {
            match super::name_gather::salt_base(name.as_str()) {
                None => Some(name.clone()),
                Some(base) if unusable(base).is_some() => None,
                Some(base) => Text::new(base)
                    .ok()
                    .and_then(|base| super::search_names::stated(vec![base]).pop()),
            }
        };
        if let Some(term) = term
            && !terms
                .iter()
                .any(|seen| biomcp_types::same_spelling(seen.as_str(), term.as_str()))
        {
            terms.push(term);
        }
    }
    terms
}

/// Source names are literal terms inside a native Boolean group.
pub(crate) fn alternatives(names: &[SearchName], input: &Text) -> SearchName {
    group(names, input, |name| {
        format!("\"{}\"", name.replace('\\', "\\\\").replace('"', "\\\""))
    })
}

/// PubMed has no escape inside a phrase and ends the phrase at any quote, which would leak the
/// rest of the name into the Boolean term. It reads punctuation inside a phrase as a space, so a
/// quote becomes one, and a backslash stays as written.
///
/// Each phrase carries the `[All Fields]` tag. PubMed's guide says a quoted phrase not in its
/// phrase index loses its quotes and goes through automatic term mapping: "AP-32788 SUCCINATE",
/// one of ChEMBL's names for Exkivity, became a search for succinate and matched 68,535
/// articles. A tagged phrase it cannot find matches nothing, and one it can find matches what
/// the untagged phrase did (1450).
pub(crate) fn pubmed_alternatives(names: &[SearchName], input: &Text) -> SearchName {
    group(names, input, |name| {
        format!("\"{}\"[All Fields]", name.replace('"', " "))
    })
}

/// One Boolean term of the drug resolver's names, or the typed name when the term is invalid.
#[expect(
    clippy::disallowed_methods,
    reason = "Joins names the drug resolver stated into one term (1420)"
)]
fn group(names: &[SearchName], input: &Text, term: impl Fn(&str) -> String) -> SearchName {
    let mut names = names.to_vec();
    // A provider's reply is cached by its request, so the order must not depend on the typed name.
    names.sort_by_key(|name| name.as_str().to_lowercase());
    let terms: Vec<_> = names.iter().map(|name| term(name.as_str())).collect();
    Text::new(&format!("({})", terms.join(" OR ")))
        .map_or_else(|_| super::search_names::as_typed(input), SearchName::stated)
}

/// A search whose drug terms go to the source as typed (1426): the caller asked for exact
/// terms, the query names no drug, the source takes no other names, a page continues terms
/// already sent, or the provider refused the resolver's names. The one reviewed escape from
/// `ResolvedSearch`; each caller says which case it is.
#[expect(
    clippy::disallowed_methods,
    reason = "The drug resolver's one escape for terms sent as typed (1426)"
)]
pub(crate) fn typed_search<Q>(query: Q) -> biomcp_types::ResolvedSearch<Q> {
    biomcp_types::ResolvedSearch::as_typed(query)
}

/// Whether the provider refused the request itself, as an oversized name group can make it do.
pub(crate) fn rejected(error: Option<&biomcp_fetch::RequestError>) -> bool {
    matches!(
        error,
        Some(biomcp_fetch::RequestError::Source(error)) if matches!(error.status, Some(400 | 413 | 414))
    )
}

/// Whether the searched provider refused the request itself, read from its reply.
pub(crate) fn refused(out: &crate::Outcome, source: biomcp_types::Source) -> bool {
    use biomcp_types::{Reason, SourceState};
    out.sources.iter().any(|s| {
        s.source == source && s.state == SourceState::Failed && s.reason == Some(Reason::Rejected)
    })
}
