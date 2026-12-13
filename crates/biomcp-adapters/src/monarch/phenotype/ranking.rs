//! Monarch's ranked rows for a set of HP terms, mapped once for the live search and the public
//! conversion.
use super::matches_raw::{BestMatch, Rows, Settings, Term};
use crate::raw::Field;
use biodata::{HpId, PhenotypeBestMatch, PhenotypeMatch, PhenotypeMatchMethod, PhenotypeMatchTerm};
use std::collections::BTreeMap;

/// Ranked rows in Monarch's order; the queried terms in caller order with Monarch's labels; the
/// queried terms Monarch did not know; whether Monarch returned no row; Monarch's stated settings;
/// rejected optional fields; and whether a row was refused. A tuple, not a struct, because the
/// conversion reads only the BioData parts.
pub(super) type Ranking = (
    Vec<PhenotypeMatch>,
    Vec<PhenotypeMatchTerm>,
    Vec<HpId>,
    bool,
    Option<PhenotypeMatchMethod>,
    Vec<biomcp_types::Problem>,
    crate::Refusal,
);

/// The ranked matches, the queried terms with Monarch's labels, and Monarch's stated settings.
type MatchRecords = (
    Vec<PhenotypeMatch>,
    Vec<PhenotypeMatchTerm>,
    Option<PhenotypeMatchMethod>,
);

/// Turn a saved Monarch similarity search reply (`/v3/api/semsim/search/{terms}/{group}`) into
/// BioData's ranked phenotype matches, with no network. Each row's best matches are read against
/// the HP terms the request named, in the request's order, so the caller passes those terms.
/// Rows without an identity or score are left out, as in BioMCP's replies. Returns the ranked
/// matches, the queried terms with the labels Monarch gave them, and Monarch's stated settings.
pub fn to_phenotype_matches(
    terms: &[HpId],
    reply: &[u8],
) -> Result<MatchRecords, crate::ConvertError> {
    let rows: Rows = crate::convert::json(reply)?;
    let (items, terms, _, _, method, _, _) = rank(rows, terms, usize::MAX);
    Ok((items, terms, method))
}

/// Map Monarch's rows against the queried terms, keeping the first `keep` matches; later rows
/// still name the terms Monarch knew.
pub(super) fn rank(rows: Rows, terms: &[HpId], keep: usize) -> Ranking {
    let empty = rows.0.is_empty();
    let mut problems = Vec::new();
    let mut refusals = crate::Refusal::None;
    let mut labels = Labels::new();
    let mut method = None;
    let mut termset_seen = false;
    let mut items = Vec::new();
    for row in rows.0 {
        let similarity = row.similarity.and_then(Field::value);
        if let Some(set) = similarity
            .as_ref()
            .and_then(|s| s.object_termset.as_ref())
            .and_then(Field::as_ref)
        {
            termset_seen = true;
            collect_labels(set, &mut labels);
        }
        if method.is_none() {
            method = row
                .search_settings
                .and_then(Field::value)
                .map(Settings::mapped);
        }
        // Rows past the caller's limit still name the terms Monarch knew.
        if items.len() >= keep {
            continue;
        }
        let id = row
            .subject
            .as_ref()
            .and_then(|s| s.id.as_ref())
            .and_then(Field::as_ref);
        let score = row.score.as_ref().and_then(Field::as_ref).copied();
        let (Some(id), Some(score)) = (id.cloned(), score) else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        let mut found = crate::mapped::Problems {
            source: biomcp_types::Source::Monarch,
            record: crate::mapped::record(&id),
            list: Vec::new(),
        };
        let subject = row.subject.unwrap_or_default();
        let best = similarity
            .and_then(|s| s.object_best_matches)
            .and_then(Field::value)
            .unwrap_or_default();
        let best_matches = best_matches(&best, terms, &mut found);
        items.push({
            let mut record = PhenotypeMatch::new(items.len() as u32 + 1, id, score);
            record.label = found.field("subject.name", subject.name);
            record.category = found.field("subject.category", subject.category);
            record.subject_to_object_score =
                found.field("subject_to_object_score", row.subject_to_object_score);
            record.object_to_subject_score =
                found.field("object_to_subject_score", row.object_to_subject_score);
            record.best_matches = best_matches.into();
            record
        });
        problems.append(&mut found.list);
    }
    let unknown = unknown(terms, &labels, termset_seen);
    let terms = terms
        .iter()
        .map(|term| {
            let mut record = PhenotypeMatchTerm::new(term.clone());
            record.label = labels.get(term.as_str()).cloned().flatten();
            record
        })
        .collect();
    (items, terms, unknown, empty, method, problems, refusals)
}

type Labels = BTreeMap<String, Option<Box<str>>>;
/// Keep the first label Monarch gave each queried term across rows.
fn collect_labels(set: &BTreeMap<String, Field<Term>>, labels: &mut Labels) {
    for (key, term) in set {
        let label = term
            .as_ref()
            .and_then(|term| term.label.as_ref())
            .and_then(Field::as_ref)
            .cloned();
        let entry = labels.entry(key.clone()).or_insert(None);
        if entry.is_none() {
            *entry = label;
        }
    }
}
/// Each distinct queried term's best match, in caller order.
fn best_matches(
    best: &BTreeMap<String, Field<BestMatch>>,
    terms: &[HpId],
    found: &mut crate::mapped::Problems,
) -> Vec<PhenotypeBestMatch> {
    let mut out = Vec::new();
    let mut seen = Vec::new();
    for term in terms {
        if seen.contains(&term.as_str()) {
            continue;
        }
        seen.push(term.as_str());
        if let Some(found_match) = best.get(term.as_str()).and_then(Field::as_ref)
            && let Some(mapped) = found_match.mapped(term, found)
        {
            out.push(mapped);
        }
    }
    out
}
/// Monarch lists a term it does not know without a label and ranks without it.
fn unknown(terms: &[HpId], labels: &Labels, termset_seen: bool) -> Vec<HpId> {
    let mut out: Vec<HpId> = Vec::new();
    for term in terms {
        let unlabeled = match labels.get(term.as_str()) {
            Some(label) => label.is_none(),
            None => termset_seen,
        };
        if unlabeled && !out.contains(term) {
            out.push(term.clone());
        }
    }
    out
}
