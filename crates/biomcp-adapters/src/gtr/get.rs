use super::{bundle, map, raw::Native};
use biodata::{
    GtrConditionMention, GtrConditionRow, GtrGeneReference, GtrGeneRow, GtrMethod, GtrTestId,
    GtrTestRelation, GtrTestVersion, Text,
};
use biomcp_fetch::{BundleInfo, Find, KeyKind, Leg, RequestError, SetRow};
use biomcp_types::{DiagnosticGet, DiagnosticSection, GtrCard, Problem};
/// Exact source identity and independent relation collections under one local snapshot.
#[derive(Debug)]
pub struct Record {
    /// Actual refused native records, independent of optional fields.
    pub refusals: crate::Refusal,
    /// Rejected optional source prose, without discarding the native identity.
    pub problems: Vec<Problem>,
    /// Selected card, absent for missing or conflicting identities.
    pub card: Option<GtrCard>,
    /// Conflict supplied before any current flag selection.
    pub conflict: Option<Problem>,
    /// Native relation rows, including rows without a current card.
    pub relations: Vec<GtrTestRelation>,
    /// Gene rows from the exact version's own genes cell, for a requested genes section whose
    /// relation report has none; each holds only its label.
    pub label_genes: Vec<GtrGeneRow>,
    /// Condition rows from the exact version's own conditions cell, for a requested conditions
    /// section whose relation report has none; each holds only its label.
    pub label_conditions: Vec<GtrConditionRow>,
    /// Independent method lists with original indices.
    pub methods: Vec<GtrMethod>,
    /// Stored snapshot identity.
    pub info: BundleInfo,
}
/// Read one exact accession/version; no latest-version fallback, and no refresh of the stored pair.
pub fn get(leg: &Leg<'_>, query: &DiagnosticGet, id: &GtrTestId) -> Result<Record, RequestError> {
    let (rows, info) = bundle::read(leg, Find::Exact(KeyKind::Id, id.as_str()))?;
    super::revision(query.bundle_revision(), &info)?;
    exact_record(leg, query, id, rows, info)
}

/// Result of looking up a GTR accession without a version.
#[derive(Debug)]
pub enum Accession {
    /// The unique version marked current and its exact record.
    Current(GtrTestId, Box<Record>),
    /// The highest recorded version when GTR marks none current.
    Historical {
        /// The last recorded version, read without the XML release; its deletion date is the
        /// native cell, empty when GTR supplied none.
        version: Box<GtrTestVersion>,
        /// Snapshot holding the historical version.
        revision: Option<Box<str>>,
    },
    /// This accession has no readable version records.
    Missing,
    /// GTR identifies more than one version as current.
    Conflict,
}

/// Resolve an accession using the same indexed snapshot as its card and sections.
pub fn get_accession(
    leg: &Leg<'_>,
    query: &DiagnosticGet,
    accession: &Text,
) -> Result<Accession, RequestError> {
    let prefix = format!("{accession}.");
    let (mut rows, info) = bundle::read(leg, Find::Prefix(KeyKind::Id, &prefix))?;
    super::revision(query.bundle_revision(), &info)?;
    let versions = rows.iter().filter_map(|row| match &row.value {
        Native::Version(version) => Some(version),
        _ => None,
    });
    let mut current = versions
        .clone()
        .filter(|version| version.now_current.as_ref() == "1");
    if let Some(version) = current.next() {
        let id = version.test_accession_ver.clone();
        if current.any(|other| other.test_accession_ver != id) {
            return Ok(Accession::Conflict);
        }
        rows.retain(|row| row.value.id() == Some(&id));
        let record = exact_record(leg, query, &id, rows, info)?;
        return Ok(Accession::Current(id, Box::new(record)));
    }
    Ok(versions
        .max_by_key(|version| version_order(&version.test_accession_ver))
        .map_or(Accession::Missing, |last| Accession::Historical {
            // The reply names only the version and its deletion date, so optional text
            // problems in the rest of the row are not reported here.
            version: Box::new(super::version::version(last, None, None, &mut Vec::new())),
            revision: info.content_revision,
        }))
}

// Valid versions contain digits without leading zeroes, so this orders any
// version numerically without narrowing to a fixed-width integer.
fn version_order(id: &GtrTestId) -> (usize, &str) {
    let (_, version) = id.as_str().split_once('.').unwrap_or_default();
    (version.len(), version)
}

