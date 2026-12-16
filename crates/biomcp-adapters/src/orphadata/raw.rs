//! Orphadata product 9 XML files decoded into stored bundle rows.
use super::xml::{
    Disorder, Jdbor, Label, MIN_DISORDERS_REQUIRING_ASSOCIATIONS, Prevalence,
    PrevalenceReferenceList, check_list_count, label, term,
};
use biomcp_decode::BadReply;
use biomcp_fetch::{KeyKind, Keys, Row, encode_bundle_row};
use serde::{Deserialize, Serialize};

/// One disorder from one file, with the file's release date and version.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Native {
    pub(super) code: Option<String>,
    pub(super) name: Option<String>,
    pub(super) disorder_type: Option<String>,
    pub(super) date: String,
    pub(super) version: Option<String>,
    pub(super) prevalence: Vec<NativePrevalence>,
    pub(super) onset: Vec<String>,
    pub(super) inheritance: Vec<String>,
}
/// One published estimate, with every value kept as written.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct NativePrevalence {
    pub(super) id: Option<String>,
    pub(super) source: Option<String>,
    pub(super) kind: Option<String>,
    pub(super) qualification: Option<String>,
    pub(super) class: Option<String>,
    pub(super) value: Option<String>,
    pub(super) geography: Option<String>,
    pub(super) validation: Option<String>,
}
#[derive(Default)]
struct DecodeStats {
    total_associations: usize,
    total_prevalence: usize,
    populated_prevalence: usize,
    prev_refs: usize,
    populated_prev_refs: usize,
}
fn format_prevalence_source(
    legacy: Option<Label>,
    njdbor: Option<PrevalenceReferenceList>,
    stats: &mut DecodeStats,
) -> Result<Option<String>, BadReply> {
    if let Some(text) = label(legacy) {
        return Ok(Some(text));
    }
    let Some(list) = njdbor else {
        return Ok(None);
    };
    check_list_count(list.count.as_deref(), list.items.as_deref())?;
    let mut parts = Vec::new();
    for item in list.items.into_iter().flatten() {
        stats.prev_refs += 1;
        let source = item.source.and_then(|s| label(s.source));
        let Some(reference) = label(item.reference) else {
            continue;
        };
        stats.populated_prev_refs += 1;
        let formatted = match source.as_deref() {
            Some("PMID") if !reference.ends_with("[PMID]") => format!("{reference}[PMID]"),
            _ => reference,
        };
        parts.push(formatted);
    }
    Ok((!parts.is_empty()).then(|| parts.join("_")))
}
fn decode_prevalence(p: Prevalence, stats: &mut DecodeStats) -> Result<NativePrevalence, BadReply> {
    let source = format_prevalence_source(p.source, p.njdbor_references, stats)?;
    let kind = term(p.kind);
    let qualification = term(p.qualification);
    let class = term(p.class);
    let value = label(p.value)
        .or_else(|| label(p.average_value))
        .or_else(|| label(p.case_number))
        .or_else(|| label(p.family_number));
    let geography = term(p.geography)
        .or_else(|| term(p.country))
        .or_else(|| term(p.continent));
    let validation = term(p.validation).or_else(|| match label(p.expert_validation).as_deref() {
        Some("true") => Some("Validated".to_owned()),
        Some("false") => Some("Not yet validated".to_owned()),
        _ => None,
    });
    stats.total_prevalence += 1;
    if kind.is_some() || class.is_some() || value.is_some() {
        stats.populated_prevalence += 1;
    }
    Ok(NativePrevalence {
        id: p.id,
        source,
        kind,
        qualification,
        class,
        value,
        geography,
        validation,
    })
}
impl Native {
    fn from_disorder(
        disorder: Disorder,
        date: &str,
        version: Option<&str>,
        stats: &mut DecodeStats,
    ) -> Result<Self, BadReply> {
        let mut prevalence = Vec::new();
        if let Some(list) = disorder.prevalence {
            check_list_count(list.count.as_deref(), list.items.as_deref())?;
            for item in list.items.into_iter().flatten() {
                prevalence.push(decode_prevalence(item, stats)?);
            }
        }
        if let Some(list) = disorder.njdbor_prevalence {
            check_list_count(list.count.as_deref(), list.items.as_deref())?;
            for assoc in list.items.into_iter().flatten() {
                let item = assoc.prevalence.ok_or(BadReply)?;
                prevalence.push(decode_prevalence(item, stats)?);
            }
        }
        let mut onset = Vec::new();
        if let Some(list) = disorder.onset {
            check_list_count(list.count.as_deref(), list.items.as_deref())?;
            onset.extend(
                list.items
                    .into_iter()
                    .flatten()
                    .filter_map(|v| term(Some(v))),
            );
        }
        if let Some(list) = disorder.njdbor_onset {
            check_list_count(list.count.as_deref(), list.items.as_deref())?;
            for assoc in list.items.into_iter().flatten() {
                let entry = assoc.onset.ok_or(BadReply)?;
                if let Some(name) = term(Some(entry)) {
                    onset.push(name);
                }
            }
        }
        let mut inheritance = Vec::new();
        if let Some(list) = disorder.inheritance {
            check_list_count(list.count.as_deref(), list.items.as_deref())?;
            inheritance.extend(
                list.items
                    .into_iter()
                    .flatten()
                    .filter_map(|v| term(Some(v))),
            );
        }
        if let Some(list) = disorder.njdbor_inheritance {
            check_list_count(list.count.as_deref(), list.items.as_deref())?;
            for assoc in list.items.into_iter().flatten() {
                let entry = assoc.inheritance.ok_or(BadReply)?;
                if let Some(name) = term(Some(entry)) {
                    inheritance.push(name);
                }
            }
        }
        stats.total_associations += prevalence.len() + onset.len() + inheritance.len();
        Ok(Self {
            code: label(Some(disorder.code)),
            name: label(disorder.name),
            disorder_type: term(disorder.disorder_type),
            date: date.to_owned(),
            version: version.map(str::to_owned),
            prevalence,
            onset,
            inheritance,
        })
    }
    /// Stored exact key, matching MONDO's Orphanet cross-reference spelling.
    pub(super) fn key(code: &str) -> String {
        format!("Orphanet:{code}")
    }
}
impl Row for Native {
    fn decode_document(body: &[u8]) -> Result<Vec<String>, BadReply> {
        let text = std::str::from_utf8(body).map_err(|_| BadReply)?;
        let document: Jdbor = quick_xml::de::from_str(text).map_err(|_| BadReply)?;
        document.availability.check()?;
        if document.date.trim().is_empty() {
            return Err(BadReply);
        }
        let disorders = document
            .disorders
            .items
            .filter(|rows| !rows.is_empty())
            .ok_or(BadReply)?;
        let version = document.version.as_deref();
        let mut stats = DecodeStats::default();
        let mut rows = Vec::with_capacity(disorders.len());
        for disorder in disorders {
            rows.push(Self::from_disorder(
                disorder,
                &document.date,
                version,
                &mut stats,
            )?);
        }
        if stats.total_prevalence > 0 && stats.populated_prevalence == 0 {
            return Err(BadReply);
        }
        if stats.prev_refs > 0 && stats.populated_prev_refs == 0 {
            return Err(BadReply);
        }
        if rows.len() >= MIN_DISORDERS_REQUIRING_ASSOCIATIONS && stats.total_associations == 0 {
            return Err(BadReply);
        }
        rows.iter().map(encode_bundle_row).collect()
    }
    fn keys(&self) -> Keys {
        // A missing or non-numeric code gives no key, so admission refuses the row visibly.
        let exact = match self.code.as_deref() {
            Some(code) if code.bytes().all(|b| b.is_ascii_digit()) => {
                vec![(KeyKind::Id, Self::key(code).into())]
            }
            _ => Vec::new(),
        };
        Keys {
            exact,
            words: Vec::new(),
        }
    }
    // Each file carries only its own product: estimates, or onset and inheritance.
    fn check_part(&self, part: &str) -> Result<(), BadReply> {
        let ages = !self.onset.is_empty() || !self.inheritance.is_empty();
        match part {
            super::bundle::PREVALENCE if !ages => Ok(()),
            super::bundle::AGES if self.prevalence.is_empty() => Ok(()),
            _ => Err(BadReply),
        }
    }
}
