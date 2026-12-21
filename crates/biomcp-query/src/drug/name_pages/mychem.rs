//! Stop MyChem discovery only after a checked score boundary or the read cap.
use super::native::{NativePage, native_names, plain};
use crate::drug::resolve::Rank;
use crate::{Ctx, Outcome};
use biodata::DrugId;
use biomcp_adapters::mychem::{self, NameHit};
use biomcp_types::{DrugGet, DrugHeader, DrugNameMatch, DrugSearch, SourceState};
use std::{cmp::Ordering, collections::HashSet};

/// Keep the existing hard cap when a score boundary cannot settle the name.
const NAME_CAP: u32 = 250;

#[derive(Default)]
struct Read {
    rows: u32,
    total: u64,
    tail: Option<f64>,
    best: Option<f64>,
    named: Option<f64>,
    cutoff: Option<f64>,
    own: bool,
}

impl Read {
    fn page(&mut self, offset: u32, page: &mychem::NameHits) {
        self.tail = page.score_bounds.and_then(|(first, last)| {
            (offset == 0 || self.tail.is_some_and(|tail| first <= tail)).then_some(last)
        });
        self.rows = offset + page.received;
        self.total = page.total;
        for hit in page.matches.iter().filter(|hit| hit.drug()) {
            if let Some(score) = hit.score() {
                self.best = Some(self.best.map_or(score, |best| best.max(score)));
                if hit.named() {
                    self.named = Some(self.named.map_or(score, |named| named.max(score)));
                }
            }
        }
        self.cutoff = self.tail.filter(|tail| {
            u64::from(self.rows) < self.total && self.best.is_some_and(|best| *tail < best)
        });
    }

    /// A record named as asked further down would beat any score, so only one scored above
    /// the last examined hit ends the read early (1409). A salt form's name is settled by score.
    fn settled(&self) -> bool {
        let named = |tail| !self.own || self.named.is_some_and(|named| tail < named);
        self.cutoff.is_some_and(named)
    }
}

pub(in crate::drug::resolve) fn mychem(
    cx: &Ctx<'_>,
    get: &DrugGet,
    query: &DrugSearch,
) -> (Outcome, MychemNames) {
    let rows = crate::drug::search_names::NAME_ROWS;
    // A salt or ester form's name, such as metformin hydrochloride, keeps the score order: its
    // products sit on the base record, which is the fuller answer (1409).
    let own = crate::drug::name_gather::salt_base(get.input().as_str()).is_none();
    let mut read = Read {
        own,
        ..Read::default()
    };
    let mut listed = Vec::new();
    let mut listers = Vec::new();
    let (mut out, mut hits) = native_names(cx, query, &mychem::SPEC, |leg, offset| {
        let mapped = mychem::search_names(leg, get.input().as_str(), rows, offset)?;
        let mut page = mapped.value;
        let (mut sold, mut owners) = page.take_listed();
        listed.append(&mut sold);
        listers.append(&mut owners);
        read.page(offset, &page);
        let short =
            biomcp_adapters::native_page_short(offset, rows, Some(page.total), page.received);
        if short {
            read.cutoff = None;
        }
        let more = !read.settled()
            && !short
            && page.received > 0
            && read.rows < NAME_CAP
            && u64::from(read.rows) < read.total;
        Ok(NativePage {
            candidates: page.matches,
            next_offset: more.then_some(read.rows),
            problems: mapped.problems,
            refusals: mapped.refusals,
        })
    });
    let drug = hits.iter().any(NameHit::drug);
    // The product records a drug record outranks still say what is sold under the name, as
    // Robitussin's NDC records do (1428 review).
    let mut sold = Vec::new();
    if drug {
        sold.extend(
            hits.iter()
                .filter(|hit| !hit.drug())
                .flat_map(|hit| hit.products().iter().cloned()),
        );
        hits.retain(NameHit::drug);
    }
    let unfinished = read.cutoff.is_none() && u64::from(read.rows) < read.total;
    if let Some(source) = out.sources.first_mut() {
        if !out.dropped && source.state == SourceState::Ok {
            source.count = Some(read.total);
            source.retrieved_count = Some(read.rows);
        }
        if unfinished {
            let detail = if drug {
                "before settling the exact-name rank"
            } else {
                "without a drug record of that exact name"
            };
            source.guide(format!(
                "Read the first {} of {} matches {detail}; later matches were not examined.",
                read.rows, read.total
            ));
        }
    }
    out.dropped |= unfinished && hits.is_empty();
    let mut names = MychemNames::new(hits, &read, unfinished);
    names.listed = listed;
    names.listers = listers;
    names.sold = sold;
    names.class = class_word(&names.hits, get.input().as_str(), read.own);
    (out, names)
}

