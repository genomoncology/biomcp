use super::raw::Record as RawRecord;
#[cfg(feature = "fetch")]
use biodata::{Attribution, DrugLabelReference};
use biodata::{DrugIdentityLevel, PartialDate, Text};
use biomcp_decode::BadReply;
#[cfg(feature = "fetch")]
use biomcp_fetch::RequestError;
use biomcp_types::{DrugCard, DrugHeader, DrugSection, DrugSource};
/// A label the live read cannot map is a bad reply from its label service.
#[cfg(feature = "fetch")]
pub(super) fn unreadable_from(
    source: biomcp_types::Source,
) -> impl FnOnce(BadReply) -> RequestError {
    move |_| biomcp_fetch::bad_reply(source, Some(200))
}
impl RawRecord {
    fn url(&self) -> Result<Text, BadReply> {
        format!(
            "https://dailymed.nlm.nih.gov/dailymed/drugInfo.cfm?setid={}",
            self.set_id
        )
        .parse()
        .map_err(|_| BadReply)
    }
    /// Identity comes from the SPL endpoint; no name or field-shape identity join occurs.
    pub(super) fn header(&self) -> Result<DrugHeader, BadReply> {
        self.check()?;
        // Display order: brand, generic, then the product name the label's own text
        // prints; a label with none has no name, never its set ID as one (1060).
        let name = match self
            .openfda
            .brand_name
            .iter()
            .chain(&self.openfda.generic_name)
            .flatten()
            .next()
        {
            Some(name) => Some(name.clone().into()),
            None => self.text_name()?,
        };
        Ok(DrugHeader {
            name_resolution: None,
            matched_name: None,
            matched_sentence: None,
            currency_notice: None,
            name_status: None,
            application_type_status: None,
            identity: {
                let mut record = biodata::DrugIdentity::new(
                    self.set_id.clone(),
                    DrugSource::OpenfdaLabel.source().text(),
                    DrugIdentityLevel::SplSet,
                );
                record.version = self.version.clone();
                record.effective_date = self.effective_time.clone();
                record.application_numbers = self
                    .openfda
                    .application_number
                    .iter()
                    .flatten()
                    .cloned()
                    .map(Into::into)
                    .collect();

                record.name = name;
                record.url = Some(self.url()?);
                record
            },
        })
    }
    /// Version and revision ID remain source-scoped and separate from the set ID.
    #[cfg(feature = "fetch")]
    pub(super) fn reference(&self) -> Result<DrugLabelReference, RequestError> {
        let bad = || biomcp_fetch::bad_reply(self.source, Some(200));
        self.check().map_err(|_| bad())?;
        let url = self.url().map_err(|_| bad())?;
        Ok({
            let mut record = DrugLabelReference::new(self.set_id.clone(), {
                let mut record = Attribution::new(self.source.text());
                record.record = Some(self.id.to_string().parse().map_err(|_| bad())?);
                record.version = self.version.clone();
                record.url = Some(url.clone());
                record
            });
            record.version = self.version.clone();
            record.revised = self.effective_time.clone();
            record.url = Some(url.clone());
            record
        })
    }
    /// An identity-only card does not copy any clinical text or authorization facts.
    pub(super) fn card(&self, retrieved: Option<PartialDate>) -> Result<DrugCard, BadReply> {
        let alternate_names = self
            .openfda
            .brand_name
            .iter()
            .flatten()
            .chain(self.openfda.generic_name.iter().flatten())
            .cloned()
            .map(Into::into)
            .collect();
        let brand_names = self
            .openfda
            .brand_name
            .iter()
            .flatten()
            .cloned()
            .map(Into::into)
            .collect();
        Ok(DrugCard {
            header: self.header()?,
            cross_references: Box::default(),
            parents: Box::default(),
            products: Box::default(),
            formulations: Box::default(),
            retrieved,
            available_sections: if super::HEADINGS
                .iter()
                .any(|name| self.parts(name).is_some())
            {
                vec![DrugSection::Label].into()
            } else {
                Box::default()
            },
            next: Box::default(),
            content_revision: None,
            details: {
                let mut record = biodata::DrugRecordDetails::default();
                record.alternate_names = alternate_names;

                record.brand_names = brand_names;

                record.version = self.version.clone();
                record.updated = self.effective_time.clone();
                record
            },
        })
    }
}

