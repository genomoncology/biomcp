//! Bounded paging and phrase-excerpt search over parsed EMA label sections and opinion summaries.
use biodata::{DrugLabelHeading, DrugLabelReference, Text};
use biomcp_fetch::{RequestError, bad_reply};
use biomcp_types::{DrugLabelText, Source};

/// Page one EMA section or opinion summary using the same fragment size and budget as US labels.
pub fn page_section(
    reference: DrugLabelReference,
    heading: &str,
    parts: &[String],
    offset: u32,
    limit: u32,
    budget: usize,
) -> Result<DrugLabelText, RequestError> {
    crate::openfda_label::page::label_page_parts(
        Source::Ema,
        reference,
        heading,
        parts
            .iter()
            .enumerate()
            .map(|(index, part)| (index, 0, part.as_str())),
        offset,
        limit,
        budget,
    )
}

/// Search one EMA section or opinion summary using the same phrase matching and excerpts as US labels.
pub fn find_in_parts(
    reference: DrugLabelReference,
    heading: &str,
    parts: &[String],
    terms: &[Text],
    budget: usize,
) -> Result<DrugLabelText, RequestError> {
    let bad = || bad_reply(Source::Ema, Some(200));
    let matches =
        crate::openfda_label::excerpts::excerpts(parts, terms, false, budget).map_err(|_| bad())?;
    Ok(DrugLabelText {
        label: reference,
        heading: DrugLabelHeading::new(heading.parse().map_err(|_| bad())?),
        remaining: None,
        text: "".into(),
        search: Some(matches),
        retrieved: None,
        fragments: Box::default(),
        offset: 0,
        total: None,
    })
}
