use biodata::{Gene, GeneMatch, LocusGroup, MatchKind, Text};

use biomcp_adapters::{Mapped, hgnc};
use biomcp_fetch::{Find, KeyKind, Leg, RequestError};
use biomcp_types::Problem;
use biomcp_types::{GeneHeader, GeneInput, GeneResolution};
use std::collections::BTreeMap;

/// HGNC-approved protein-coding genes can lack UniProt cross-references.
pub(crate) fn needs_uniprot_lookup(gene: &Gene) -> bool {
    gene.uniprot.is_empty() && gene.locus_group == Some(LocusGroup::ProteinCoding)
}

/// Resolve an input against approved HGNC identity before withdrawn identity.
/// Rejected source fields remain visible even when no accepted record remains.
pub(crate) fn resolve(
    leg: &Leg<'_>,
    input: &GeneInput,
) -> Result<Mapped<GeneResolution>, RequestError> {
    let mut problems = Vec::new();
    let mut refusals = biomcp_adapters::Refusal::None;
    let mut candidates = Vec::new();
    match input {
        GeneInput::HgncId(id) => collect(
            leg,
            KeyKind::Id,
            &id.to_string(),
            MatchKind::HgncId,
            &mut candidates,
            &mut problems,
            &mut refusals,
        )?,
        GeneInput::EntrezId(id) => collect(
            leg,
            KeyKind::Xref,
            &format!("entrez:{id}"),
            MatchKind::EntrezId,
            &mut candidates,
            &mut problems,
            &mut refusals,
        )?,
        GeneInput::EnsemblId(id) => collect(
            leg,
            KeyKind::Xref,
            &format!("ensembl:{}", id.base()),
            MatchKind::EnsemblId,
            &mut candidates,
            &mut problems,
            &mut refusals,
        )?,
        GeneInput::Text(text) => {
            collect(
                leg,
                KeyKind::Symbol,
                text.as_str(),
                MatchKind::Symbol,
                &mut candidates,
                &mut problems,
                &mut refusals,
            )?;
            if candidates.is_empty() {
                collect(
                    leg,
                    KeyKind::PreviousSymbol,
                    text.as_str(),
                    MatchKind::PreviousSymbol,
                    &mut candidates,
                    &mut problems,
                    &mut refusals,
                )?;
                collect(
                    leg,
                    KeyKind::Alias,
                    text.as_str(),
                    MatchKind::Alias,
                    &mut candidates,
                    &mut problems,
                    &mut refusals,
                )?;
            }
        }
    }
    let value = if candidates.is_empty() {
        withdrawn(leg, input, &mut problems, &mut refusals)?
    } else {
        resolved(candidates)
    };
    Ok(Mapped {
        refusals,
        value,
        problems,
    })
}
fn withdrawn(
    leg: &Leg<'_>,
    input: &GeneInput,
    problems: &mut Vec<Problem>,
    refusals: &mut biomcp_adapters::Refusal,
) -> Result<GeneResolution, RequestError> {
    let withdrawn = hgnc::withdrawn(leg, input)?;
    refusals.include(withdrawn.refusals);
    append_problems(problems, withdrawn.problems);
    let mut rows = withdrawn.value;
    rows.sort_by_key(|row| row.hgnc_id);
    rows.dedup();
    Ok(match rows.pop() {
        None => GeneResolution::NotFound {},
        Some(record) if rows.is_empty() => GeneResolution::Withdrawn { record },
        Some(last) => {
            rows.push(last);
            GeneResolution::AmbiguousWithdrawn {
                candidates: rows.into(),
            }
        }
    })
}

