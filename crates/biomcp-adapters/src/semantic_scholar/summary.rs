//! Machine-written summaries retain their independent counts and source model.
use crate::mapped::Problems;
use crate::{native_text::NativeText, raw::Field};
use biodata::ArticleTldr;
use serde::Deserialize;

/// The paper reply as Semantic Scholar writes it; its summary and counts become BioData's
/// `ArticleTldr`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PaperSummary {
    // A successful HTTP status can still carry the provider's protocol error.
    error: Option<serde::de::IgnoredAny>,
    #[cfg(feature = "fetch")]
    paper_id: Option<biodata::SemanticScholarId>,
    #[cfg(feature = "fetch")]
    external_ids: Option<Field<super::search::RawIds>>,
    /// Null means the source has no summary.
    tldr: Option<Field<Summary>>,
    /// Independently reported citation count.
    citation_count: Option<Field<u64>>,
    /// Independently reported influential citation count.
    influential_citation_count: Option<Field<u64>>,
}
/// Source summary and model identifier.
#[derive(Debug, Deserialize)]
struct Summary {
    /// Complete source summary.
    text: Option<Field<NativeText>>,
    /// Source model version.
    model: Option<Field<NativeText>>,
}
fetch! {
use biomcp_fetch::{BadReply, Reply};
use biomcp_types::ArticleInput;
impl Reply for PaperSummary {
    fn check(&self) -> Result<(), BadReply> {
        if self.error.is_some() {
            Err(BadReply)
        } else {
            Ok(())
        }
    }
}
impl PaperSummary {
    pub(super) fn check_identity(&self, input: &ArticleInput) -> Result<(), BadReply> {
        let ids = self
            .external_ids
            .as_ref()
            .and_then(Field::as_ref)
            .ok_or(BadReply)?;
        let matches = match input {
            ArticleInput::Pmid(id) => ids.pubmed.as_ref().and_then(Field::as_ref) == Some(id),
            ArticleInput::Pmcid(id) => {
                ids.pmc
                    .as_ref()
                    .and_then(Field::as_ref)
                    .is_some_and(|value| {
                        super::search::parse_pmcid(value).is_ok_and(|parsed| &parsed == id)
                    })
            }
            ArticleInput::Doi(id) => ids
                .doi
                .as_ref()
                .and_then(Field::as_ref)
                .is_some_and(|value| value.as_str().eq_ignore_ascii_case(id.as_str())),
            ArticleInput::EuropePmc(_) => false,
        };
        if self.paper_id.is_some() && matches {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}
}
impl PaperSummary {
    /// Preserve missing counts independently from an available summary.
    pub(crate) fn section(
        self,
        problems: &mut Vec<biomcp_types::Problem>,
    ) -> biomcp_types::Section<ArticleTldr> {
        let mut p = Problems {
            source: biomcp_types::Source::SemanticScholar,
            record: None,
            list: Vec::new(),
        };
        let cited_by = p.field("cited_by", self.citation_count);
        let influential_cited_by = p.field("influential_cited_by", self.influential_citation_count);
        let value = p.field("tldr", self.tldr).map_or(
            biomcp_types::Section::Empty {
                source: biomcp_types::Source::SemanticScholar,
                record: None,
            },
            |summary| biomcp_types::Section::Data {
                source: biomcp_types::Source::SemanticScholar,
                data: {
                    let mut record = ArticleTldr::new(true);
                    record.text = p.source_field("tldr.text", summary.text);
                    record.model = p.source_field("tldr.model", summary.model);
                    record.cited_by = cited_by;
                    record.influential_cited_by = influential_cited_by;
                    record
                },
            },
        );
        problems.extend(p.list);
        value
    }
}

/// Turn a saved Semantic Scholar paper reply (fields `paperId,externalIds,tldr,citationCount,
/// influentialCitationCount`) into its BioData summary, with no network; `None` when the paper has
/// no summary.
pub fn to_tldr(reply: &[u8]) -> Result<Option<ArticleTldr>, crate::ConvertError> {
    let summary: PaperSummary = crate::convert::json(reply)?;
    if summary.error.is_some() {
        return Err(crate::ConvertError::Record);
    }
    Ok(match summary.section(&mut Vec::new()) {
        biomcp_types::Section::Data { data, .. } => Some(data),
        _ => None,
    })
}
