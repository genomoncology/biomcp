//! Read a Structured Product Label XML document directly from DailyMed when openFDA lacks it.
use super::{LABEL_SPEC, spl_parse};
use crate::openfda_label::{self, DailyMedSpl};
use biodata::{DrugId, PublisherDate, Text};
use biomcp_fetch::{
    BadReply, Freshness, Input, Leg, Read, Reply, ReplyMetadata, RequestError, xml::XmlReply,
};
use biomcp_types::{Reason, Source};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Maximum SPL XML document size read for one label.
pub(super) const MAX_BYTES: u64 = 8 * 1024 * 1024;

const SPL_XML: biomcp_fetch::Endpoint = LABEL_SPEC
    .get("/")
    // The .xml route selects the representation and rejects application/xml with HTTP 406.
    .accept("*/*")
    .fresh(Freshness::Days(1))
    .bytes(MAX_BYTES);

/// One DailyMed SPL label with its transport metadata.
#[derive(Debug)]
pub struct SplLabel {
    /// Parsed SPL record sharing openFDA's section, subsection and excerpt surface.
    pub record: openfda_label::Record,
    /// Original retrieval metadata for the DailyMed XML reply.
    pub metadata: ReplyMetadata,
}

/// Fetch one SPL set's XML from DailyMed; returns `Ok(None)` when DailyMed reports 404.
pub fn spl(leg: &Leg<'_>, set: &DrugId) -> Result<Option<SplLabel>, RequestError> {
    if !biomcp_types::DrugSource::OpenfdaLabel.accepts(set) {
        return Err(biomcp_fetch::bad_reply(Source::Dailymed, Some(200)));
    }
    let endpoint = SPL_XML
        .clone()
        .with_path(format!("/dailymed/services/v2/spls/{set}.xml"))
        .map_err(|_| biomcp_fetch::bad_reply(Source::Dailymed, None))?;
    match leg.call(
        &endpoint,
        Input::Params(&[]),
        Read::<SplDocument>::xml().check(&|doc| doc.matches(set)),
    ) {
        Ok(received) => {
            let record = received
                .value
                .into_record()
                .map_err(|_| biomcp_fetch::bad_reply(Source::Dailymed, Some(200)))?;
            Ok(Some(SplLabel {
                record,
                metadata: received.meta,
            }))
        }
        Err(RequestError::Source(error)) if error.reason == Reason::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct SplDocument {
    pub(super) id: Option<DrugId>,
    pub(super) set_id: Option<DrugId>,
    pub(super) version: Option<String>,
    pub(super) effective_time: Option<String>,
    pub(super) brand_names: Vec<String>,
    pub(super) generic_names: Vec<String>,
    pub(super) application_numbers: Vec<String>,
    pub(super) routes: Vec<String>,
    pub(super) original_packager_ndcs: Vec<String>,
    #[serde(skip)]
    pub(super) titles: openfda_label::SplTitles,
    pub(super) sections: BTreeMap<String, Vec<String>>,
}

impl SplDocument {
    fn matches(&self, set: &DrugId) -> Result<(), BadReply> {
        let Some(set_id) = &self.set_id else {
            return Err(BadReply);
        };
        let Some(id) = &self.id else {
            return Err(BadReply);
        };
        if set_id != set
            || !biomcp_types::DrugSource::OpenfdaLabel.accepts(set_id)
            || !biomcp_types::DrugSource::OpenfdaLabel.accepts(id)
        {
            return Err(BadReply);
        }
        Ok(())
    }

    fn into_record(self) -> Result<openfda_label::Record, BadReply> {
        let id = self.id.ok_or(BadReply)?;
        let set_id = self.set_id.ok_or(BadReply)?;
        let mut p = crate::mapped::Problems {
            source: Source::Dailymed,
            record: crate::mapped::record(&id),
            list: Vec::new(),
        };
        let version = self
            .version
            .and_then(|v| p.optional("version", Some(Text::new(&v))));
        let effective_time = self.effective_time.map(|raw| {
            let parsed = p.optional("effective_time", Some(crate::drugsfda::date(&raw)));
            PublisherDate::read(&raw, parsed)
        });
        let admit_list = |p: &mut crate::mapped::Problems, field: &str, values: Vec<String>| {
            values
                .into_iter()
                .filter_map(|v| p.optional(field, Some(crate::native_text::NativeText::parse(&v))))
                .collect::<Vec<_>>()
        };
        let brand_names = admit_list(&mut p, "brand_name", self.brand_names);
        let generic_names = admit_list(&mut p, "generic_name", self.generic_names);
        let application_numbers =
            admit_list(&mut p, "application_number", self.application_numbers);
        let routes = admit_list(&mut p, "route", self.routes);
        let original_packager_ndcs = admit_list(
            &mut p,
            "original_packager_product_ndc",
            self.original_packager_ndcs,
        );
        openfda_label::Record::from_dailymed(DailyMedSpl {
            id,
            set_id,
            version,
            effective_time,
            brand_names,
            generic_names,
            application_numbers,
            routes,
            original_packager_ndcs,
            titles: self.titles,
            sections: self.sections,
            problems: p.list,
        })
    }
}

impl Reply for SplDocument {
    fn check(&self) -> Result<(), BadReply> {
        if self.id.is_some() && self.set_id.is_some() {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}

impl XmlReply for SplDocument {
    fn decode_xml(xml: &str) -> Result<Self, BadReply> {
        spl_parse::decode(xml)
    }
}
