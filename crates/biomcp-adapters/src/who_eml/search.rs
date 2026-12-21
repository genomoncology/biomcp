//! Read the eEML's HTML search results and visibility notice.
use super::read::{SPEC, header};
use biomcp_fetch::{Arg, DocumentMedia, Endpoint, Freshness, Input, Leg, Read, RequestError};
use biomcp_types::{DrugHeader, Source};

/// The site's own search page; its results name each medicine and link its eEML number.
const SEARCH: Endpoint = SPEC
    .get("/")
    .bytes(2 * 1024 * 1024)
    .fresh(Freshness::Days(7));

/// The visible hits and whether the source counted matches it chose to hide.
#[derive(Debug)]
pub struct SearchResults {
    /// Visible medicines or therapeutic equivalents in source order.
    pub hits: Vec<DrugHeader>,
    /// The source explicitly hid every hit for the typed search.
    pub hidden: bool,
}

/// Read the eEML's own medicines search page.
pub fn medicines(leg: &Leg<'_>, name: &str) -> Result<SearchResults, RequestError> {
    let page = leg
        .call(
            &SEARCH,
            Input::Params(&[("query", Arg::Text(name))]),
            Read::bytes().document_media(DocumentMedia::Html),
        )?
        .value
        .0;
    let page = String::from_utf8_lossy(&page);
    let hits = search_hits(&page);
    let hidden = found(&page)? > 0 && hits.is_empty();
    if hidden && !explicitly_hidden(&page) {
        return Err(biomcp_fetch::bad_reply(Source::WhoEml, None));
    }
    let hits = hits
        .into_iter()
        .map(|(title, number)| header(&number, crate::mapped::record(title)))
        .collect::<Result<_, _>>()?;
    Ok(SearchResults { hits, hidden })
}

/// The eEML can count hidden rows. Check its disclosure and the empty rendered list together.
fn explicitly_hidden(page: &str) -> bool {
    page.split_once("class=\"medicines-list-container\"")
        .and_then(|(_, results)| results.split_once("<ol>"))
        .and_then(|(header, list)| Some((header, list.split_once("</ol>")?.0)))
        .is_some_and(|(header, list)| {
            header.contains("Removed medicines and rejected applications are not shown.")
                && header.contains("showRemoved=1")
                && list.trim().is_empty()
        })
}

/// The medicines and therapeutic equivalents the search page's count line says it found, from
/// "Found N recommendations for M medicines and E therapeutic equivalents"; a page without that
/// line is a bad reply.
fn found(page: &str) -> Result<u32, RequestError> {
    let bad = || biomcp_fetch::bad_reply(Source::WhoEml, None);
    let line = page
        .split_once("Found ")
        .and_then(|(_, line)| line.split('<').next())
        .ok_or_else(bad)?;
    let words: Vec<&str> = line.split_whitespace().collect();
    let [
        _,
        "recommendation" | "recommendations",
        "for",
        medicines,
        "medicine" | "medicines",
        "and",
        equivalents,
        "therapeutic",
        ..,
    ] = words.as_slice()
    else {
        return Err(bad());
    };
    let medicines = medicines.parse::<u32>().map_err(|_| bad())?;
    Ok(medicines + equivalents.parse::<u32>().map_err(|_| bad())?)
}
/// Each medicine on an eEML search page: the name in its heading's `title` and its eEML number.
fn search_hits(page: &str) -> Vec<(String, String)> {
    const HEADING: &str = "<h5 class=\"medicine-name\" title=\"";
    const LINK: &str = "/medicines/";
    let mut hits = Vec::new();
    for part in page.split(HEADING).skip(1) {
        let Some((title, rest)) = part.split_once('"') else {
            continue;
        };
        let heading = rest.split("</h5>").next().unwrap_or(rest);
        let Some((_, after)) = heading.split_once(LINK) else {
            continue;
        };
        let number: String = after.chars().take_while(char::is_ascii_digit).collect();
        if !number.is_empty() {
            hits.push((unescape(title), number));
        }
    }
    hits
}
fn unescape(value: &str) -> String {
    value
        .replace("&#039;", "'")
        .replace("&#39;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}
