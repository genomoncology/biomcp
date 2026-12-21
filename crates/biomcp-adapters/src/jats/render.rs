//! Place body tables after their first citing group, then append floats-group tables and
//! figure captions as ordinary parts in document order.
use super::{BodyRow, blocks, body, parts::Part, table};
use crate::xml_element::Element;
use biomcp_decode::BadReply;
use std::collections::{BTreeMap, BTreeSet};

/// What parts of the JATS document the reader actually read into `parts`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Scope {
    pub(super) sections: bool,
    pub(super) tables: bool,
    pub(super) unread_table_rows: bool,
    pub(super) figure_captions: bool,
    pub(super) unread_back_tables: bool,
}

impl Scope {
    pub(super) fn describe(&self, prefix: &str) -> String {
        let mut items = Vec::new();
        if self.sections {
            items.push("body sections");
        }
        if self.tables {
            if self.unread_table_rows {
                items.push("tables (some table rows unavailable)");
            } else {
                items.push("tables");
            }
        } else if self.unread_table_rows {
            items.push("table captions (table rows unavailable)");
        }
        if self.figure_captions {
            items.push("figure captions");
        }
        let mut text = match items.as_slice() {
            [] => format!("{prefix} body (no readable text)"),
            [only] => format!("{prefix} {only}"),
            [first, second] => format!("{prefix} {first} and {second}"),
            [first, second, third] => format!("{prefix} {first}, {second} and {third}"),
            _ => format!("{prefix} {}", items.join(", ")),
        };
        if self.unread_back_tables {
            text.push_str(" (back-matter tables not read)");
        }
        text
    }

    fn record_table(&mut self, has_rows: bool) {
        if has_rows {
            self.tables = true;
        } else {
            self.unread_table_rows = true;
        }
    }
}

pub(super) fn body(
    node: Element<'_>,
    floats_groups: &[Element<'_>],
    unread_back_tables: bool,
    problems: &mut crate::mapped::Problems,
) -> Result<(Vec<Part>, Vec<BodyRow>, Scope), BadReply> {
    let tables = blocks::descendants(node.0, "table-wrap")?;
    let mut identities = BTreeMap::new();
    for (index, table) in tables.iter().enumerate() {
        if let Some(id) = table.attr("id")?
            && identities.insert(id, index).is_some()
        {
            return Err(BadReply);
        }
    }
    let mut emitted = BTreeSet::new();
    let mut parts = Vec::new();
    let mut rows = body::Rows::default();
    let mut scope = Scope {
        unread_back_tables,
        ..Scope::default()
    };
    for (name, node) in blocks::body_nodes(node.0)? {
        if matches!(name.as_str(), "table-wrap" | "table-wrap-group") {
            continue;
        }
        let start = parts.len();
        for group in body::groups(&name, node, problems)? {
            let cited: Vec<_> = group
                .table_refs
                .iter()
                .filter_map(|id| identities.get(id.as_str()).copied())
                .collect();
            let path = group.path.clone();
            scope.sections |= group.has_section_text;
            scope.figure_captions |= group.has_figure;
            body::append(&mut parts, group, &mut rows, problems)?;
            for index in cited {
                if emitted.insert(index) {
                    let (group, has_rows) =
                        table::group(*tables.get(index).ok_or(BadReply)?, &path, problems)?;
                    scope.record_table(has_rows);
                    body::append(&mut parts, group, &mut rows, problems)?;
                }
            }
        }
        if name == "sec" {
            let end = parts.len();
            for (index, part) in parts.iter_mut().enumerate().skip(start) {
                part.continuation = index + 1 < end;
            }
        }
    }
    for (index, table) in tables.into_iter().enumerate() {
        if !emitted.contains(&index) {
            let (group, has_rows) = table::group(table, &[], problems)?;
            scope.record_table(has_rows);
            body::append(&mut parts, group, &mut rows, problems)?;
        }
    }
    for floats_group in floats_groups {
        floats(*floats_group, &mut parts, &mut rows, &mut scope, problems)?;
    }
    Ok((parts, rows.values, scope))
}

fn floats(
    node: Element<'_>,
    parts: &mut Vec<Part>,
    rows: &mut body::Rows,
    scope: &mut Scope,
    problems: &mut crate::mapped::Problems,
) -> Result<(), BadReply> {
    for (name, child) in blocks::body_nodes(node.0)? {
        match name.as_str() {
            "table-wrap" => {
                let (group, has_rows) = table::group(child, &[], problems)?;
                scope.record_table(has_rows);
                body::append(parts, group, rows, problems)?;
            }
            "fig" => {
                if let Some(group) = body::figure_group(child)? {
                    scope.figure_captions = true;
                    body::append(parts, group, rows, problems)?;
                }
            }
            "fig-group" => {
                let before = parts.len();
                floats(child, parts, rows, scope, problems)?;
                if parts.len() == before
                    && let Some(group) = body::figure_group(child)?
                {
                    scope.figure_captions = true;
                    body::append(parts, group, rows, problems)?;
                }
            }
            _ => floats(child, parts, rows, scope, problems)?,
        }
    }
    Ok(())
}
