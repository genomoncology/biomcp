//! Project paper metadata and native identifiers into article rows.
use super::Paper;
use crate::mapped::Problems;
use biodata::ArticleCitation;
use biomcp_types::ArticleItem;

impl Paper {
    /// Whether a supplied identifier used for citation matching was malformed.
    pub fn unreadable_citation_identity(&self, check_pmid: bool, check_doi: bool) -> bool {
        self.problems
            .iter()
            .any(|problem| match problem.field.as_ref() {
                "external_ids" => true,
                "pmid" => check_pmid,
                "doi" => check_doi,
                _ => false,
            })
    }

    /// Map identifiers and source metadata without joining another provider.
    pub fn item(self, problems: &mut Vec<biomcp_types::Problem>) -> ArticleItem {
        problems.extend(self.problems);
        problems.extend(self.citation_problems);
        let ids = self.external_ids;
        let pmid = ids.as_ref().and_then(|v| v.pmid());
        let pmcid = ids.as_ref().and_then(|v| v.pmcid());
        let doi = ids.as_ref().and_then(|v| v.doi().cloned());
        let key = biomcp_types::row_key(pmid, pmcid, doi, None, self.paper_id);
        ArticleItem {
            text_withheld: None,
            context_license: None,
            key,
            pmid,
            header: self.citation,
            counts: None,
            open_access_source: None,
            open_access_not_checked: false,
            license_not_checked: false,
            access: Default::default(),
            sentence: None,
            citation: Default::default(),
            contexts: None,
            found_by: Default::default(),
        }
    }
}

/// What a paper row states, read into BioData's citation record when the row has a title: the
/// venue as its journal and the publication date, or the year when no date is given.
pub(super) struct Stated {
    pub(super) title: Option<crate::native_text::NativeText>,
    pub(super) venue: Option<String>,
    pub(super) year: Option<u16>,
    pub(super) date: Option<biodata::PublisherDate>,
    pub(super) authors: Option<Vec<biodata::AuthorByline>>,
}

impl Stated {
    /// The citation, with a problem for a year or venue that cannot be read.
    pub(super) fn citation(
        self,
        ids: Option<&biodata::ArticleIdentity>,
        p: &mut Problems,
    ) -> Option<ArticleCitation> {
        let date = self.date.or_else(|| {
            self.year
                .and_then(|v| p.optional("date", Some(v.to_string().parse())))
        });
        let title = self.title?;
        let journal = crate::mapped::field_text(
            &mut p.list,
            p.source,
            p.record.clone(),
            "venue",
            self.venue
                .filter(|v| !v.is_empty())
                .map(crate::raw::Field::Value),
        );
        let first = self.authors.as_ref().and_then(|a| a.first());
        Some({
            let mut record =
                ArticleCitation::new(self.authors.as_ref().map_or(0, |a| a.len() as u32));
            record.pmid = ids.and_then(|v| v.pmid());
            record.pmcid = ids.and_then(|v| v.pmcid());
            record.doi = ids.and_then(|v| v.doi().cloned());
            record.title = Some(title.into());
            record.journal = journal;
            record.date = date;

            record.types_unknown = true;
            record.first_author = first.and_then(|a| a.name.clone());
            record.first_author_id = first.and_then(|a| a.id.clone());
            record
        })
    }
}