fn collect(
    leg: &Leg<'_>,
    key: KeyKind,
    text: &str,
    kind: MatchKind,
    candidates: &mut Vec<(Gene, GeneMatch)>,
    problems: &mut Vec<Problem>,
    refusals: &mut biomcp_adapters::Refusal,
) -> Result<(), RequestError> {
    let rows = hgnc::lookup(leg, Find::Exact(key, text))?;
    refusals.include(rows.refusals);
    append_problems(problems, rows.problems);
    candidates.extend(rows.value.into_iter().filter_map(|gene| {
        let text = match_text(&gene, kind, text)?;
        Some((gene, GeneMatch::new(kind, text)))
    }));
    Ok(())
}
fn append_problems(target: &mut Vec<Problem>, values: Vec<Problem>) {
    for problem in values {
        if !target.contains(&problem) {
            target.push(problem);
        }
    }
}
fn match_text(gene: &Gene, kind: MatchKind, input: &str) -> Option<Text> {
    let value = match kind {
        MatchKind::Symbol => gene.symbol.to_string(),
        MatchKind::PreviousSymbol => gene
            .previous_symbols
            .iter()
            .find(|v| v.as_str().eq_ignore_ascii_case(input))?
            .to_string(),
        MatchKind::Alias => gene
            .aliases
            .iter()
            .find(|v| v.as_str().eq_ignore_ascii_case(input))?
            .to_string(),
        MatchKind::HgncId => gene.hgnc_id.to_string(),
        MatchKind::EntrezId => gene.entrez_id?.to_string(),
        MatchKind::EnsemblId => gene.ensembl_id.as_ref()?.to_string(),
        _ => return None,
    };
    Text::new(&value).ok()
}
fn kind_rank(kind: MatchKind) -> u8 {
    match kind {
        MatchKind::PreviousSymbol => 1,
        MatchKind::Alias => 2,
        _ => 0,
    }
}
fn resolved(candidates: Vec<(Gene, GeneMatch)>) -> GeneResolution {
    let mut distinct = BTreeMap::new();
    for (gene, matched) in candidates {
        // Previous-symbol rows are collected before aliases, so first wins.
        distinct.entry(gene.hgnc_id).or_insert((gene, matched));
    }
    let mut values: Vec<_> = distinct.into_values().collect();
    values.sort_by_key(|(gene, matched)| {
        (
            kind_rank(matched.kind),
            gene.locus_group != Some(LocusGroup::ProteinCoding),
            gene.hgnc_id,
        )
    });
    if values.len() == 1
        && let Some((gene, matched)) = values.pop()
    {
        return GeneResolution::Resolved {
            gene: Box::new(gene),
            r#match: matched,
        };
    }
    GeneResolution::Ambiguous {
        candidates: values
            .into_iter()
            .map(|(gene, matched)| GeneHeader {
                gene: gene.into(),
                r#match: Some(matched),
            })
            .collect(),
    }
}

/// The approved genes a typed symbol, alias or previous symbol names, in any letter case, as
/// `get gene` resolves it, so every command that takes a gene answers for the same genes.
/// Ambiguous text gives every candidate; withdrawn or unknown text gives none.
pub(crate) fn named_genes(
    leg: &Leg<'_>,
    text: &str,
) -> Result<Mapped<Vec<(Gene, GeneMatch)>>, RequestError> {
    lookup_name(leg, text).map(|(genes, _)| genes)
}

type Matches = Mapped<Vec<(Gene, GeneMatch)>>;

