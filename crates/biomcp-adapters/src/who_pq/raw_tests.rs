//! Made-up date cells: the private row mapper and the shared source date rule read dates without a source export.
use super::Native;
use biomcp_types::{DrugWhoRow, WhoDateStatus};

fn row(date: &str) -> Result<DrugWhoRow, biodata::Error> {
    Ok(Native {
        reference: biodata::Text::new("SYN-0001")?,
        inn: "Synthetic Tablet 1mg".into(),
        product_type: "".into(),
        therapeutic_area: "".into(),
        applicant: "".into(),
        dosage_form: "".into(),
        basis_of_listing: "".into(),
        date: date.into(),
    }
    .into())
}

#[test]
fn date_cells_read_as_iso_or_say_why_not() -> Result<(), biodata::Error> {
    for (cell, iso, status) in [
        ("19  Oct,  2014", Some("2014-10-19"), None),
        ("19 OCT, 2014", Some("2014-10-19"), None),
        ("19 Oct, +2014", None, Some(WhoDateStatus::Unreadable)),
        ("", None, Some(WhoDateStatus::NotPublished)),
        ("  ", None, Some(WhoDateStatus::NotPublished)),
        ("2014-10-19", None, Some(WhoDateStatus::Unreadable)),
        ("31  Feb,  2014", None, Some(WhoDateStatus::Unreadable)),
    ] {
        let row = row(cell)?;
        assert_eq!(row.date_of_prequalification.as_ref(), cell, "{cell:?}");
        assert_eq!(
            row.prequalified_on
                .as_ref()
                .and_then(biodata::PublisherDate::date)
                .map(|date| date.to_string())
                .as_deref(),
            iso,
            "{cell:?}"
        );
        assert_eq!(
            row.prequalified_on
                .as_ref()
                .and_then(biodata::PublisherDate::source_text),
            (status == Some(WhoDateStatus::Unreadable)).then_some(cell),
            "{cell:?}"
        );
        assert_eq!(row.prequalified_on_status, status, "{cell:?}");
    }
    Ok(())
}

#[test]
fn areas_match_whole_words_ignoring_case() -> Result<(), biodata::Error> {
    let row = |area: &str| -> Result<Native, biodata::Error> {
        Ok(Native {
            reference: biodata::Text::new("SYN-0001")?,
            inn: "Synthetic Tablet 1mg".into(),
            product_type: "".into(),
            therapeutic_area: area.into(),
            applicant: "".into(),
            dosage_form: "".into(),
            basis_of_listing: "".into(),
            date: "".into(),
        })
    };
    for (area, query, expected) in [
        ("Oncology", "oncology", true),
        ("HIV/AIDS", "HIV", true),
        ("Hepatitis B and C", "hepatitis b", true),
        ("Oncology", "onco", false),
        ("TB skin tests", "tuberculosis", false),
        ("", "oncology", false),
    ] {
        assert_eq!(row(area)?.in_area(query), expected, "{area:?} {query:?}");
    }
    Ok(())
}

use crate::source_date::{NumericDate, month, named_date};

#[test]
fn every_source_date_reads_one_year_digit_and_month_rule() {
    for (year, month, day, iso) in [
        ("2024", Some("Feb"), None, "2024-02"),
        ("2024", None, None, "2024"),
        ("2024", Some("2"), Some("29"), "2024-02-29"),
        ("2024", Some("02"), Some("09"), "2024-02-09"),
        ("2024", Some("FEB"), Some("9"), "2024-02-09"),
        ("2024", Some("february"), Some("29"), "2024-02-29"),
        ("2024", Some("February"), None, "2024-02"),
    ] {
        let date = named_date(year, month, day).expect("valid named date");
        assert_eq!(date.to_string(), iso, "{year} {month:?} {day:?}");
    }
    for (year, month, day) in [
        ("24", Some("Feb"), None),
        ("+2024", None, None),
        ("02024", None, None),
        ("2024", Some("+2"), None),
        ("2024", Some("002"), None),
        ("2024", Some("Febr"), None),
        ("2024", Some("Feb"), Some("+9")),
        ("2024", Some("Feb"), Some("009")),
        ("2024", Some("Feb"), Some("30")),
    ] {
        assert!(
            named_date(year, month, day).is_err(),
            "{year} {month:?} {day:?}"
        );
    }
    assert_eq!(month("sep"), Some(9));
}

#[test]
fn numeric_dates_differ_only_in_source_field_order_and_separators() {
    use NumericDate::{DayFirstSlash, MonthFirstSlash, MonthFirstSlashOrDash};
    for (format, text) in [
        (MonthFirstSlash, "2/29/2024"),
        (MonthFirstSlash, "02/29/2024"),
        (MonthFirstSlashOrDash, "02-29-2024"),
        (MonthFirstSlashOrDash, "02/29-2024"),
        (DayFirstSlash, "29/02/2024"),
        (DayFirstSlash, "29/2/2024"),
    ] {
        assert_eq!(
            format
                .parse(text)
                .expect("recognized spelling")
                .expect("valid date")
                .to_string(),
            "2024-02-29",
            "{text}"
        );
    }
    assert_eq!(
        DayFirstSlash
            .parse("03/04/2024")
            .and_then(Result::ok)
            .map(|d| d.to_string()),
        Some("2024-04-03".to_owned())
    );
    assert_eq!(
        MonthFirstSlash
            .parse("03/04/2024")
            .and_then(Result::ok)
            .map(|d| d.to_string()),
        Some("2024-03-04".to_owned())
    );
    assert!(
        MonthFirstSlash
            .parse("02/29/2023")
            .is_some_and(|date| date.is_err())
    );
    for text in [
        "02/29/24",
        "02/29/ 2024",
        "+2/29/2024",
        "002/29/2024",
        "02/29/2024/1",
        "０2/29/2024",
    ] {
        for format in [MonthFirstSlash, MonthFirstSlashOrDash, DayFirstSlash] {
            assert!(format.parse(text).is_none(), "{text}");
        }
    }
    assert!(MonthFirstSlash.parse("02-29-2024").is_none());
    assert!(DayFirstSlash.parse("29-02-2024").is_none());
}
