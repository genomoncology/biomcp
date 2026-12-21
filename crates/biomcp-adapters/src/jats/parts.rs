use super::body::{Group, Rows};
use biodata::{ArticleBodyContext, ArticleBodyPart, SourceText};
use biomcp_decode::BadReply;
use biomcp_types::TextPart;
/// Serialized text capacity leaves room for reader envelope and advancing step.
pub const TEXT_BYTES: usize = 12_000;
/// A bounded body part with original row boundaries.
#[derive(Debug)]
pub struct Part {
    /// Public outline metadata.
    pub meta: TextPart,
    /// Source paragraphs or table rows, split only for the output bound.
    pub rows: Vec<Row>,
    /// Source heading ancestry, and a table's caption and column headings for find excerpts.
    pub context: ArticleBodyContext,
    /// Structural separator whose encoded size is included in the part bound.
    pub separator: &'static str,
    /// Following part is a continuation of this source section or table.
    pub continuation: bool,
}
/// Bounded fragment of one original source paragraph or table row. It holds only where the
/// fragment lies; the text stays in the row's BioData Markdown (`Body::fragment` reads it), and
/// concatenating a row's fragments in order gives the whole row.
#[derive(Debug)]
pub struct Row {
    /// Source row index in the document's original rows.
    pub source_row: usize,
    /// Byte offset where the fragment starts in the source row's Markdown.
    pub start: usize,
    /// Byte offset just past the fragment's end in the source row's Markdown.
    pub end: usize,
}
pub(super) fn append(
    out: &mut Vec<Part>,
    group: Group,
    originals: &mut Rows,
    problems: &mut crate::mapped::Problems,
) -> Result<(), BadReply> {
    let mut source = group;
    let incoming = source.rows.iter().try_fold(0usize, |n, r| {
        n.checked_add(r.markdown.as_str().len()).ok_or(BadReply)
    })?;
    originals.bytes = originals
        .bytes
        .checked_add(incoming)
        .filter(|n| *n <= super::MAX_MARKDOWN_BYTES)
        .ok_or(BadReply)?;
    let path_bytes = source
        .path
        .iter()
        .map(|v| escaped_bytes(v.as_str()) + 3)
        .sum::<usize>();
    if path_bytes > TEXT_BYTES - 512 {
        source.path.clear();
        problems.required::<()>("heading_path", None);
    }
    let path_bytes = source
        .path
        .iter()
        .map(|v| escaped_bytes(v.as_str()) + 3)
        .sum::<usize>();
    if source
        .context
        .as_ref()
        .is_some_and(|v| escaped_bytes(v) > TEXT_BYTES - 512 - path_bytes)
    {
        source.context = None;
        problems.required::<()>("context", None);
    }
    let metadata = path_bytes + source.context.as_ref().map_or(0, |v| escaped_bytes(v));
    let budget = TEXT_BYTES - metadata - 256;
    let start = out.len();
    let mut group = Vec::new();
    let mut bytes = 0;
    for row in source.rows.iter() {
        let source_row = originals.values.len();
        let pieces = split(row.markdown.as_str(), budget);
        originals.values.push(row.clone());
        let mut start = 0;
        for piece in pieces {
            let size = escaped_bytes(&piece);
            if !group.is_empty() && bytes + size + escaped_bytes(source.separator()) > budget {
                push(out, &source, std::mem::take(&mut group), bytes, problems)?;
                bytes = 0;
            }
            if !group.is_empty() {
                bytes += escaped_bytes(source.separator());
            }
            bytes += size;
            let end = start + piece.len();
            group.push(Row {
                source_row,
                start,
                end,
            });
            start = end;
        }
    }
    if !group.is_empty() {
        push(out, &source, group, bytes, problems)?;
    }
    let end = out.len();
    for (i, part) in out.iter_mut().enumerate().skip(start) {
        part.continuation = i + 1 < end;
    }
    Ok(())
}
fn push(
    out: &mut Vec<Part>,
    source: &Group,
    rows: Vec<Row>,
    bytes: usize,
    problems: &mut crate::mapped::Problems,
) -> Result<(), BadReply> {
    out.push(Part {
        meta: TextPart {
            number: u32::try_from(out.len() + 1).map_err(|_| BadReply)?,
            part: {
                let mut record = ArticleBodyPart::new(source.kind);
                record.title = source
                    .title
                    .as_ref()
                    .and_then(|v| problems.text("parts.title", Some(v)));
                record
            },
            tokens: u32::try_from((bytes + 2).div_ceil(4)).map_err(|_| BadReply)?,
        },
        rows,
        continuation: false,
        context: {
            let mut record = ArticleBodyContext::default();
            record.heading_path = source.path.clone().into();
            record.table_heading = source.context.as_deref().map(SourceText::from);
            record
        },
        separator: source.separator(),
    });
    Ok(())
}
pub use crate::text_parts::escaped_bytes;
use crate::text_parts::split;