/// Only a genuine miss may trigger another lookup. Withdrawn names have no current
/// genes either, but HGNC has already answered them.
pub(crate) fn lookup_name(leg: &Leg<'_>, text: &str) -> Result<(Matches, bool), RequestError> {
    let input = GeneInput::new(text).map_err(|_| biomcp_fetch::InputError::Serialization)?;
    let resolved = resolve(leg, &input)?;
    let missing = matches!(resolved.value, GeneResolution::NotFound {})
        && resolved.refusals == biomcp_adapters::Refusal::None;
    let mut problems = resolved.problems;
    let value = match resolved.value {
        GeneResolution::Resolved { gene, r#match } => vec![(*gene, r#match)],
        GeneResolution::Ambiguous { candidates } => {
            let mut genes = Vec::new();
            for candidate in candidates.iter() {
                let rows = hgnc::lookup(
                    leg,
                    Find::Exact(KeyKind::Id, &candidate.gene.hgnc_id.to_string()),
                )?;
                append_problems(&mut problems, rows.problems);
                if let (Some(gene), Some(matched)) =
                    (rows.value.into_iter().next(), candidate.r#match.clone())
                {
                    genes.push((gene, matched));
                }
            }
            genes
        }
        _ => Vec::new(),
    };
    Ok((
        Mapped {
            refusals: resolved.refusals,
            value,
            problems,
        },
        missing,
    ))
}

/// Say which approved symbol a typed alias, previous symbol or other letter case stands for.
pub(crate) fn named_note(text: &str, genes: &[(Gene, GeneMatch)]) -> Option<String> {
    let symbols: Vec<&str> = genes.iter().map(|(gene, _)| gene.symbol.as_str()).collect();
    if symbols.as_slice() == [text] {
        return None;
    }
    match genes {
        [] => None,
        [(gene, matched)] => Some(format!(
            "{}; this answer is for {}.",
            name_fact(text, gene, matched),
            gene.symbol
        )),
        _ => Some(format!(
            "{text} names {} HGNC genes: {}; this answer covers each.",
            symbols.len(),
            symbols.join(", ")
        )),
    }
}

pub(super) fn name_fact(text: &str, gene: &Gene, matched: &GeneMatch) -> String {
    let kind = match matched.kind {
        MatchKind::Alias => "an HGNC alias of",
        MatchKind::PreviousSymbol => "a previous HGNC symbol of",
        _ => "another letter case of the HGNC symbol",
    };
    format!("{text} is {kind} {}", gene.symbol)
}

/// Other current genes that HGNC lists the approved symbol `gene` answers for as an alias or
/// previous symbol, such as NKX2-1 for TTF1 and STK4 for MST1 (1430). The symbol still names
/// its own gene, as HGNC's rules say; these are only named, for a reply's notice.
pub(crate) fn also_named(
    leg: &Leg<'_>,
    gene: &Gene,
) -> Result<Vec<(Gene, GeneMatch)>, RequestError> {
    let text = gene.symbol.as_str();
    let mut others = Vec::new();
    let (mut problems, mut refusals) = (Vec::new(), biomcp_adapters::Refusal::None);
    for (key, kind) in [
        (KeyKind::Alias, MatchKind::Alias),
        (KeyKind::PreviousSymbol, MatchKind::PreviousSymbol),
    ] {
        collect(
            leg,
            key,
            text,
            kind,
            &mut others,
            &mut problems,
            &mut refusals,
        )?;
    }
    let mut seen = vec![gene.hgnc_id];
    others.retain(|(other, _)| {
        let new = !seen.contains(&other.hgnc_id);
        seen.push(other.hgnc_id);
        new
    });
    Ok(others)
}

/// Say that a typed approved symbol is also another gene's alias or previous symbol, and that
/// this answer is for the symbol's own gene; `next` adds that the reply's next step opens the
/// other gene.
pub(crate) fn also_note(gene: &Gene, others: &[(Gene, GeneMatch)], next: bool) -> Option<String> {
    let fact = also_fact(gene, others)?;
    let symbol = gene.symbol.as_str();
    let tail = if next {
        let which = if others.len() == 1 {
            "that gene"
        } else {
            "each"
        };
        format!("; this answer is for {symbol}, and next opens {which}.")
    } else {
        format!("; this answer is for {symbol}.")
    };
    Some(format!("{fact}{tail}"))
}

pub(super) fn also_fact(gene: &Gene, others: &[(Gene, GeneMatch)]) -> Option<String> {
    let list = |kind: MatchKind| {
        let symbols: Vec<&str> = others
            .iter()
            .filter(|(_, matched)| matched.kind == kind)
            .map(|(other, _)| other.symbol.as_str())
            .collect();
        (!symbols.is_empty()).then(|| symbols.join(", "))
    };
    let parts: Vec<String> = [
        list(MatchKind::Alias).map(|genes| format!("an HGNC alias of {genes}")),
        list(MatchKind::PreviousSymbol).map(|genes| format!("a previous HGNC symbol of {genes}")),
    ]
    .into_iter()
    .flatten()
    .collect();
    if parts.is_empty() {
        return None;
    }
    Some(format!("{} is also {}", gene.symbol, parts.join(" and ")))
}
