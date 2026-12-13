//! One GenCC submission row and its public conversion.
use crate::native_text::NativeText;
use crate::{Mapped, mapped::Problems, raw::Field};
#[cfg(feature = "fetch")]
use biodata::GeneSymbol;
use biodata::{HgncId, Text};
#[cfg(feature = "fetch")]
use biomcp_fetch::{KeyKind, Keys, Row};
use biomcp_types::{GenccSubmission, Source};
use serde::Deserialize;

/// Turn a saved GenCC submissions export (`/download/action/submissions-export-csv?format=new`,
/// CSV) into BioData submissions, each beside the HGNC gene it is filed under, in file order,
/// with no network. Each submission stays separate, with its submitter's classification as
/// worded; a row without its submission identity, version or gene is left out, as BioMCP leaves
/// it out.
pub fn to_submissions(reply: &[u8]) -> Result<Vec<(HgncId, GenccSubmission)>, crate::ConvertError> {
    let lines =
        biomcp_decode::table::csv(reply, 0, true).map_err(|_| crate::ConvertError::Decode)?;
    Ok(crate::convert::rows::<Submission>(lines)?
        .into_iter()
        .filter_map(|row| row.into_record(None).value)
        .collect())
}

/// One row of the submissions export.
#[derive(Deserialize)]
pub(super) struct Submission {
    gene_curie: Option<Field<HgncId>>,
    // Only the fetch layer's index reads this column.
    #[cfg(feature = "fetch")]
    pub(super) gene_symbol: Option<Field<GeneSymbol>>,
    // The export identifies submissions by sgc_id and version_number.
    // https://thegencc.org/download
    sgc_id: Option<Field<Text>>,
    version_number: Option<Field<Text>>,
    pub(super) disease_curie: Option<Field<Text>>,
    // Only the fetch layer's index reads this column.
    #[cfg(feature = "fetch")]
    pub(super) submitted_as_disease_id: Option<Field<Text>>,
    disease_title: Option<Field<NativeText>>,
    classification_curie: Option<Field<Text>>,
    classification_title: Option<Field<NativeText>>,
    moi_curie: Option<Field<Text>>,
    moi_title: Option<Field<NativeText>>,
    submitter_curie: Option<Field<Text>>,
    submitter_title: Option<Field<NativeText>>,
    submitted_as_date: Option<String>,
    submitted_run_date: Option<String>,
}
#[cfg(feature = "fetch")]
impl Row for Submission {
    fn keys(&self) -> Keys {
        let exact = match self.gene_curie.as_ref().and_then(Field::as_ref) {
            Some(id) => vec![(KeyKind::Id, id.to_string().into())],
            None => self
                .gene_symbol
                .as_ref()
                .and_then(Field::as_ref)
                .map(|symbol| vec![(KeyKind::Symbol, rejected_key(symbol).into())])
                .unwrap_or_default(),
        };
        let mut keys = Keys {
            exact,
            words: Vec::new(),
        };
        let (id, name) = self.disease_keys();
        crate::curation::index(&mut keys, id, name);
        if !keys.exact.is_empty() {
            keys.exact.extend(
                self.submitted_disease_keys()
                    .map(|key| (KeyKind::Alias, key.into())),
            );
        }
        keys
    }
}
impl Submission {
    #[cfg(feature = "fetch")]
    pub(super) fn disease_keys(&self) -> (Option<&str>, Option<&str>) {
        (
            self.disease_curie
                .as_ref()
                .and_then(Field::as_ref)
                .map(Text::as_str),
            self.disease_title
                .as_ref()
                .and_then(Field::as_ref)
                .map(|name| name.as_str()),
        )
    }

    pub(super) fn into_record(
        self,
        requested: Option<HgncId>,
    ) -> Mapped<Option<(HgncId, GenccSubmission)>> {
        let mut cx = Problems {
            source: Source::Gencc,
            record: None,
            list: Vec::new(),
        };
        let id = cx.required_field("sgc_id", self.sgc_id);
        cx.record = id.clone();
        let gene = cx.required_field("gene_curie", self.gene_curie);
        let matches = gene.is_some_and(|gene| requested.is_none_or(|expected| expected == gene));
        if gene.is_some() && !matches {
            cx.required::<()>("gene_curie", None);
        }
        let version = cx.required_field("version_number", self.version_number);
        let mut refusals = crate::Refusal::None;
        let value = match (id, version, gene) {
            (Some(id), Some(version), Some(gene)) if matches => Some((gene, {
                let mut record = GenccSubmission::new(id, version);
                record.disease_id = cx.field("disease_curie", self.disease_curie);
                record.disease = cx.source_field("disease_title", self.disease_title);
                record.classification_id =
                    cx.field("classification_curie", self.classification_curie);
                record.classification =
                    cx.source_field("classification_title", self.classification_title);
                record.mode_of_inheritance_id = cx.field("moi_curie", self.moi_curie);
                record.mode_of_inheritance = cx.source_field("moi_title", self.moi_title);
                record.submitter_id = cx.field("submitter_curie", self.submitter_curie);
                record.submitter = cx.source_field("submitter_title", self.submitter_title);
                record.evaluated_date = cx.text(
                    "submitted_as_date",
                    self.submitted_as_date.as_deref().filter(|v| !v.is_empty()),
                );
                record.submitted_date = cx.text(
                    "submitted_run_date",
                    self.submitted_run_date.as_deref().filter(|v| !v.is_empty()),
                );
                record
            })),
            _ => {
                refusals = crate::Refusal::Refused;
                None
            }
        };
        Mapped {
            refusals,
            value,
            problems: cx.list,
        }
    }
}

// This key scopes a refused HGNC join by an independently checked native symbol.
#[cfg(feature = "fetch")]
pub(super) fn rejected_key(symbol: &GeneSymbol) -> String {
    format!("rejected-hgnc:{symbol}")
}