/// The drugs whose own names hold a name that no record carries as its own, when there are
/// several: a bare element or class word, such as sodium (sodium acetate, sodium chloride) or
/// insulin, names a family, not one drug, so the reply lists them and says partial (1420 review).
fn class_word(hits: &[NameHit], input: &str, own: bool) -> Option<Vec<String>> {
    if !own || hits.iter().any(NameHit::named) {
        return None;
    }
    let word = input.trim().to_lowercase();
    let holds = |name: &str| {
        let name = name.to_lowercase();
        name != word
            && name
                .split(|c: char| !c.is_alphanumeric())
                .collect::<Vec<_>>()
                .windows(word.split_whitespace().count().max(1))
                .any(|words| words.join(" ") == word)
    };
    let mut family: Vec<&NameHit> = Vec::new();
    for hit in hits.iter().filter(|hit| hit.drug()) {
        let holds_word = hit
            .header
            .name
            .as_ref()
            .is_some_and(|name| holds(name.as_str()));
        if holds_word
            && !family
                .iter()
                .any(|member| member.shares_id(hit) || member.same_name(hit))
        {
            family.push(hit);
        }
    }
    (family.len() > 1).then(|| {
        family
            .iter()
            .filter_map(|hit| hit.header.name.as_ref().map(|name| name.to_string()))
            .collect()
    })
}

pub(in crate::drug::resolve) struct MychemNames {
    hits: Vec<NameHit>,
    scored: bool,
    cutoff: Option<f64>,
    read: (u32, u64),
    own: bool,
    yielded: HashSet<DrugId>,
    pub(in crate::drug::resolve) unfinished: bool,
    /// The drugs a class word names, when the name is one (`class_word`).
    class: Option<Vec<String>>,
    /// Product rows sold under the name on records that state no name match (1428).
    listed: Vec<(String, String)>,
    /// The own names of the records `listed` rows were read from.
    listers: Vec<String>,
    /// Product rows of the product records a drug record outranked (1428 review).
    sold: Vec<(String, String)>,
}

pub(in crate::drug::resolve) struct Choice {
    pub(in crate::drug::resolve) distinct: Vec<(Rank, DrugHeader)>,
    pub(in crate::drug::resolve) unsettled: bool,
    pub(in crate::drug::resolve) ranking: &'static str,
    pub(in crate::drug::resolve) reason: Option<Box<str>>,
}

impl MychemNames {
    fn new(mut hits: Vec<NameHit>, read: &Read, unfinished: bool) -> Self {
        let scored = hits.iter().all(|hit| hit.score().is_some());
        let yielded = yielded(&hits);
        hits.sort_by(|left, right| compare(left, right, scored, read.own, &yielded));
        let mut seen = HashSet::new();
        hits.retain(|hit| seen.insert(hit.header.id.clone()));
        richest_first(&mut hits);
        Self {
            hits,
            scored,
            cutoff: read.cutoff,
            read: (read.rows, read.total),
            own: read.own,
            yielded,
            unfinished,
            class: None,
            listed: Vec::new(),
            listers: Vec::new(),
            sold: Vec::new(),
        }
    }

    /// Preserve distinct native IDs for fallback when an indexed record cannot be read.
    pub(in crate::drug::resolve) fn candidates(&self) -> Vec<(Rank, DrugHeader)> {
        self.hits.iter().map(candidate).collect()
    }

    /// Whether the name found no drug record, only product rows or none.
    pub(in crate::drug::resolve) fn products_only(&self) -> bool {
        !self.hits.iter().any(NameHit::drug)
    }

    /// Every product row's brand and ingredient names among the hits read.
    pub(in crate::drug::resolve) fn product_rows(&self) -> impl Iterator<Item = &(String, String)> {
        self.hits.iter().flat_map(NameHit::products)
    }

    /// The product rows sold under the name on records that state no match for it: MyChem
    /// files Excedrin Migraine's rows only under its three ingredients' records (1428).
    pub(in crate::drug::resolve) fn listed_rows(&self) -> &[(String, String)] {
        &self.listed
    }

    /// Every product row read under the name: the hits' own, those of product records a drug
    /// record outranked, and those listed on records that state no match (1428 review).
    pub(in crate::drug::resolve) fn sold_rows(&self) -> impl Iterator<Item = &(String, String)> {
        self.product_rows().chain(&self.sold).chain(&self.listed)
    }

