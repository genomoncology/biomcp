//! The publisher's cancer-site catalog and its sites as BioData records, read the same way by
//! site search and by the saved-reply conversion.
use crate::mapped::Problems;
use crate::native_text::NativeText;
use crate::raw::Field;
use biodata::DiseaseSite;
use biomcp_decode::BadReply;
use serde::Deserialize;
use std::collections::BTreeMap;

/// One publisher site label per catalog code.
type Labels = BTreeMap<String, Field<NativeText>>;

#[derive(Debug, Deserialize)]
pub(super) struct Catalog {
    #[serde(rename = "VariableFormats")]
    pub formats: Formats,
    #[serde(rename = "CancerSites")]
    pub sites: Vec<Field<Site>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct Formats {
    pub site: Option<Field<Labels>>,
    /// The other variables' labels, which only the statistic selectors read.
    #[cfg(feature = "fetch")]
    #[serde(flatten)]
    pub labels: BTreeMap<String, Field<Labels>>,
}
#[derive(Debug, Deserialize)]
pub(super) struct Site {
    pub value: u32,
    pub active: Option<Field<bool>>,
}

/// The sites of one catalog window as records, and whether a site was refused for lacking its
/// own value.
pub(super) fn sites(
    window: Vec<Field<Site>>,
    labels: Option<&Labels>,
    problems: &mut Problems,
) -> Result<(Vec<DiseaseSite>, bool), BadReply> {
    let mut rows = Vec::new();
    let mut refused = false;
    for site in window {
        problems.record = None;
        let Some(site) = problems.field("CancerSites.value", Some(site)) else {
            refused = true;
            continue;
        };
        let code = crate::mapped::text(&site.value.to_string())?;
        problems.record = Some(code.clone());
        let label = problems
            .required(
                "VariableFormats.site",
                labels
                    .and_then(|v| v.get(&site.value.to_string()))
                    .and_then(Field::as_ref)
                    .cloned(),
            )
            .map(Into::into);
        let active = problems.required_field("CancerSites.active", site.active);
        rows.push({
            let mut record = DiseaseSite::new(code);
            record.label = label;
            record.active = active;
            record
        });
    }
    Ok((rows, refused))
}

/// Turn a saved SEER Explorer catalog reply (`get_var_formats.php`) into the BioData sites it
/// lists, in catalog order, with no network. BioMCP's site search maps the same rows the same way.
pub fn to_sites(reply: &[u8]) -> Result<Vec<DiseaseSite>, crate::ConvertError> {
    let catalog: Catalog = crate::convert::json(reply)?;
    let mut problems = Problems {
        source: biomcp_types::Source::Seer,
        record: None,
        list: Vec::new(),
    };
    let labels = problems.field("VariableFormats.site", catalog.formats.site);
    Ok(sites(catalog.sites, labels.as_ref(), &mut problems)?.0)
}
