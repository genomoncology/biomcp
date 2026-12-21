//! Parse first-published and last-updated dates beside EMA medicine-page PDF links.
use crate::fda_dsc::html::{attribute, visible};
use biodata::PublisherDate;

/// Extract one `<time>` date inside the element bearing `class_name`.
/// Any non-empty date text or `datetime` attribute that cannot be parsed is kept as source text.
pub(super) fn extract_date(item: &str, class_name: &str) -> Option<PublisherDate> {
    let (_, after) = item.split_once(class_name)?;
    let (_, time_part) = after.split_once("<time")?;
    let (tag, content) = time_part.split_once('>')?;
    let (inner, _) = content.split_once("</time>")?;
    let text = visible(inner);
    if !text.is_empty() {
        let parsed = super::super::raw::date(&text);
        if parsed.date().is_some() {
            return Some(parsed);
        }
    }
    if let Some(dt) = attribute(tag, "datetime") {
        let iso = dt.get(..10).unwrap_or(dt).trim();
        let label = if text.is_empty() { iso } else { text.as_str() };
        if !label.is_empty() {
            return match iso.parse::<biodata::PartialDate>() {
                Ok(parsed) => Some(PublisherDate::read(label, Some(parsed))),
                Err(_) => Some(PublisherDate::read(label, None)),
            };
        }
    }
    (!text.is_empty()).then(|| super::super::raw::date(&text))
}
