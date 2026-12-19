//! Source-specific JATS body mapping after the transport's bounded XML check.
mod markdown;
/// Preserve JATS inline markup in a checked Markdown value.
pub fn markdown(xml: &str) -> Result<biodata::Markdown, biomcp_decode::BadReply> {
    markdown::checked(xml)
}
mod blocks;
pub(crate) mod saved;
mod supplements;
/// The `article` element of a JATS document.
pub(crate) fn article(
    xml: &str,
) -> Result<crate::xml_element::Element<'_>, biomcp_decode::BadReply> {
    blocks::descendants(xml, "article")?
        .into_iter()
        .next()
        .ok_or(biomcp_decode::BadReply)
}
/// Each captioned figure in an article body, in document order; a figure without a label is
/// labelled "Figure".
pub(crate) fn figures(
    body: crate::xml_element::Element<'_>,
    problems: &mut crate::mapped::Problems,
) -> Result<Vec<biodata::FigureCaption>, biomcp_decode::BadReply> {
    let mut figures = Vec::new();
    for fig in blocks::descendants(body.0, "fig")? {
        let Some(caption) = fig.child("caption")? else {
            continue;
        };
        if caption.text()?.trim().is_empty() {
            continue;
        }
        figures.push({
            let mut record = biodata::FigureCaption::new(markdown(caption.0)?);
            record.label = problems.optional(
                "figures.label",
                Some(crate::native_text::admit(
                    &fig.value(&["label"])?.unwrap_or_else(|| "Figure".into()),
                )),
            );
            record
        });
    }
    Ok(figures)
}
/// Each supplementary file an article declares, before any archive confirms it.
pub(crate) fn supplement_files(
    article: crate::xml_element::Element<'_>,
    problems: &mut crate::mapped::Problems,
) -> Result<Vec<biodata::SupplementFile>, biomcp_decode::BadReply> {
    supplements::read(article.0, problems)
}
// Full-text bodies are read only through fetch; saved-reply conversions need captions and
// supplement declarations alone.
fetch! {
mod body;
mod parts;
mod references;
mod render;
const MAX_MARKDOWN_BYTES: usize = 8 * 1024 * 1024;
mod table;
use crate::xml_element::Element;
use biodata::{ArticleFrontMatter, Pmcid, Text};
pub use body::BodyRow;

use biomcp_decode::BadReply;
use biomcp_fetch::{Reply, xml::XmlReply};
pub use crate::text_parts::escaped_prefix;
pub use parts::{Part, Row, TEXT_BYTES, escaped_bytes};
use serde::{Deserialize, Deserializer};
/// Body text with source row boundaries and deterministic reading order.
#[derive(Debug)]
pub struct Body {
    /// Actual refused source bibliography records.
    pub refusals: crate::Refusal,
    /// Source title and article identifiers from article metadata, without an extra lookup;
    /// each identifier keeps its JATS `pub-id-type`, in metadata order.
    pub front: ArticleFrontMatter,
    /// Optional values rejected independently of the document.
    pub problems: Vec<biomcp_types::Problem>,
    /// Own PMC identity when present in JATS metadata.
    pub pmcid: Option<Pmcid>,
    /// Bounded body parts.
    pub parts: Vec<Part>,
    /// Whole original paragraphs and table rows, used to find text across fragment boundaries.
    pub rows: Vec<BodyRow>,
    /// Source bibliography identifiers without inferred citation joins.
    pub references: Vec<biodata::ArticleReference>,
    /// Figure captions in source order.
    pub figures: Vec<biodata::FigureCaption>,
    /// Explicit source supplementary-material declarations.
    pub supplements: Vec<biodata::SupplementFile>,
    scope: render::Scope,
}
impl Body {
    /// Plain description of what elements of this article the reader actually read into `parts`.
    pub fn scope(&self, prefix: &str) -> String {
        self.scope.describe(prefix)
    }
    /// A part row's text, read from its source row's BioData Markdown.
    pub fn fragment(&self, row: &Row) -> &str {
        self.rows
            .get(row.source_row)
            .and_then(|source| source.markdown.as_str().get(row.start..row.end))
            .unwrap_or_default()
    }
}
impl<'de> Deserialize<'de> for Body {
    fn deserialize<D: Deserializer<'de>>(_: D) -> Result<Self, D::Error> {
        Err(serde::de::Error::custom("JATS requires XML"))
    }
}
impl Reply for Body {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}
impl XmlReply for Body {
    fn decode_xml(xml: &str) -> Result<Self, BadReply> {
        let root = article(xml)?;
        let metadata = root.at(&["front", "article-meta"])?;
        let pmcid = own_id(metadata)?;
        let mut problems = crate::mapped::Problems {
            source: biomcp_types::Source::PmcOa,
            record: pmcid.and_then(crate::mapped::record),
            list: Vec::new(),
        };
        let front = header(metadata, &mut problems)?;
        let body = root.child("body")?.ok_or(BadReply)?;
        let floats_groups = root.children("floats-group")?;
        let unread_back_tables = root
            .child("back")?
            .map(|back| blocks::descendants(back.0, "table-wrap"))
            .transpose()?
            .is_some_and(|tables| !tables.is_empty());
        let (parts, rows, scope) =
            render::body(body, &floats_groups, unread_back_tables, &mut problems)?;
        let figures = figures(body, &mut problems)?;
        let mut refusals = crate::Refusal::None;
        let references = references::rows(root.0, &mut problems, &mut refusals)?;
        Ok(Self {
            refusals,
            front,
            pmcid,
            supplements: supplement_files(root, &mut problems)?,
            parts,
            rows,
            references,
            problems: problems.list,
            figures,
            scope,
        })
    }
}
fn own_id(metadata: Option<Element<'_>>) -> Result<Option<Pmcid>, BadReply> {
    let Some(metadata) = metadata else {
        return Ok(None);
    };
    let mut own = None;
    for id in metadata.children("article-id")? {
        if matches!(id.attr("pub-id-type")?.as_deref(), Some("pmc" | "pmcid")) {
            let text = id.text()?;
            let text = if text.starts_with("PMC") {
                text
            } else {
                format!("PMC{text}")
            };
            let checked = text.parse().map_err(|_| BadReply)?;
            if own.is_some_and(|v| v != checked) {
                return Err(BadReply);
            }
            own = Some(checked);
        }
    }
    Ok(own)
}

fn header(
    metadata: Option<Element<'_>>,
    problems: &mut crate::mapped::Problems,
) -> Result<ArticleFrontMatter, BadReply> {
    let Some(metadata) = metadata else {
        return Ok(ArticleFrontMatter::default());
    };
    let title = metadata
        .value(&["title-group", "article-title"])?
        .and_then(|s| problems.optional("title", Some(crate::native_text::admit(&s))));
    let mut ids = Vec::new();
    for id in metadata.children("article-id")? {
        if let Some(kind) = id.attr("pub-id-type")? {
            let value = id.text()?;
            let kind = problems.optional("identifiers.kind", Some(Text::new(&kind)));
            let value = problems.optional("identifiers.value", Some(Text::new(&value)));
            if let (Some(kind), Some(value)) = (kind, value) {
                ids.push(biodata::SourceIdentifier::new(kind, value));
            }
        }
    }
    Ok({
        let mut record = ArticleFrontMatter::default();
        record.title = title;
        record.identifiers = ids.into();
        record
    })
}
}
