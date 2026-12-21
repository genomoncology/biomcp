//! Lossless native cells and applied notices; malformed tables never enter cache.
use super::xml_tree::{Node, document};
use biodata::{VaersNotice, VaersRow, VaersScope, VaersTable};
use biomcp_decode::BadReply;

const MAX_XML: usize = 2 * 1024 * 1024;

#[cfg(feature = "fetch")]
#[derive(serde::Deserialize)]
pub(super) struct Native(pub VaersTable);
#[cfg(feature = "fetch")]
impl biomcp_fetch::Reply for Native {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}
#[cfg(feature = "fetch")]
impl biomcp_fetch::xml::XmlReply for Native {
    fn accepts_media(media: &str) -> bool {
        super::encoding::accepts(media)
    }
    fn normalize_body<'a>(media: &str, body: &'a [u8]) -> std::borrow::Cow<'a, [u8]> {
        super::encoding::normalize(media, body)
    }

    fn decode_xml(xml: &str) -> Result<Self, BadReply> {
        table(xml).map(Self)
    }
}
/// Read one whole CDC WONDER table from its XML text, refusing a malformed or oversized one.
pub(super) fn table(xml: &str) -> Result<VaersTable, BadReply> {
    if xml.len() > MAX_XML {
        return Err(BadReply);
    }
    map(document(xml)?)
}
fn map(page: Node) -> Result<VaersTable, BadReply> {
    let dataset = page.child("dataset")?;
    let response = page.child("response")?;
    let request = response.child("request")?;
    let scope = scope(dataset, request)?;
    let vaccine = request
        .child("variable-selections")?
        .children
        .iter()
        .find(|n| {
            n.name == "variable" && n.attrs.get("code").is_some_and(|v| v.as_ref() == "D8.V14")
        })
        .ok_or(BadReply)?
        .child("value")?
        .attrs
        .clone();
    let grouping = request
        .child("byvariables")?
        .child("variable")?
        .attrs
        .clone();
    let (rows, footer) = table_rows(response.child("data-table")?)?;
    let report_total = page
        .children
        .iter()
        .filter(|n| n.name == "message")
        .find_map(|n| {
            n.text
                .strip_prefix("These results are for ")
                .and_then(|v| v.strip_suffix(" total events."))
        })
        .ok_or(BadReply)?
        .into();
    let measures = dataset
        .children
        .iter()
        .filter(|n| n.name == "measure")
        .filter(|n| {
            n.attrs
                .get("code")
                .is_some_and(|v| matches!(v.as_ref(), "D8.M1" | "D8.M2"))
        })
        .map(|n| n.attrs.clone())
        .collect::<Vec<_>>();
    if measures.len() != 2 {
        return Err(BadReply);
    }
    let mut notices = Vec::new();
    for node in page.children.iter().filter(|n| n.name == "message") {
        notice(node, "message", &mut notices);
    }
    for kind in ["footnotes", "caveats"] {
        for node in &response.child(kind)?.children {
            notice(node, kind, &mut notices);
        }
    }
    Ok({
        let mut record = VaersTable::new(
            vaccine,
            scope,
            grouping,
            dataset.attrs.clone(),
            report_total,
            footer,
        );
        record.measures = measures.into();
        record.measure_metadata = response
            .child("measure-selections")?
            .children
            .iter()
            .map(|n| n.attrs.clone())
            .collect();
        record.rows = rows.into();
        record.notices = notices.into();
        record
    })
}
fn row(node: &Node) -> Result<VaersRow, BadReply> {
    let [label, reports, percent] = node.children.as_slice() else {
        return Err(BadReply);
    };
    if [label, reports, percent]
        .iter()
        .any(|n| n.name != "c" || !n.children.is_empty() || !n.text.trim().is_empty())
    {
        return Err(BadReply);
    }
    Ok(VaersRow::new(
        label.attrs.clone(),
        reports.attrs.clone(),
        percent.attrs.clone(),
    ))
}
fn notice(node: &Node, kind: &str, notices: &mut Vec<VaersNotice>) {
    if !node.text.trim().is_empty() {
        notices.push(VaersNotice::new(kind.into(), node.text.clone().into()));
    }
    for child in &node.children {
        notice(child, kind, notices);
    }
}

fn table_rows(table: &Node) -> Result<(Vec<VaersRow>, VaersRow), BadReply> {
    if table.children.iter().any(|r| r.name != "r") {
        return Err(BadReply);
    }
    let mut rows = table
        .children
        .iter()
        .map(row)
        .collect::<Result<Vec<_>, _>>()?;
    let footer = rows.pop().ok_or(BadReply)?;
    if footer.label.get("c").is_none_or(|v| v.as_ref() != "1")
        || !footer.reports.contains_key("dt")
        || !footer.percent.contains_key("dt")
        || rows.iter().any(|r| {
            !r.label.contains_key("l")
                || !r.reports.contains_key("v")
                || !r.percent.contains_key("v")
        })
    {
        return Err(BadReply);
    }
    Ok((rows, footer))
}

fn scope(dataset: &Node, request: &Node) -> Result<VaersScope, BadReply> {
    let variable = dataset
        .children
        .iter()
        .find(|n| {
            n.name == "variable" && n.attrs.get("code").is_some_and(|v| v.as_ref() == "D8.V12")
        })
        .ok_or(BadReply)?;
    let selected = request
        .child("variable-selections")?
        .children
        .iter()
        .find(|n| {
            n.name == "variable" && n.attrs.get("code").is_some_and(|v| v.as_ref() == "D8.V12")
        })
        .ok_or(BadReply)?
        .child("value")?;
    if selected
        .attrs
        .get("code")
        .is_none_or(|v| v.as_ref() != "00")
    {
        return Err(BadReply);
    }
    let value = variable
        .children
        .iter()
        .find(|n| n.name == "value" && n.attrs.get("code").is_some_and(|v| v.as_ref() == "00"))
        .ok_or(BadReply)?;
    if !value.attrs.contains_key("label") {
        return Err(BadReply);
    }
    Ok(VaersScope::new(variable.attrs.clone(), value.attrs.clone()))
}
