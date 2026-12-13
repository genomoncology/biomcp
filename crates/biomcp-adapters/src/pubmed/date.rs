//! Date precision retained from PubMed summaries and article records.
use crate::{
    mapped::Problems,
    source_date::{month, named_date},
    xml_element::Element,
};
use biodata::{PartialDate, PublisherDate};
use biomcp_decode::BadReply;

#[cfg(feature = "fetch")]
pub(super) fn date(s: &str) -> Result<PartialDate, BadReply> {
    let (year, period, day) = parts(s)?;
    if is_period(period)? {
        return retained_year(year);
    }
    named_date(year, period, day)
}

/// A season or same-year month range supplies year precision.
pub(super) fn period_date(s: &str) -> Result<PartialDate, BadReply> {
    let (year, period, _) = parts(s)?;
    if is_period(period)? {
        retained_year(year)
    } else {
        Err(BadReply)
    }
}

fn parts(s: &str) -> Result<(&str, Option<&str>, Option<&str>), BadReply> {
    let mut words = s.split_whitespace();
    let year = words.next().ok_or(BadReply)?;
    let period = words.next();
    let day = words.next();
    if words.next().is_some()
        || day.is_some_and(|value| !value.parse::<u8>().is_ok_and(|day| (1..=31).contains(&day)))
    {
        return Err(BadReply);
    }
    Ok((year, period, day))
}

fn is_period(value: Option<&str>) -> Result<bool, BadReply> {
    let Some(value) = value else { return Ok(false) };
    const SEASONS: &[&str] = &["Spring", "Summer", "Fall", "Autumn", "Winter"];
    if SEASONS.iter().any(|name| name.eq_ignore_ascii_case(value)) {
        return Ok(true);
    }
    let Some((first, last)) = value.split_once('-') else {
        return Ok(false);
    };
    if first.len() != 3 || last.len() != 3 {
        return Ok(false);
    }
    Ok(month(first).ok_or(BadReply)? <= month(last).ok_or(BadReply)?)
}

fn retained_year(year: &str) -> Result<PartialDate, BadReply> {
    named_date(year, None, None)
}

pub(super) fn reported(text: &str, date: Result<PartialDate, BadReply>) -> PublisherDate {
    match date {
        Ok(date) => date.into(),
        Err(_) => PublisherDate::SourceText(text.into()),
    }
}

pub(super) fn pubdate(
    node: Option<Element<'_>>,
    field: &str,
    problems: &mut Problems,
) -> Result<Option<PublisherDate>, BadReply> {
    let Some(node) = node else { return Ok(None) };
    let Some(year) = node.value(&["Year"])? else {
        return Ok(match node.value(&["MedlineDate"])? {
            Some(value) => Some(reported(&value, period_date(&value))),
            None => {
                let text = node.text()?;
                if text.trim().is_empty() {
                    problems.required(field, None)
                } else {
                    Some(PublisherDate::SourceText(text.into()))
                }
            }
        });
    };
    let month = node.value(&["Month"])?;
    let day = node.value(&["Day"])?;
    let value = crate::source_date::named_date(&year, month.as_deref(), day.as_deref());
    Ok(Some(match value {
        Ok(date) => date.into(),
        Err(_) => PublisherDate::SourceText(node.text()?.into()),
    }))
}
