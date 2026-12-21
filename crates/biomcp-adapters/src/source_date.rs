//! Calendar components shared by adapters whose sources publish non-ISO dates.
//!
//! One rule for every source: a year is four ASCII digits; a month or day number is one or two
//! ASCII digits; a month name is the English name or its three-letter abbreviation, in any letter
//! case. Field order and separators are each source's published format.
use biodata::PartialDate;
use biomcp_decode::BadReply;

/// Decode the publisher's JSON string independently of BioData's tagged reply wire form.
#[derive(Debug, serde::Deserialize)]
#[serde(from = "Box<str>")]
pub(crate) struct InputDate(biodata::PublisherDate);

#[cfg(feature = "fetch")]
impl InputDate {
    pub(crate) fn value(&self) -> &biodata::PublisherDate {
        &self.0
    }
}

impl From<Box<str>> for InputDate {
    fn from(text: Box<str>) -> Self {
        Self(biodata::PublisherDate::from_text(&text))
    }
}

impl From<InputDate> for biodata::PublisherDate {
    fn from(date: InputDate) -> Self {
        date.0
    }
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[cfg(feature = "fetch")]
pub(crate) fn month_name(month: usize) -> Option<&'static str> {
    MONTHS.get(month.checked_sub(1)?).copied()
}

/// A month as a number or an English name.
pub(crate) fn month(value: &str) -> Option<u8> {
    two_digits(value).or_else(|| {
        MONTHS.iter().zip(1..=12).find_map(|(name, number)| {
            (name.eq_ignore_ascii_case(value) || name[..3].eq_ignore_ascii_case(value))
                .then_some(number)
        })
    })
}

/// A year in four ASCII digits.
pub(crate) fn year(value: &str) -> Option<u16> {
    digits(value, 4..=4)
}

/// A date from its year, optional month and optional day, as the source published them.
pub(crate) fn named_date(
    year: &str,
    month: Option<&str>,
    day: Option<&str>,
) -> Result<PartialDate, BadReply> {
    let year = self::year(year).ok_or(BadReply)?;
    let month = month
        .map(|month| self::month(month).ok_or(BadReply))
        .transpose()?;
    let day = day.map(|day| two_digits(day).ok_or(BadReply)).transpose()?;
    PartialDate::new(year, month, day).map_err(|_| BadReply)
}

/// A month or day number; at most 99, so it fits a byte.
fn two_digits(value: &str) -> Option<u8> {
    digits(value, 1..=2).map(|number| number as u8)
}

/// The field order and separators of an all-digit date. Without the fetch layer only EMA's
/// day-first dates and FDA's month-first web page dates are read, so only those orders are built.
#[derive(Clone, Copy)]
pub(crate) enum NumericDate {
    #[cfg(feature = "fetch")]
    MonthFirstSlash,
    MonthFirstSlashOrDash,
    DayFirstSlash,
}

impl NumericDate {
    /// A recognized numeric spelling produces either a calendar day or a value error.
    pub(crate) fn parse(self, text: &str) -> Option<Result<PartialDate, biodata::Error>> {
        let (year, month, day) = self.parts(text)?;
        Some(PartialDate::new(year, Some(month), Some(day)))
    }

    /// The separators this order allows between its fields.
    fn separators(self) -> &'static [char] {
        if matches!(self, Self::MonthFirstSlashOrDash) {
            &['/', '-']
        } else {
            &['/']
        }
    }

    /// Parse the components before a caller applies its own calendar eligibility rules.
    pub(crate) fn parts(self, text: &str) -> Option<(u16, u8, u8)> {
        let separators = self.separators();
        let mut parts = text.split(separators);
        let (first, second, year) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() {
            return None;
        }
        let (first, second) = (two_digits(first)?, two_digits(second)?);
        let (month, day) = if matches!(self, Self::DayFirstSlash) {
            (second, first)
        } else {
            (first, second)
        };
        Some((self::year(year)?, month, day))
    }
}

fn digits(value: &str, width: std::ops::RangeInclusive<usize>) -> Option<u16> {
    if !width.contains(&value.len()) {
        return None;
    }
    value.bytes().try_fold(0u16, |number, byte| {
        byte.is_ascii_digit()
            .then(|| number * 10 + u16::from(byte - b'0'))
    })
}
