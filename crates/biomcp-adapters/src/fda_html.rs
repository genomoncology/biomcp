//! Read visible cells from a fixed-column FDA HTML table.
use crate::{
    Mapped, Refusal,
    fda_dsc::html::{attribute, visible},
    mapped::Problems,
};
use biomcp_decode::BadReply;

/// A cell's visible wording and markup for reading its links.
#[derive(Debug, Clone)]
pub(crate) struct Cell<'a> {
    pub text: String,
    pub html: &'a str,
    span: usize,
}

/// A matched HTML table: its accepted heading row and its expanded body rows.
pub(crate) type Table<'a, const N: usize> = ([Cell<'a>; N], Vec<[Cell<'a>; N]>);

/// Read the first matching table (with its matched heading row) and disclose later tables with
/// the same headings.
pub(crate) fn table<'a, const N: usize>(
    body: &'a str,
    source: biomcp_types::Source,
    url: &str,
    accepts: impl Fn([&str; N]) -> bool,
) -> Result<Mapped<Table<'a, N>>, BadReply> {
    let mut value = None;
    let mut problems = Problems {
        source,
        record: crate::mapped::record(url),
        list: Vec::new(),
    };
    let mut refusals = Refusal::None;
    for (index, fragment) in body.split("<table").skip(1).enumerate() {
        let table = fragment.split_once("</table>");
        let contents = table.map_or(fragment, |(contents, _)| contents);
        let mut rows = contents.split("<tr").skip(1);
        let mut header = None;
        let found = rows.by_ref().any(|row| {
            cells(row).and_then(as_row::<N>).is_ok_and(|head| {
                let matched = accepts(head.each_ref().map(|cell| cell.text.as_str()));
                if matched {
                    header = Some(head);
                }
                matched
            })
        });
        let Some(header) = header.filter(|_| found) else {
            continue;
        };
        if value.is_some() {
            problems.member::<(), _>(&format!("tables.{}", index + 1), Err(()), &mut refusals);
        } else {
            table.ok_or(BadReply)?;
            value = Some((header, table_rows(rows)?));
        }
    }
    Ok(Mapped {
        value: value.ok_or(BadReply)?,
        problems: problems.list,
        refusals,
    })
}

/// Read the first matching table and disclose later tables with the same headings.
pub(crate) fn rows<'a, const N: usize>(
    body: &'a str,
    source: biomcp_types::Source,
    url: &str,
    accepts: impl Fn([&str; N]) -> bool,
) -> Result<Mapped<Vec<[Cell<'a>; N]>>, BadReply> {
    let table = table(body, source, url, accepts)?;
    Ok(Mapped {
        value: table.value.1,
        problems: table.problems,
        refusals: table.refusals,
    })
}

fn table_rows<'a, const N: usize>(
    rows: impl Iterator<Item = &'a str>,
) -> Result<Vec<[Cell<'a>; N]>, BadReply> {
    let mut carried: [Option<(usize, Cell<'_>)>; N] = std::array::from_fn(|_| None);
    let rows = rows
        .map(|row| expanded(cells(row)?, &mut carried))
        .collect::<Result<Vec<_>, BadReply>>()?;
    if carried.into_iter().any(|slot| slot.is_some()) {
        return Err(BadReply);
    }
    Ok(rows
        .into_iter()
        .filter(|row| row.iter().any(|cell| !cell.text.is_empty()))
        .collect())
}

fn as_row<const N: usize>(cells: Vec<Cell<'_>>) -> Result<[Cell<'_>; N], BadReply> {
    cells.try_into().map_err(|_| BadReply)
}

fn cells(row: &str) -> Result<Vec<Cell<'_>>, BadReply> {
    let (row, _) = row.split_once("</tr>").ok_or(BadReply)?;
    row.match_indices('<')
        .filter_map(|(at, _)| {
            let (tag, content) = row.get(at + 1..)?.split_once('>')?;
            let end = match tag.split_ascii_whitespace().next()? {
                "td" => "</td>",
                "th" => "</th>",
                _ => return None,
            };
            Some(cell(tag, content, end))
        })
        .collect()
}

fn cell<'a>(tag: &str, content: &'a str, end: &str) -> Result<Cell<'a>, BadReply> {
    if attribute(tag, "colspan").is_some_and(|width| width != "1") {
        return Err(BadReply);
    }
    let (html, _) = content.split_once(end).ok_or(BadReply)?;
    let span = attribute(tag, "rowspan")
        .unwrap_or("1")
        .parse()
        .map_err(|_| BadReply)?;
    Ok(Cell {
        text: visible(html),
        html,
        span,
    })
}

fn expanded<'a, const N: usize>(
    cells: Vec<Cell<'a>>,
    carried: &mut [Option<(usize, Cell<'a>)>; N],
) -> Result<[Cell<'a>; N], BadReply> {
    let mut cells = cells.into_iter();
    let row = carried
        .iter_mut()
        .map(|slot| {
            let (remaining, cell) = match slot.take() {
                Some(previous) => previous,
                None => {
                    let cell = cells.next().ok_or(BadReply)?;
                    (cell.span, cell)
                }
            };
            if remaining > 1 {
                *slot = Some((remaining - 1, cell.clone()));
            }
            Ok(cell)
        })
        .collect::<Result<Vec<_>, BadReply>>()?;
    if cells.next().is_some() {
        return Err(BadReply);
    }
    as_row(row)
}

/// Page links paired with their visible labels.
pub(crate) fn anchors(body: &str) -> impl Iterator<Item = (&str, String)> {
    body.split("<a ").skip(1).filter_map(|link| {
        let (tag, content) = link.split_once('>')?;
        let (label, _) = content.split_once("</a>")?;
        let path = attribute(tag, "href").or_else(|| {
            tag.strip_prefix("href=\"")?
                .split_once('"')
                .map(|(value, _)| value)
        })?;
        Some((path, visible(label)))
    })
}

#[cfg(feature = "fetch")]
/// FDA drug page paths paired with their visible labels.
pub(crate) fn links(body: &str) -> impl Iterator<Item = (&str, String)> {
    anchors(body).filter_map(|(path, label)| {
        let path = path.strip_prefix(crate::fda_dsc::SITE).unwrap_or(path);
        path.starts_with("/drugs/").then_some((path, label))
    })
}

#[cfg(feature = "fetch")]
/// Read HTML over the checked fetch layer, optionally from the local cache alone.
pub(crate) fn read(
    leg: &biomcp_fetch::Leg<'_>,
    endpoint: &biomcp_fetch::Endpoint,
    source: biomcp_types::Source,
    cache_only: bool,
) -> Result<String, biomcp_fetch::RequestError> {
    use biomcp_fetch::{DocumentMedia, Input, Read};
    let read = Read::bytes().document_media(DocumentMedia::Html);
    let read = if cache_only { read.cache_only() } else { read };
    let bytes = leg.call(endpoint, Input::Params(&[]), read)?.value.0;
    String::from_utf8(bytes).map_err(|_| biomcp_fetch::bad_reply(source, None))
}
