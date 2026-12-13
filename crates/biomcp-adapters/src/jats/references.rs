//! Preserve explicit source reference identities for later joins; perform no citation lookup.
use super::blocks;
use biodata::{ArticleParagraph, ArticleReference, SourceText, Text};

use biomcp_decode::BadReply;
/// Each reference list entry with its own label and the PMID and DOI it states, when canonical;
/// an entry is matched only to explicit xref/rid values.
pub(super) fn rows(
    xml: &str,
    problems: &mut crate::mapped::Problems,
    refusals: &mut crate::Refusal,
) -> Result<Vec<ArticleReference>, BadReply> {
    let mut out = Vec::new();
    for reference in blocks::descendants(xml, "ref")? {
        let Some(id) = reference.attr("id")? else {
            *refusals = crate::Refusal::Refused;
            continue;
        };
        let Some(id) = problems.optional("references.id", Some(Text::new(&id))) else {
            *refusals = crate::Refusal::Refused;
            continue;
        };
        let mut row = ArticleReference::new(id);
        for node in blocks::descendants(reference.0, "pub-id")? {
            let value = node.text()?;
            match node.attr("pub-id-type")?.as_deref() {
                Some("pmid") => {
                    row.pmid = problems.optional("references.pmid", Some(value.parse()))
                }
                Some("doi") => row.doi = problems.optional("references.doi", Some(value.parse())),
                _ => {}
            }
        }
        out.push(row);
    }
    Ok(out)
}
pub(super) fn ids(xml: &str) -> Result<Box<[Text]>, BadReply> {
    typed_ids(xml, &["bibr", "ref"])
}
pub(super) fn table_ids(xml: &str) -> Result<Box<[Text]>, BadReply> {
    typed_ids(xml, &["table", "table-wrap"])
}
fn typed_ids(xml: &str, kinds: &[&str]) -> Result<Box<[Text]>, BadReply> {
    let mut out = Vec::new();
    for node in blocks::descendants(xml, "xref")? {
        if !node
            .attr("ref-type")?
            .is_some_and(|kind| kinds.contains(&kind.as_str()))
        {
            continue;
        }
        if let Some(ids) = node.attr("rid")? {
            for id in ids.split_whitespace() {
                let id = Text::new(id).map_err(|_| BadReply)?;
                if !out.contains(&id) {
                    out.push(id);
                }
            }
        }
    }
    Ok(out.into())
}

/// Each original JATS paragraph as Markdown, with its exact xref/rid reference identifiers.
pub(super) fn paragraphs(xml: &str) -> Result<Vec<ArticleParagraph>, BadReply> {
    blocks::descendants(xml, "p")?
        .into_iter()
        .map(|node| {
            Ok({
                let mut record = ArticleParagraph::new(SourceText::from(
                    super::markdown::inline(node.0)?.trim(),
                ));
                record.references = ids(node.0)?;
                record
            })
        })
        .collect()
}
