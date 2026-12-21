//! Decode FDA's three-column quarterly table into its native records.
use crate::{Mapped, fda_html};
use biodata::Text;
use biomcp_decode::BadReply;
use biomcp_types::{DrugSafetySignal, Source};

fetch! {
use super::{SPEC, read::malformed};
use biomcp_fetch::{Endpoint, Freshness, Leg, PathSegment, RequestError};

const PAGE: Endpoint = SPEC
    .get("")
    .bytes(2 * 1024 * 1024)
    .fresh(Freshness::Days(30));

pub(super) fn page_rows(
    leg: &Leg<'_>,
    path: &str,
    quarter: &str,
    cache_only: bool,
) -> Result<Mapped<Vec<DrugSafetySignal>>, RequestError> {
    let path = path.strip_prefix(SPEC.base).unwrap_or(path);
    let segments = path
        .trim_start_matches('/')
        .split('/')
        .map(PathSegment::new)
        .collect::<Result<Vec<_>, _>>()
        .map_err(RequestError::Input)?;
    let body = fda_html::read(
        leg,
        &PAGE.clone().with_segments(&segments),
        super::decl::SOURCE,
        cache_only,
    )?;
    decode(&body, path, quarter).map_err(|_| malformed())
}
}

/// The quarter a report label names, as its year and quarter number: `Q3 2026` or a three-month
/// span such as `July - September 2026`.
pub(super) fn quarter_key(quarter: &str) -> Option<(u16, u8)> {
    use crate::source_date::month;
    let (months, year) = quarter.trim().rsplit_once(' ')?;
    let year = crate::source_date::year(year)?;
    let months = months.trim();
    if let [b'Q' | b'q', digit @ b'1'..=b'4'] = months.as_bytes() {
        return Some((year, digit - b'0'));
    }
    let (start, end) = months.split_once(['-', '–', '—'])?;
    let (start, end) = (month(start.trim())?, month(end.trim())?);
    (matches!(start, 1 | 4 | 7 | 10) && end == start + 2).then_some((year, start / 3 + 1))
}

/// One quarter's table as its rows, under the quarter label and the address the report was read
/// from: a path on FDA's website or a full archived address.
pub(super) fn decode(
    body: &str,
    path: &str,
    quarter: &str,
) -> Result<Mapped<Vec<DrugSafetySignal>>, BadReply> {
    let quarter = Text::new(quarter).map_err(|_| BadReply)?;
    let url = if path.starts_with("https://") {
        Text::new(path)
    } else {
        Text::new(&format!("{}{path}", crate::fda_dsc::SITE))
    }
    .map_err(|_| BadReply)?;
    let table = fda_html::table(
        body,
        Source::FdaSafetySignals,
        url.as_str(),
        |[product, signal, info]| {
            product.to_ascii_lowercase().starts_with("product name")
                && signal.to_ascii_lowercase().contains("potential signal")
                && info
                    .to_ascii_lowercase()
                    .starts_with("additional information")
        },
    )?;
    let ([_, _, info_heading], rows) = table.value;
    let as_of = status_as_of(&info_heading.text);
    let value = rows
        .into_iter()
        .map(|[product, signal, additional_information]| {
            Ok(DrugSafetySignal::new(
                crate::native_text::admit(&product.text).map_err(|_| BadReply)?,
                crate::native_text::admit(&signal.text).map_err(|_| BadReply)?,
                additional_info(additional_information.text, as_of),
                quarter.clone(),
                url.clone(),
            ))
        })
        .collect::<Result<_, BadReply>>()?;
    Ok(Mapped {
        value,
        problems: table.problems,
        refusals: table.refusals,
    })
}

/// Extract FDA's `"as of ..."` status date from the third column heading, preserving FDA's wording.
fn status_as_of(heading: &str) -> Option<&str> {
    const PREFIX: &str = "additional information";
    let tail = heading
        .get(..PREFIX.len())
        .filter(|prefix| prefix.eq_ignore_ascii_case(PREFIX))
        .and_then(|_| heading.get(PREFIX.len()..))?
        .trim();
    let inner = tail
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
        .unwrap_or(tail)
        .trim();
    const AS_OF: &str = "as of ";
    inner
        .get(..AS_OF.len())
        .filter(|prefix| prefix.eq_ignore_ascii_case(AS_OF))
        .and_then(|_| inner.get(AS_OF.len()..))
        .filter(|date| !date.trim().is_empty())
        .map(|_| inner)
}

fn additional_info(cell: String, as_of: Option<&str>) -> Box<str> {
    match as_of {
        Some(as_of) if cell.is_empty() => as_of.into(),
        Some(as_of) => format!("{cell} ({as_of})").into(),
        None => cell.into(),
    }
}
