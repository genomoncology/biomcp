use super::{blocks, markdown, parts::Part};
use crate::xml_element::Element;
use biodata::{ArticleBodyBlock, ArticleBodyPartKind, ArticleParagraph, SourceText, Text};
use biomcp_decode::BadReply;
/// One source row and its rendered representation, before bounded fragmentation.
#[derive(Clone, Debug)]
pub struct BodyRow {
    /// The row's plain and Markdown text, its citations and the paragraphs it holds.
    pub block: ArticleBodyBlock,
    /// This row supplies a table's caption or column headings.
    pub context: bool,
}
impl BodyRow {
    pub(super) fn new(
        paragraphs: Vec<ArticleParagraph>,
        plain: &str,
        markdown: &str,
        references: Box<[Text]>,
        context: bool,
    ) -> Self {
        Self {
            block: {
                let mut record =
                    ArticleBodyBlock::new(SourceText::from(plain), SourceText::from(markdown));
                record.references = references;
                record.paragraphs = paragraphs.into();
                record
            },
            context,
        }
    }
}
impl std::ops::Deref for BodyRow {
    type Target = ArticleBodyBlock;
    fn deref(&self) -> &ArticleBodyBlock {
        &self.block
    }
}
#[derive(Default)]
pub(super) struct Rows {
    pub(super) values: Vec<BodyRow>,
    pub(super) bytes: usize,
}
pub(super) struct Group {
    pub(super) title: Option<String>,
    pub(super) path: Vec<Text>,
    pub(super) kind: ArticleBodyPartKind,
    pub(super) context: Option<String>,
    pub(super) rows: Vec<BodyRow>,
    pub(super) table_refs: Vec<Text>,
    pub(super) has_figure: bool,
    pub(super) has_section_text: bool,
}
impl Group {
    pub(super) fn separator(&self) -> &'static str {
        if self.kind == ArticleBodyPartKind::Table {
            "\n"
        } else {
            "\n\n"
        }
    }
    pub(super) fn section(path: Vec<Text>) -> Self {
        Self {
            title: Some(path.last().map_or("Body", Text::as_str).to_owned()),
            path,
            kind: ArticleBodyPartKind::Section,
            context: None,
            rows: Vec::new(),
            table_refs: Vec::new(),
            has_figure: false,
            has_section_text: false,
        }
    }
}
pub(super) fn section(
    node: Element<'_>,
    ancestors: &[Text],
    problems: &mut crate::mapped::Problems,
) -> Result<Vec<Group>, BadReply> {
    let mut path = ancestors.to_vec();
    let title = node.value(&["title"])?;
    let checked_title = title
        .as_ref()
        .and_then(|title| problems.text("parts.title", Some(title)));
    let invalid_title = title.is_some() && checked_title.is_none();
    if let Some(title) = checked_title {
        path.push(title);
    }
    let mut group = Group::section(path.clone());
    if invalid_title {
        group.title = None;
    }
    if let Some(title) = node.child("title")?.filter(|_| !invalid_title) {
        group.has_section_text = true;
        group.rows.push(BodyRow::new(
            Vec::new(),
            &title.text()?,
            &format!(
                "{} {}",
                "#".repeat(path.len() + 1),
                markdown::inline(title.0)?.trim()
            ),
            super::references::ids(title.0)?,
            false,
        ));
    }
    let mut out = Vec::new();
    for (name, child) in blocks::body_nodes(node.0)? {
        if !matches!(name.as_str(), "sec" | "table-wrap" | "table-wrap-group") {
            group
                .table_refs
                .extend(super::references::table_ids(child.0)?);
        }
        match name.as_str() {
            "title" | "table-wrap" | "table-wrap-group" => {}
            "sec" => {
                if !group.rows.is_empty() {
                    out.push(group);
                }
                out.extend(section(child, &path, problems)?);
                group = Group::section(path.clone());
                if invalid_title {
                    group.title = None;
                }
            }
            "fig" => {
                if let Some(row) = figure(child)? {
                    group.has_figure = true;
                    group.rows.push(row);
                }
            }
            _ => {
                let plain = child.text()?;
                if !plain.trim().is_empty() {
                    group.has_section_text = true;
                    group.rows.push(BodyRow::new(
                        super::references::paragraphs(child.0)?,
                        &plain,
                        markdown::inline(child.0)?.trim(),
                        super::references::ids(child.0)?,
                        false,
                    ));
                }
            }
        }
    }
    if !group.rows.is_empty() {
        out.push(group);
    }
    Ok(out)
}
pub(super) fn figure(fig: Element<'_>) -> Result<Option<BodyRow>, BadReply> {
    let Some(caption) = fig.child("caption")? else {
        return Ok(None);
    };
    let label = figure_label(fig)?;
    let plain = caption.text()?;
    if plain.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(BodyRow::new(
        super::references::paragraphs(caption.0)?,
        &format!("{label} {plain}"),
        &format!(
            "**{}.** {}",
            label.trim_end_matches('.'),
            markdown::inline(caption.0)?.trim()
        ),
        super::references::ids(caption.0)?,
        false,
    )))
}
fn figure_label(fig: Element<'_>) -> Result<String, BadReply> {
    Ok(fig
        .value(&["label"])?
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "Figure".into()))
}
pub(super) fn figure_group(fig: Element<'_>) -> Result<Option<Group>, BadReply> {
    let Some(row) = figure(fig)? else {
        return Ok(None);
    };
    Ok(Some(Group {
        title: Some(figure_label(fig)?),
        path: Vec::new(),
        kind: ArticleBodyPartKind::Section,
        context: None,
        rows: vec![row],
        table_refs: Vec::new(),
        has_figure: true,
        has_section_text: false,
    }))
}
pub(super) fn append(
    parts: &mut Vec<Part>,
    group: Group,
    rows: &mut Rows,
    problems: &mut crate::mapped::Problems,
) -> Result<(), BadReply> {
    super::parts::append(parts, group, rows, problems)
}

pub(super) fn groups(
    name: &str,
    node: Element<'_>,
    problems: &mut crate::mapped::Problems,
) -> Result<Vec<Group>, BadReply> {
    if name == "sec" {
        return section(node, &[], problems);
    }
    let mut group = Group::section(Vec::new());
    group.table_refs = super::references::table_ids(node.0)?.into_vec();
    let rendered = if name == "fig" {
        let row = figure(node)?;
        group.has_figure = row.is_some();
        row
    } else {
        let plain = node.text()?;
        if plain.trim().is_empty() {
            None
        } else {
            group.has_section_text = true;
            Some(BodyRow::new(
                super::references::paragraphs(node.0)?,
                &plain,
                markdown::inline(node.0)?.trim(),
                super::references::ids(node.0)?,
                false,
            ))
        }
    };
    if let Some(row) = rendered {
        group.rows.push(row);
    }
    Ok(vec![group])
}