/// Accepted SPL record whose provider fields remain private to the adapter.
#[cfg(feature = "fetch")]
#[derive(Debug)]
pub struct Record(pub(super) super::raw::Record);
#[cfg(feature = "fetch")]
impl Record {
    /// The source that supplied this SPL record (`openfda-label` or `dailymed`).
    pub fn source(&self) -> biomcp_types::Source {
        self.0.source
    }
    /// Rejected nonidentity fields recorded when admitting this SPL record.
    pub fn problems(&self) -> &[biomcp_types::Problem] {
        &self.0.problems
    }
    /// Map the native identity and optional name.
    pub fn header(&self) -> Result<DrugHeader, RequestError> {
        self.0.header().map_err(unreadable_from(self.0.source))
    }
    /// Map a mechanism search row with all brands named by the same label.
    pub fn mechanism_header(&self) -> Result<DrugHeader, RequestError> {
        let mut header = self.0.header().map_err(unreadable_from(self.0.source))?;
        if let Some(brands) = &self.0.openfda.brand_name
            && brands.len() > 1
        {
            let names: Vec<_> = brands.iter().map(|name| name.as_str()).collect();
            header.name = Some(
                Text::from_source(&names.join(", "))
                    .map_err(|_| biomcp_fetch::bad_reply(self.0.source, Some(200)))?,
            );
        }
        Ok(header)
    }
    /// Map the source card and original retrieval date.
    pub fn card(&self, retrieved: Option<PartialDate>) -> Result<DrugCard, RequestError> {
        self.0
            .card(retrieved)
            .map_err(unreadable_from(self.0.source))
    }
    /// The label's recent major changes section, each native element as admitted text, with a
    /// problem for each element that cannot be admitted.
    pub fn recent_major_changes(&self) -> (Box<[Text]>, Vec<biomcp_types::Problem>) {
        self.0.recent_major_changes()
    }
    /// Whether a supported heading has native text.
    pub fn has_heading(&self, heading: &str) -> bool {
        self.0.parts(heading).is_some()
    }
    /// Complete brand identity or generic matching under the fixed single-term rule.
    pub fn exact_name_match(&self, name: &biodata::Text) -> Option<biomcp_types::DrugNameMatch> {
        let exact = |names: &Option<Vec<crate::native_text::NativeText>>| {
            names
                .iter()
                .flatten()
                .any(|n| biomcp_types::DrugNameMatch::same_identity(n.as_str(), name.as_str()))
        };
        let generic = self
            .0
            .openfda
            .generic_name
            .iter()
            .flatten()
            .any(|n| biomcp_types::DrugNameMatch::generic_name(n.as_str(), name.as_str()));
        biomcp_types::DrugNameMatch::from_fields(
            exact(&self.0.openfda.brand_name) && !exact(&self.0.openfda.generic_name),
            generic,
        )
    }
    /// Whether the label carries a brand name other than its generic name; an authorized
    /// generic, sold under its application's approval by the generic name, does not.
    pub fn own_brand(&self) -> bool {
        let names = &self.0.openfda;
        names.brand_name.iter().flatten().any(|brand| {
            !names.generic_name.iter().flatten().any(|generic| {
                biomcp_types::DrugNameMatch::same_identity(brand.as_str(), generic.as_str())
            })
        })
    }
    /// Whether openFDA marks the label as its original packager's; a repackager's copy of the
    /// holder's label is not, and can lag the holder's text.
    pub fn original_packager(&self) -> bool {
        self.0
            .openfda
            .is_original_packager
            .iter()
            .flatten()
            .any(|v| *v)
    }
    /// The original packager's product NDCs a repackager's copy names.
    pub fn original_packager_ndcs(&self) -> impl Iterator<Item = &str> {
        self.0
            .openfda
            .original_packager_product_ndc
            .iter()
            .flatten()
            .map(|ndc| ndc.as_str())
    }
    /// The first sentence of a heading that holds a phrase's words in order, as openFDA matches them.
    pub fn sentence(&self, heading: &str, phrase: &str) -> Result<Option<Text>, RequestError> {
        self.0.sentence(heading, phrase)
    }
    /// Preserve search's existing complete-name and spacing normalization.
    pub fn name_match(&self, name: &biodata::Text) -> Option<biomcp_types::DrugNameMatch> {
        self.0.name_match(name)
    }
    /// Map bounded original label fragments.
    pub fn label(
        &self,
        heading: &str,
        offset: u32,
        limit: u32,
        budget: usize,
    ) -> Result<Option<biomcp_types::DrugLabelText>, RequestError> {
        self.0.label(heading, offset, limit, budget)
    }
}
