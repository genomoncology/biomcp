//! Check current set IDs and versions and read DailyMed SPL labels when openFDA lacks them.
mod brand;
mod history;
mod loinc;
mod spl;
mod spl_parse;
mod spl_text;
use biodata::{DrugId, PartialDate, Text};
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Read, Reply, RequestError, SourceSpec};
pub use brand::title_lists_brand;
pub use history::{HistoryVersion, history};
use serde::Deserialize;
pub use spl::{SplLabel, spl};

/// Credential-free NLM lookup for a current Structured Product Label.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::OpenfdaLabel,
    terms: biomcp_fetch::Terms {
        name: "DailyMed REST web services",
        url: "https://dailymed.nlm.nih.gov/dailymed/app-support-web-services.cfm",
        usage: biomcp_types::Use::Open,
    },
    base: "https://dailymed.nlm.nih.gov",
    key: biomcp_fetch::KeyUse::None,
    quota: &crate::quotas::DAILYMED,
    deadline: std::time::Duration::from_secs(4),
    command_budget: None,
};

/// Credential-free NLM Structured Product Label XML document read.
pub static LABEL_SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    source: biomcp_types::Source::Dailymed,
    terms: biomcp_fetch::Terms {
        name: "DailyMed REST web services",
        url: "https://dailymed.nlm.nih.gov/dailymed/app-support-web-services.cfm",
        usage: biomcp_types::Use::Open,
    },
    base: "https://dailymed.nlm.nih.gov",
    key: biomcp_fetch::KeyUse::None,
    quota: &crate::quotas::DAILYMED,
    deadline: std::time::Duration::from_secs(15),
    command_budget: None,
};

/// Source declaration for DailyMed SPL labels read when openFDA lacks them.
pub(crate) static DECL: crate::decl::SourceDecl = crate::decl::SourceDecl {
    spec: &crate::dailymed::LABEL_SPEC,
    display: "DailyMed",
    discovery_aliases: &["DailyMed"],
    registry_order: None,
    probe: crate::decl::Probe::Get(
        "/dailymed/services/v2/spls.json",
        &[("pagesize", Arg::Num(1))],
    ),
    components: &[],
    auxiliary: &[],
    bundles: &[],
    guidance: crate::decl::Guidance {
        deadline: None,
        quota: None,
    },
    key: None,
};

const CURRENT: biomcp_fetch::Endpoint = SPEC
    .get("/dailymed/services/v2/spls.json")
    .fresh(Freshness::Days(1))
    .bytes(128 * 1024);

/// One set's packaging record; live replies of 2026-12-18 are 4 to 6 KB.
const PACKAGING: biomcp_fetch::Endpoint =
    SPEC.get("/").fresh(Freshness::Days(1)).bytes(1024 * 1024);

/// A publisher filter for the current DailyMed SPL catalog.
#[derive(Clone, Copy, Debug)]
pub enum Filter<'a> {
    /// The publisher's brand or generic name lookup.
    Name(&'a Text),
    /// The exact FDA application number.
    Application(&'a DrugId),
    /// The exact SPL set ID.
    Set(&'a DrugId),
}

#[derive(Debug, Deserialize)]
struct Listing {
    data: Vec<CurrentLabel>,
    metadata: Metadata,
}
#[derive(Debug, Deserialize)]
struct Metadata {
    total_elements: usize,
    current_page: usize,
}
/// A set in DailyMed's current label listing, read only through these methods to compare it
/// with an openFDA label.
#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub struct CurrentLabel(LabelRow);
/// The listing row's fields, private to this adapter.
#[derive(Debug, Deserialize)]
struct LabelRow {
    /// The SPL set shared with openFDA.
    setid: DrugId,
    /// The version DailyMed currently lists.
    spl_version: u32,
    /// The publisher's full title, which typically starts with the brand and ingredient.
    title: Text,
    /// The publication date DailyMed lists for this revision, when present.
    published_date: Option<PublishedDate>,
}

#[derive(Debug)]
struct PublishedDate(PartialDate);

impl<'de> Deserialize<'de> for PublishedDate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = Text::deserialize(deserializer)?;
        history::parse_published_date(raw.as_str())
            .map(Self)
            .map_err(serde::de::Error::custom)
    }
}
impl CurrentLabel {
    /// The SPL set shared with openFDA.
    pub fn setid(&self) -> &DrugId {
        &self.0.setid
    }
    /// The version DailyMed currently lists.
    pub fn spl_version(&self) -> u32 {
        self.0.spl_version
    }
    /// The publisher's full title, which typically starts with the brand and ingredient.
    pub fn title(&self) -> &Text {
        &self.0.title
    }
    /// The publication date DailyMed lists for this revision, when stated.
    pub fn published_date(&self) -> Option<PartialDate> {
        self.0.published_date.as_ref().map(|date| date.0)
    }
}
impl Reply for Listing {
    fn check(&self) -> Result<(), BadReply> {
        if self.metadata.current_page == 1 && self.metadata.total_elements >= self.data.len() {
            Ok(())
        } else {
            Err(BadReply)
        }
    }
}