    /// The own names of the drug records read and of the records whose rows were listed, as
    /// MyChem states them.
    pub(in crate::drug::resolve) fn record_names(&self) -> Vec<String> {
        self.hits
            .iter()
            .filter(|hit| hit.drug())
            .filter_map(|hit| hit.header.name.as_ref().map(ToString::to_string))
            .chain(self.listers.iter().cloned())
            .collect()
    }

    /// Whether some drug record carries the name as its own main name; a product row's brand is
    /// not a drug's own name.
    pub(in crate::drug::resolve) fn named(&self) -> bool {
        self.hits.iter().any(|hit| hit.drug() && hit.named())
    }

    /// When the name found only products, all of one ingredient, that ingredient's name.
    /// A read that stopped early may have left the drug's own record unread, so it has none.
    pub(in crate::drug::resolve) fn product_ingredient(&self) -> Option<String> {
        if self.unfinished {
            return None;
        }
        let first = self.hits.first()?.product_ingredient()?;
        self.hits
            .iter()
            .all(|hit| !hit.drug() && hit.product_ingredient() == Some(first))
            .then(|| first.to_owned())
    }

    /// The choice is open: the name is a class word, or no record read carries it as its own
    /// and the read stopped at its cap, so an unread record that does would still win (1409),
    /// as for insulin and glucose (1420 review).
    fn left_open(&self) -> bool {
        self.class.is_some()
            || (self.cutoff.is_some() && self.own && !self.hits.iter().any(NameHit::named))
    }

    pub(in crate::drug::resolve) fn choice(&self, selected: usize) -> Option<Choice> {
        let hits = self.hits.get(selected..)?;
        let winner = hits.first()?;
        let mut groups: Vec<Vec<&NameHit>> = Vec::new();
        for hit in hits {
            match groups.iter_mut().find(|group| same_drug(group, hit)) {
                Some(group) => group.push(hit),
                None => groups.push(vec![hit]),
            }
        }
        let leaders = groups.iter().filter_map(|group| group.first().copied());
        let tied = leaders
            .clone()
            .take_while(|hit| {
                compare(winner, hit, self.scored, self.own, &self.yielded) == Ordering::Equal
            })
            .count();
        // The drug's best score speaks for it: a richer record of the same drug that opens in
        // place of a thin, higher-scored one (`richest_first`) keeps that record's proof, as
        // ustekinumab's UNII record does for its PubChem entry.
        let score = groups.first().and_then(|group| {
            group
                .iter()
                .filter_map(|hit| hit.score())
                .max_by(f64::total_cmp)
        });
        let cutoff_proof = score.zip(self.cutoff).filter(|(score, tail)| score > tail);
        let missing_proof = self.cutoff.is_some() && cutoff_proof.is_none();
        let rivals = |order| {
            let same = |hit: &&NameHit| level(winner, hit, self.scored) == order;
            leaders.clone().filter(same).count()
        };
        let (level, higher) = (rivals(Ordering::Equal), rivals(Ordering::Greater));
        let reason = if let Some(family) = &self.class {
            let named: Vec<&str> = family.iter().take(3).map(String::as_str).collect();
            Some(
                format!(
                    "No MyChem record carries this name as its own; it is a word in the names of \
                 {} different drugs, such as {}. This record scored highest of them; the \
                 alternatives list others.",
                    family.len(),
                    named.join(", ")
                )
                .into(),
            )
        } else if tied > 1 {
            Some(format!("MyChem returned {tied} different drugs tied for this name.").into())
        } else if higher > 0 {
            Some(format!(
                "MyChem scored {higher} other {} higher for this name; this record opens because \
                 it carries the name as its own, the others as a synonym or a salt form.",
                if higher == 1 { "drug" } else { "drugs" }
            ).into())
        } else if level > 1 {
            Some(format!(
                "MyChem ranked {level} different drugs equally for this name; this record carries \
                 the name as its own, the others as a synonym or a salt form."
            ).into())
        } else if let Some((score, _)) =
            cutoff_proof.filter(|_| self.own && !self.hits.iter().any(NameHit::named))
        {
            let (rows, total) = self.read;
            Some(format!(
                "None of the first {rows} of {total} MyChem matches carries this name as its own. \
                 This record scored highest ({score}) of those that carry it as a synonym or a \
                 salt form; later matches were not examined."
            ).into())
        } else if let Some((score, tail)) = cutoff_proof {
            Some(format!(
                "The verified name match scored {score}, above the last examined MyChem hit ({tail}). \
                 Lower-scoring matches could not win or tie."
            ).into())
        } else {
            self.cutoff.map(|_| match selected {
                0 => "Unread MyChem hits could still tie this record for the name.".into(),
                _ => "MyChem could not serve the higher-ranked match. Unread hits could still outrank or tie this record.".into(),
            })
        };
        Some(Choice {
            distinct: leaders.map(candidate).collect(),
            unsettled: self.unfinished || tied > 1 || missing_proof || self.left_open(),
            ranking: ranking(self.scored, self.own),
            reason,
        })
    }
}

