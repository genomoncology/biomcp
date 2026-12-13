//! The few HTML facts read from FDA's pages: text without tags, one attribute, and dates.
use biodata::PublisherDate;

/// Visible text of a fragment: tags, scripts and styles removed, character references decoded,
/// and runs of whitespace joined into one space.
pub(crate) fn visible(fragment: &str) -> String {
    literal_visible(fragment)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn literal_visible(fragment: &str) -> String {
    let mut out = String::with_capacity(fragment.len() / 2);
    let mut rest = fragment;
    while let Some(open) = rest.find('<') {
        out.push_str(rest.get(..open).unwrap_or_default());
        out.push(' ');
        let tag = rest.get(open..).unwrap_or_default();
        let skip = ["<script", "<style"]
            .iter()
            .find(|name| {
                tag.get(..name.len())
                    .is_some_and(|t| t.eq_ignore_ascii_case(name))
            })
            .map(|name| format!("</{}>", name.trim_start_matches('<')));
        rest = match skip.and_then(|end| tag.find(&end).map(|at| at + end.len())) {
            Some(end) => tag.get(end..).unwrap_or_default(),
            None => tag
                .find('>')
                .map_or("", |close| tag.get(close + 1..).unwrap_or_default()),
        };
    }
    out.push_str(rest);
    crate::source_text::decode_entities(&out).into_owned()
}

/// One double-quoted attribute value from an opening tag.
pub(crate) fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let start = tag.find(&key)? + key.len();
    let value = tag.get(start..)?;
    value.get(..value.find('"')?)
}

/// A full date FDA typed as month, day and four-digit year, separated by `-` or `/`. A
/// two-digit year or any other form is not read, so no century is guessed.
pub(crate) fn date(text: &str) -> PublisherDate {
    let day = crate::source_date::NumericDate::MonthFirstSlashOrDash
        .parse(text.trim())
        .and_then(Result::ok);
    PublisherDate::read(text, day)
}
