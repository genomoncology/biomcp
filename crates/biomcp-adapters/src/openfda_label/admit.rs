//! Keep each valid field of the source label revision.
use super::{
    raw::{Names, Record},
    wire,
};
impl From<wire::Record> for Record {
    fn from(row: wire::Record) -> Self {
        let mut p = crate::mapped::Problems {
            source: biomcp_types::Source::OpenfdaLabel,
            record: crate::mapped::record(&row.id),
            list: Vec::new(),
        };
        let openfda = p
            .field("openfda", row.openfda)
            .map(|v| Names {
                application_number: p
                    .optional_fields("openfda.application_number", v.application_number),
                brand_name: p.optional_fields("openfda.brand_name", v.brand_name),
                generic_name: p.optional_fields("openfda.generic_name", v.generic_name),
                spl_set_id: p.optional_fields("openfda.spl_set_id", v.spl_set_id),
                #[cfg(feature = "fetch")]
                is_original_packager: p
                    .optional_fields("openfda.is_original_packager", v.is_original_packager),
                #[cfg(feature = "fetch")]
                original_packager_product_ndc: p.optional_fields(
                    "openfda.original_packager_product_ndc",
                    v.original_packager_product_ndc,
                ),
                #[cfg(feature = "fetch")]
                route: p.optional_fields("openfda.route", v.route),
            })
            .unwrap_or(Names {
                application_number: None,
                brand_name: None,
                generic_name: None,
                spl_set_id: None,
                #[cfg(feature = "fetch")]
                is_original_packager: None,
                #[cfg(feature = "fetch")]
                original_packager_product_ndc: None,
                #[cfg(feature = "fetch")]
                route: None,
            });
        let effective_time = p.field("effective_time", row.effective_time).map(|v| {
            let parsed = p.optional("effective_time", Some(crate::drugsfda::date(&v)));
            biodata::PublisherDate::read(&v, parsed)
        });
        let sections = row
            .sections
            .into_iter()
            .filter_map(|(heading, value)| {
                if !super::HEADINGS.contains(&heading.as_str()) {
                    return None;
                }
                p.optional_fields(&heading, Some(value))
                    .map(|parts| (heading, parts))
            })
            .collect();
        let mut record = Self {
            source: biomcp_types::Source::OpenfdaLabel,
            id: row.id,
            set_id: row.set_id,
            version: p.field("version", row.version),
            effective_time,
            openfda,
            sections,
            #[cfg(feature = "fetch")]
            titles: None,
            problems: p.list,
        };
        let (_, problems) = record.product_name();
        record.problems.extend(problems);
        record
    }
}
