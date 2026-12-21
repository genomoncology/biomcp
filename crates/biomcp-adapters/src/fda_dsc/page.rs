//! FDA's index table and one communication page, read only where FDA marks them.
use super::html::{attribute, date, literal_visible, visible};
use crate::{Mapped, Refusal, mapped::Problems};
use biodata::PublisherDate;
use biodata::Text;
use biomcp_decode::BadReply;
use biomcp_types::Source;

/// One row of FDA's index table.
#[derive(Debug, Clone)]
pub(super) struct Listed {
    /// FDA's page identifier (`data-entity-uuid`).
    pub id: Text,
    pub title: Text,
    /// The Date cell is absent, a valid date, or a problem to report for this row.
    pub date: Option<PublisherDate>,
    /// The page's path on www.fda.gov, which the fetch layer reads the page from.
    pub path: String,
    /// The page's address.
    pub url: Text,
}

/// What one communication page states.
#[derive(Debug, Default)]
pub(super) struct Page {
    pub issued: Option<PublisherDate>,
    pub updated: Option<PublisherDate>,
    pub applications: Vec<Text>,
    pub drugs: Vec<Text>,
    /// The page's visible text, which a live read searches and returns; a get refuses a page
    /// without any.
    pub text: String,
}

const TABLE: &str = "summary=\"Drug Safety Communications\"";
const MAIN: &str = "<div class=\"col-md-8\" role=\"main\">";
const CURRENT: &str = "node-current-date";
const DRUGS_AT_FDA: &str = "accessdata.fda.gov/scripts/cder/daf/";

/// Every row of the index table, in FDA's order; `None` when the table is not there.
pub(super) fn index(body: &str) -> Option<Mapped<Vec<Listed>>> {
    let start = body.find(TABLE)?;
    let table = body.get(start..)?;
    let table = table.get(..table.find("</table>")?)?;
    let mut problems = Problems {
        source: Source::FdaDsc,
        record: crate::mapped::record(super::index_url()),
        list: Vec::new(),
    };
    let mut refusals = Refusal::None;
    let value = table
        .split("<tr")
        .skip(1)
        .enumerate()
        .filter_map(|(position, row)| {
            let mut cells = row.split("<td").skip(1);
            let when = cells.next()?;
            let row = cells
                .next()
                .ok_or(BadReply)
                .and_then(|what| listed(when, what));
            problems.member(&format!("index.rows.{}", position + 1), row, &mut refusals)
        })
        .collect();
    Some(Mapped {
        value,
        problems: problems.list,
        refusals,
    })
}

fn listed(when: &str, what: &str) -> Result<Listed, BadReply> {
    let anchor = what
        .get(what.find("<a ").ok_or(BadReply)?..)
        .ok_or(BadReply)?;
    let (tag, inner) = anchor.split_once('>').ok_or(BadReply)?;
    let path = attribute(tag, "href").ok_or(BadReply)?;
    let id = attribute(tag, "data-entity-uuid").ok_or(BadReply)?;
    let title = visible(
        inner
            .get(..inner.find("</a>").ok_or(BadReply)?)
            .ok_or(BadReply)?,
    );
    let date_text = literal_visible(&format!("<td{when}"));
    Ok(Listed {
        id: Text::from_source(id).map_err(|_| BadReply)?,
        date: (!date_text.trim().is_empty()).then(|| date(&date_text)),
        title: Text::from_source(&title).map_err(|_| BadReply)?,
        path: path.to_owned(),
        url: Text::from_source(&format!("{}{path}", super::SITE)).map_err(|_| BadReply)?,
    })
}

/// Whether an index link names one of FDA's `/drugs/` pages, the only pages BioMCP reads for a
/// communication; a `.` or `..` step would leave them, and BioMCP reads no link holding `%`, `\`
/// or a control character.
pub(super) fn drugs_page(path: &str) -> bool {
    path.starts_with("/drugs/")
        && !path.split('/').any(|step| matches!(step, "." | ".."))
        && !path
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | '%'))
}

/// The page's own facts; `None` when its main content is not where FDA puts it.
pub(super) fn page(body: &str) -> Option<Page> {
    let start = body.find(MAIN)? + MAIN.len();
    let main = body.get(start..)?;
    let main = main.get(..main.find(CURRENT).unwrap_or(main.len()))?;
    let words = visible(main);
    let mut out = Page {
        issued: issued(&words),
        updated: updated(body),
        ..Page::default()
    };
    for anchor in main.split("<a ").skip(1) {
        let tag = anchor
            .get(..anchor.find('>').unwrap_or(0))
            .unwrap_or_default();
        let spaced = format!(" {tag}");
        let Some(href) = attribute(&spaced, "href").filter(|h| h.contains(DRUGS_AT_FDA)) else {
            continue;
        };
        let Some((_, number)) = href.split_once("ApplNo=") else {
            continue;
        };
        let number: String = number.chars().take_while(char::is_ascii_digit).collect();
        if number.is_empty() {
            continue;
        }
        let inner = anchor.get(tag.len() + 1..).unwrap_or_default();
        let name = visible(
            inner
                .get(..inner.find("</a>").unwrap_or(0))
                .unwrap_or_default(),
        );
        // An empty link text names no drug; the application number still counts.
        for (value, list) in [(number, &mut out.applications), (name, &mut out.drugs)] {
            match Text::from_source(&value) {
                Ok(value) if !list.contains(&value) => list.push(value),
                Ok(_) | Err(_) => continue,
            }
        }
    }
    out.text = words;
    Some(out)
}

/// The date written just before the words "FDA Drug Safety Communication" at the page's start.
fn issued(text: &str) -> Option<PublisherDate> {
    let mut invalid = None;
    for (at, _) in text.match_indices("FDA Drug Safety Communication") {
        let candidate = text
            .get(..at)
            .and_then(|before| before.trim_end().rsplit(' ').next());
        if let Some(word) = candidate
            .map(|word| word.trim_matches(['[', ']', '(', ')']))
            .filter(|word| {
                word.as_bytes().first().is_some_and(u8::is_ascii_digit) && word.contains(['-', '/'])
            })
        {
            let value = date(word);
            if value.date().is_some() {
                return Some(value);
            }
            invalid = Some(value);
        }
    }
    invalid
}

/// The "Content current as of" date from its machine-readable `<time datetime>`.
fn updated(body: &str) -> Option<PublisherDate> {
    let block = body.get(body.find(CURRENT)?..)?;
    let tag = block.get(block.find("<time")?..)?;
    let value = attribute(tag.get(..tag.find('>')?)?, "datetime")?;
    let day = value.get(..10).map(str::parse).and_then(Result::ok);
    Some(PublisherDate::read(value, day))
}