fn exact_record(
    leg: &Leg<'_>,
    query: &DiagnosticGet,
    id: &GtrTestId,
    rows: Vec<SetRow<Native>>,
    info: BundleInfo,
) -> Result<Record, RequestError> {
    let mut versions = Vec::new();
    let mut xml = None;
    let mut relations = Vec::new();
    let mut cx = crate::mapped::Problems {
        source: biomcp_types::Source::Gtr,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    for row in rows {
        match row.value {
            Native::Version(v) => versions.push(v),
            Native::Test(x) => xml = xml.or(Some(x)),
            Native::Lab(_) => {}
            Native::Refused(r) => {
                refusals = crate::Refusal::Refused;
                r.disclose(&mut cx);
            }
            Native::Relation(r) => {
                if let Some(relation) = map::relation(&r, &mut cx, &mut refusals) {
                    relations.push(relation);
                }
            }
        }
    }
    let conflict = if versions.len() > 1 {
        Some(super::conflict(id))
    } else {
        None
    };
    let version = versions.first().filter(|_| conflict.is_none());
    let before = cx.list.len();
    cx.record = crate::mapped::record(id);
    let labels = version.map_or_else(Vec::new, |v| {
        version_labels(v, query.section(), &relations, &mut cx)
    });
    let (label_genes, label_conditions) = label_rows(query.section(), labels);
    if cx.list.len() != before {
        refusals = crate::Refusal::Refused;
    }
    let mut problems = cx.list;
    let card = if let Some(v) = version {
        let lab = lab(leg, &v.lab_id, &info)?;
        Some(map::card(v, xml.as_ref(), lab.as_ref(), &mut problems)?)
    } else {
        None
    };
    let methods = version.map(|v| map::methods(v)).unwrap_or_default();
    Ok(Record {
        refusals,
        problems,
        card,
        conflict,
        relations,
        label_genes,
        label_conditions,
        methods,
        info,
    })
}

/// Historical versions can carry labels even when the separate relation report has no rows.
fn version_labels(
    version: &super::raw::VersionRow,
    section: Option<DiagnosticSection>,
    relations: &[GtrTestRelation],
    cx: &mut crate::mapped::Problems,
) -> Vec<Text> {
    let (cell, field) = match section {
        Some(DiagnosticSection::Genes)
            if !relations
                .iter()
                .any(|row| matches!(row, GtrTestRelation::Gene(_))) =>
        {
            (&version.genes, "genes")
        }
        Some(DiagnosticSection::Conditions)
            if !relations
                .iter()
                .any(|row| matches!(row, GtrTestRelation::Condition(_))) =>
        {
            (&version.condition_identifiers, "condition_identifiers")
        }
        _ => return Vec::new(),
    };
    cell.split('|')
        .filter(|value| !value.is_empty())
        .filter_map(|value| cx.checked_text(field, Some(value)))
        .collect()
}
/// The version's own labels as rows of the requested section, holding only the label.
fn label_rows(
    section: Option<DiagnosticSection>,
    labels: Vec<Text>,
) -> (Vec<GtrGeneRow>, Vec<GtrConditionRow>) {
    match section {
        Some(DiagnosticSection::Genes) => (
            labels
                .into_iter()
                .map(|label| GtrGeneRow {
                    test_type: None,
                    unlisted_test_type: None,
                    object_name: label.as_str().into(),
                    gene: GtrGeneReference {
                        label: Some(label),
                        ncbi_gene_id: None,
                    },
                    native_gene_or_snomed_ct_id: None,
                    native_medgen: None,
                    mim_number: "".into(),
                })
                .collect(),
            Vec::new(),
        ),
        Some(DiagnosticSection::Conditions) => (
            Vec::new(),
            labels
                .into_iter()
                .map(|label| GtrConditionRow {
                    test_type: None,
                    unlisted_test_type: None,
                    condition: GtrConditionMention {
                        id: None,
                        label: Some(label),
                    },
                    mim_number: "".into(),
                    snomed_ct_id: "".into(),
                })
                .collect(),
        ),
        _ => (Vec::new(), Vec::new()),
    }
}
/// The laboratory's XML row, read under the card's snapshot.
fn lab(
    leg: &Leg<'_>,
    lab_id: &str,
    info: &BundleInfo,
) -> Result<Option<super::raw::XmlLab>, RequestError> {
    if lab_id.is_empty() {
        return Ok(None);
    }
    let key = super::raw::lab_key(lab_id);
    let (rows, other) = bundle::read(leg, Find::Exact(KeyKind::Xref, &key))?;
    if other.content_revision != info.content_revision {
        return Err(biomcp_fetch::bad_reply(biomcp_types::Source::Gtr, None));
    }
    Ok(rows.into_iter().find_map(|row| match row.value {
        Native::Lab(lab) if *lab.id == *lab_id => Some(lab),
        _ => None,
    }))
}
