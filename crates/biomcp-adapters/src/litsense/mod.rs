//! LitSense2 sentence resemblance in the provider's original order.
use crate::raw::Field;
use biodata::Text;
use biomcp_types::ArticleSentence;
use serde::Deserialize;
fetch! {
use crate::{
    Mapped,
    mapped::{Problems, record},
    quotas,
};
use biomcp_fetch::Input;
use biomcp_fetch::{
    Arg, BadReply, Endpoint, Freshness, KeyUse, Leg, Reply, RequestError, SourceSpec,
};
use biomcp_types::{ArticleItem, ArticleSource, Source};
use std::time::Duration;
/// Public access does not grant rights in the sentences returned from publishers.
pub static SPEC: SourceSpec = SourceSpec {
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    terms: biomcp_fetch::Terms {
        name: "NCBI policies; publisher rights in input text",
        url: "https://www.ncbi.nlm.nih.gov/home/about/policies/",
        usage: biomcp_types::Use::PerRecord,
    },
    source: Source::LitSense,
    base: "https://www.ncbi.nlm.nih.gov/research/litsense2-api",
    key: KeyUse::None,
    quota: &quotas::LITSENSE,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
pub(crate) const SENTENCES: Endpoint = SPEC
    .get("/api/sentences/")
    .fresh(Freshness::Days(1))
    .json_absence();
/// Read one bounded provider reply and keep each paper's first sentence, without score sorting.
pub fn search(leg: &Leg<'_>, term: &str) -> Result<Mapped<Vec<ArticleItem>>, RequestError> {
    Ok(read(leg, term)?.articles)
}

/// One bounded batch before and after deduplication by PMID.
#[derive(Debug)]
pub struct Search {
    /// First sentence per paper, in the original order.
    pub articles: Mapped<Vec<ArticleItem>>,
    /// The provider returned its maximum number of sentences.
    pub capped: bool,
    /// The provider returned its 30%-word-overlap empty-match 404.
    pub no_overlap: bool,
}

fn read(leg: &Leg<'_>, term: &str) -> Result<Search, RequestError> {
    let reply = leg
        .call(
            &SENTENCES,
            Input::Params(&[("query", Arg::Text(term)), ("rerank", Arg::Text("true"))]),
            biomcp_fetch::Read::<SentencesReply>::json()
                .filter_body(&|body| crate::article_rights::litsense(leg, body)),
        )?
        .value;
    let SentencesReply::Hits(reply) = reply else {
        return Ok(Search {
            articles: Mapped {
                refusals: crate::Refusal::None,
                value: Vec::new(),
                problems: Vec::new(),
            },
            capped: false,
            no_overlap: true,
        });
    };
    let capped = reply.0.len() == MAX_SENTENCES;
    let mut items: Vec<ArticleItem> = Vec::new();
    let mut problems = Problems {
        source: Source::LitSense,
        record: None,
        list: Vec::new(),
    };
    let mut refusals = crate::Refusal::None;
    for (index, sentence) in reply.0.into_iter().enumerate() {
        problems.record = None;
        let Some(sentence) = problems.required("pmid", sentence.value()) else {
            refusals = crate::Refusal::Refused;
            continue;
        };
        if items.iter().any(|item| item.pmid == Some(sentence.pmid.0)) {
            continue;
        }
        problems.record = record(sentence.pmid.0);
        let section = problems.field("section", sentence.section);
        let text = problems.source_field("text", sentence.text);
        let refused = sentence.text_withheld == Some(true);
        let unchecked = sentence.text_unchecked == Some(true);
        let empty = refused || unchecked && text.is_none();
        items.push(ArticleItem {
            context_license: None,
            text_withheld: if refused {
                Some(crate::article_rights::withheld(sentence.pmid.0))
            } else {
                unchecked.then(|| crate::article_rights::unchecked(sentence.pmid.0))
            },
            key: biomcp_types::pubmed_key(sentence.pmid.0),
            pmid: Some(sentence.pmid.0),
            found_by: [(ArticleSource::Litsense, (index + 1) as u32)].into(),
            counts: None,
            open_access_source: None,
            open_access_not_checked: false,
            license_not_checked: false,
            access: Default::default(),
            citation: Default::default(),
            contexts: None,
            header: None,
            sentence: (!empty).then_some({
                let mut record = ArticleSentence::default();
                record.license = sentence.license;
                record.section = section;
                record.text = text;
                record
            }),
        });
    }
    Ok(Search {
        articles: Mapped {
            refusals,
            value: items,
            problems: problems.list,
        },
        capped,
        no_overlap: false,
    })
}
}
const MAX_SENTENCES: usize = 100;
const NO_OVERLAP_DETAIL: &str = "No sentences share at least 30% of words";
#[derive(Deserialize)]
#[serde(untagged)]
enum SentencesReply {
    Hits(Sentences),
    Empty(EmptyReply),
}
#[derive(Deserialize)]
struct EmptyReply {
    detail: String,
}
impl EmptyReply {
    fn is_no_match(&self) -> bool {
        self.detail.contains(NO_OVERLAP_DETAIL)
    }
}
#[derive(Deserialize)]
struct Sentences(Vec<Field<Sentence>>);
// The rights flags are BioMCP's own, added by its rights filter, and the PMID joins a sentence to
// a search row; a conversion of a saved provider reply reads neither.
#[derive(Deserialize)]
struct Sentence {
    #[cfg(feature = "fetch")]
    #[serde(rename = "biomcp_text_withheld")]
    text_withheld: Option<bool>,
    #[cfg(feature = "fetch")]
    #[serde(rename = "biomcp_text_unchecked")]
    text_unchecked: Option<bool>,
    #[serde(rename = "biomcp_license")]
    license: Option<biodata::License>,
    #[cfg(feature = "fetch")]
    pmid: crate::raw::NumericPmid,
    section: Option<Field<Text>>,
    text: Option<Field<crate::native_text::NativeText>>,
}
impl Sentences {
    /// The provider's reply holds at most its stated number of sentences.
    fn bounded(&self) -> bool {
        self.0.len() <= MAX_SENTENCES
    }
}
fetch! {
impl Reply for SentencesReply {
    fn check(&self) -> Result<(), BadReply> {
        match self {
            Self::Hits(sentences) if sentences.bounded() => Ok(()),
            Self::Empty(empty) if empty.is_no_match() => Ok(()),
            _ => Err(BadReply),
        }
    }
    fn check_status(&self, status: u16) -> Result<(), BadReply> {
        match (self, status) {
            (Self::Hits(_), 200) | (Self::Empty(_), 404) => self.check(),
            _ => Err(BadReply),
        }
    }
}
}
/// Turn a saved LitSense2 sentences reply into its BioData sentences, in provider order, with no
/// network. Every readable sentence is kept; BioMCP's search keeps the first per paper.
pub fn to_sentences(reply: &[u8]) -> Result<Vec<ArticleSentence>, crate::ConvertError> {
    let reply: SentencesReply = crate::convert::json(reply)?;
    let sentences = match reply {
        SentencesReply::Hits(sentences) => sentences,
        SentencesReply::Empty(empty) if empty.is_no_match() => return Ok(Vec::new()),
        SentencesReply::Empty(_) => return Err(crate::ConvertError::Decode),
    };
    if !sentences.bounded() {
        return Err(crate::ConvertError::Record);
    }
    Ok(sentences
        .0
        .into_iter()
        .filter_map(Field::value)
        .map(|sentence| {
            let mut record = ArticleSentence::default();
            record.license = sentence.license;
            record.section = sentence.section.and_then(Field::value);
            record.text = sentence.text.and_then(Field::value).map(Into::into);
            record
        })
        .collect())
}

/// Explain LitSense2's 30%-word-overlap rule when it returns its empty-match 404.
pub fn no_overlap_notice() -> String {
    "LitSense found no matching sentences because it requires at least 30% of query words to appear in a single sentence. Try fewer or shorter terms.".into()
}

/// Describe the provider window and say when a full batch may leave articles out.
pub fn window_notice(capped: bool) -> String {
    if capped {
        format!(
            "LitSense returned its top {MAX_SENTENCES} sentences. The page total counts distinct articles in that window. More articles may match."
        )
    } else {
        format!(
            "LitSense returns up to {MAX_SENTENCES} sentences. BioMCP keeps the first sentence per article."
        )
    }
}

fetch! {
/// Search typed article selectors with the original provider word composition.
pub fn search_query(
    leg: &Leg<'_>,
    query: &biomcp_types::ResolvedSearch<biomcp_types::ArticleSearch>,
) -> (Result<Search, RequestError>, String) {
    let term = query
        .gene()
        .map(ToString::to_string)
        .into_iter()
        .chain([query.words()])
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    (read(leg, &term), term)
}

/// Complete source policy and command declaration.
pub(crate) mod decl;
}