fn ranking(scored: bool, own: bool) -> &'static str {
    match (scored, own) {
        (true, true) => {
            "drug records before product-only records; own name before synonym or salt form, \
             then highest MyChem score among name matches, then exact brand before generic"
        }
        (true, false) => {
            "drug records before product-only records; highest MyChem score among name matches, \
             then exact brand before generic, then own name before synonym or salt form"
        }
        (false, true) => {
            "drug records before product-only records; own name before synonym or salt form, \
             then exact brand before generic"
        }
        (false, false) => {
            "drug records before product-only records; exact brand before generic, then own name \
             before synonym or salt form"
        }
    }
}

/// The record named as asked goes before one that only lists the name as a synonym or matches
/// it as a salt form, whatever MyChem scores them: hydrocortisone acetate outscores
/// hydrocortisone for `hydrocortisone` (1409). When the asked name is itself a salt form
/// (`own` is false), the own name only breaks ties in score and brand (1407).
fn compare(
    left: &NameHit,
    right: &NameHit,
    scored: bool,
    own: bool,
    yielded: &HashSet<DrugId>,
) -> Ordering {
    let named = |hit: &NameHit| hit.named() && !yielded.contains(&hit.header.id);
    let named = named(right).cmp(&named(left));
    let level = level(left, right, scored);
    if own {
        named.then(level)
    } else {
        level.then(named)
    }
}

/// Own-name records that give way to a higher-scored record of the same molecule: for
/// `noradrenaline`, the racemic record named noradrenaline yields to L-norepinephrine, which
/// lists the name as a synonym. A stereo form is not a salt or ester; the score decides.
fn yielded(hits: &[NameHit]) -> HashSet<DrugId> {
    let outscored = |hit: &NameHit, other: &NameHit| {
        other.drug()
            && other.same_molecule(hit)
            && other
                .score()
                .zip(hit.score())
                .is_some_and(|(other, hit)| other > hit)
    };
    hits.iter()
        .filter(|hit| hit.named() && hits.iter().any(|other| outscored(hit, other)))
        .map(|hit| hit.header.id.clone())
        .collect()
}

fn level(left: &NameHit, right: &NameHit, scored: bool) -> Ordering {
    let score = if scored {
        right
            .score()
            .zip(left.score())
            .map_or(Ordering::Equal, |(right, left)| right.total_cmp(&left))
    } else {
        Ordering::Equal
    };
    score.then_with(|| name_rank(left).cmp(&name_rank(right)))
}

fn name_rank(hit: &NameHit) -> u8 {
    u8::from(hit.header.matched_name == Some(DrugNameMatch::Generic))
}

fn candidate(hit: &NameHit) -> (Rank, DrugHeader) {
    (plain(name_rank(hit), 0, String::new()), hit.header.clone())
}

/// A winner with no InChIKey, ChEMBL or UNII gives way to the richest record for the same drug:
/// MyChem scores a thin Guide to Pharmacology entry for pembrolizumab above the record carrying
/// its DrugBank, ChEMBL, UNII and RxNorm links (1420, from the 1410 review). A winner that has
/// any of these keeps its place, so the own-name and salt rules above still decide among them.
fn richest_first(hits: &mut [NameHit]) {
    let Some(winner) = hits.first().filter(|hit| hit.identifiers() == 0) else {
        return;
    };
    let richer = hits
        .iter()
        .enumerate()
        .filter(|(_, hit)| hit.drug() && same_drug(&[winner], hit))
        .filter(|(_, hit)| hit.identifiers() > winner.identifiers())
        .max_by_key(|(index, hit)| (hit.identifiers(), std::cmp::Reverse(*index)))
        .map(|(index, _)| index);
    if let Some(slice) = richer.and_then(|index| hits.get_mut(..=index)) {
        slice.rotate_right(1);
    }
}

fn same_drug(group: &[&NameHit], hit: &NameHit) -> bool {
    group.iter().any(|member| member.shares_id(hit))
        || (group.iter().any(|member| member.same_name(hit))
            && group.iter().all(|member| !member.conflicting_id(hit)))
}
