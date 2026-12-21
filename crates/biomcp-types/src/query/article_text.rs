use super::gene::{QueryInvalid, present};
use super::validation::present_flags;
use crate::{ArticleInput, Text};
use serde::{Deserialize, Serialize};
/// Read body text. A bare PMID starts at part 1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Fields")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature="schema",
 schemars(with="Fields", extend("x-reply-query-titles"=["ArticleGet"])))]
pub struct ArticleText(Fields);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Fields {
    /// A PubMed ID such as 39214094, a PMC ID such as PMC5606870, or a Europe PMC preprint ID such as PPR1295425.
    #[cfg_attr(feature="schema", schemars(extend("x-positional"=0)))]
    input: ArticleInput,
    /// One-based body part. Bare PMIDs start at 1. Other IDs default to the abstract card.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "u32", range(min = 1)))]
    part: Option<u32>,
    /// Case-insensitive literal text to find.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    find: Option<Text>,
    /// Explicit checked protein substitution. Example: --variant p.V600E.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    variant: Option<Text>,
    /// Save the whole original document to an explicit file or existing folder. Example: --save article-output.
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Text"))]
    save: Option<Text>,
    /// Replace an existing destination only when explicitly requested with save.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    replace: bool,
    /// Number of matching rows already returned.
    #[serde(default)]
    offset: u32,
}
crate::query::validation::checked_query!(ArticleText, Fields);
impl TryFrom<Fields> for ArticleText {
    type Error = QueryInvalid;
    fn try_from(v: Fields) -> Result<Self, QueryInvalid> {
        if matches!(v.input, ArticleInput::Doi(_)) {
            return Err(QueryInvalid::new(&["input"]));
        }
        let selectors = present_flags(&[
            ("part", v.part.is_some()),
            ("find", v.find.is_some()),
            ("variant", v.variant.is_some()),
            ("save", v.save.is_some()),
        ]);
        if selectors.len() > 1 {
            return Err(QueryInvalid::new(&selectors));
        }
        if v.part == Some(0) {
            return Err(QueryInvalid::new(&["part"]));
        }
        if v.find.is_none() && v.variant.is_none() && v.offset != 0 {
            return Err(
                QueryInvalid::new(&["offset"]).with_message(crate::ErrorMessage::ArticleTextPaging)
            );
        }
        if v.replace && v.save.is_none() {
            return Err(QueryInvalid::new(&["replace", "save"]));
        }
        Ok(Self(v))
    }
}
impl ArticleText {
    /// Begin at part 1 for a bare PMID and retain the card default for other IDs.
    pub fn into_request(self) -> crate::Request {
        if self.is_unselected() && !matches!(self.0.input, ArticleInput::Pmid(_)) {
            return crate::Request::GetArticle(crate::ArticleGet::single(self.0.input));
        }
        crate::Request::ArticleText(self)
    }
    /// Read the first body part or fall back to the card for a PMID without selectors.
    pub fn is_default_pmid(&self) -> bool {
        matches!(self.0.input, ArticleInput::Pmid(_)) && self.is_unselected()
    }
    fn is_unselected(&self) -> bool {
        self.0.part.is_none()
            && self.0.find.is_none()
            && self.0.variant.is_none()
            && self.0.save.is_none()
    }
    /// Build the default reader for a checked PubMed ID.
    pub fn from_pmid(id: crate::Pmid) -> Self {
        Self(Fields::new(ArticleInput::Pmid(id)))
    }
    /// Build a part selector used in source continuation actions.
    pub fn part(input: ArticleInput, part: u32) -> Result<Self, QueryInvalid> {
        let mut fields = Fields::new(input);
        fields.part = Some(part);
        fields.try_into()
    }
    /// Build a checked literal selector used in source follow-up actions.
    pub fn finding(input: ArticleInput, find: &str) -> Result<Self, QueryInvalid> {
        let mut fields = Fields::new(input);
        fields.find = Some(Text::new(find).map_err(|_| QueryInvalid::new(&["find"]))?);
        fields.try_into()
    }
    /// Explicit save destination, absent for ordinary reader views.
    pub fn save(&self) -> Option<&Text> {
        self.0.save.as_ref()
    }
    /// Whether replacement was explicitly requested.
    pub fn replace(&self) -> bool {
        self.0.replace
    }
    /// Original checked identity.
    pub fn input(&self) -> &ArticleInput {
        &self.0.input
    }
    /// Selected part.
    pub fn selected_part(&self) -> Option<u32> {
        self.0.part.or_else(|| self.is_default_pmid().then_some(1))
    }
    /// Literal search term.
    pub fn find(&self) -> Option<&Text> {
        self.0.find.as_ref()
    }
    /// Explicit variant selector; the reader validates its private notation before I/O.
    pub fn variant(&self) -> Option<&Text> {
        self.0.variant.as_ref()
    }
    /// Checked hit offset.
    pub fn offset(&self) -> u32 {
        self.0.offset
    }
    /// Continue a find page without changing its selector.
    pub fn page(&self, offset: u32) -> Self {
        let mut v = self.clone();
        v.0.offset = offset;
        v
    }
}
impl Fields {
    fn new(input: ArticleInput) -> Self {
        Self {
            input,
            part: None,
            find: None,
            variant: None,
            offset: 0,
            save: None,
            replace: false,
        }
    }
}