/// Fetch one bounded page. A truncated listing cannot establish which label to choose.
pub fn current(
    leg: &Leg<'_>,
    filter: Filter<'_>,
) -> Result<Option<Vec<CurrentLabel>>, RequestError> {
    let native;
    let (key, value) = match filter {
        Filter::Name(name) => ("drug_name", name.as_str()),
        Filter::Application(id) => {
            native = id.to_string();
            ("application_number", native.as_str())
        }
        Filter::Set(id) => {
            native = id.to_string();
            ("setid", native.as_str())
        }
    };
    let args = [(key, Arg::Text(value))];
    let response = leg.call(&CURRENT, Input::Params(&args), Read::<Listing>::json())?;
    let listing = response.value;
    if let Filter::Set(id) = filter
        && (listing.metadata.total_elements > 1
            || listing.data.iter().any(|row| row.0.setid != *id))
    {
        return Err(biomcp_fetch::bad_reply(SPEC.source, Some(200)));
    }
    Ok((listing.metadata.total_elements == listing.data.len()).then_some(listing.data))
}

#[derive(Debug, Deserialize)]
struct Packaging {
    data: PackagedSet,
}
#[derive(Debug, Deserialize)]
struct PackagedSet {
    setid: DrugId,
    products: Vec<Product>,
}
#[derive(Debug, Deserialize)]
struct Product {
    product_name: Option<Text>,
    product_code: Option<Text>,
}
impl Reply for Packaging {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

fn packaging(leg: &Leg<'_>, set: &DrugId) -> Result<PackagedSet, RequestError> {
    let endpoint = PACKAGING
        .clone()
        .with_path(format!("/dailymed/services/v2/spls/{set}/packaging.json"))
        .map_err(|_| biomcp_fetch::bad_reply(SPEC.source, None))?;
    let found = leg
        .call(&endpoint, Input::Params(&[]), Read::<Packaging>::json())?
        .value
        .data;
    if found.setid != *set {
        return Err(biomcp_fetch::bad_reply(SPEC.source, Some(200)));
    }
    Ok(found)
}

fn distinct_names(products: &[Product]) -> Vec<Text> {
    let mut seen: Vec<String> = Vec::new();
    let mut names = Vec::new();
    for name in products
        .iter()
        .filter_map(|product| product.product_name.as_ref())
    {
        let key = biomcp_types::DrugNameMatch::identity_key(name.as_str());
        if !key.is_empty() && !seen.contains(&key) {
            seen.push(key);
            names.push(name.clone());
        }
    }
    names
}

/// The distinct product names DailyMed publishes for one set, in publisher order.
pub fn product_names(leg: &Leg<'_>, set: &DrugId) -> Result<Vec<Text>, RequestError> {
    let found = packaging(leg, set)?;
    Ok(distinct_names(&found.products))
}

/// The set's distinct published product names when they include the brand under the labeler code
/// of one of the product NDCs given. FDA assigns the code, the part of an NDC before its first
/// hyphen, to one firm, so a match says the set is that firm's own label of the brand.
pub fn packaged_by(
    leg: &Leg<'_>,
    set: &DrugId,
    brand: &Text,
    ndcs: &[String],
) -> Result<Option<Vec<Text>>, RequestError> {
    let found = packaging(leg, set)?;
    let labeler = |ndc: &str| {
        ndc.split_once('-')
            .map(|(code, _)| code.to_owned())
            .filter(|code| !code.is_empty())
    };
    let makers: Vec<String> = ndcs.iter().filter_map(|ndc| labeler(ndc)).collect();
    let matched = found.products.iter().any(|product| {
        product.product_name.as_ref().is_some_and(|name| {
            biomcp_types::DrugNameMatch::same_identity(name.as_str(), brand.as_str())
        }) && product
            .product_code
            .as_ref()
            .and_then(|ndc| labeler(ndc.as_str()))
            .is_some_and(|code| makers.contains(&code))
    });
    Ok(matched.then(|| distinct_names(&found.products)))
}
