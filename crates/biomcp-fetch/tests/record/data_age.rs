//! Calendar arithmetic needs fixed historical boundaries without a public clock control.
#[test]
fn calendar_days_preserve_leap_years_and_reject_partial_dates() {
    assert_eq!(super::day("1970-01-01"), Some(0));
    assert_eq!(
        super::day("2000-03-01")
            .zip(super::day("2000-02-28"))
            .map(|(a, b)| a - b),
        Some(2)
    );
    assert_eq!(
        super::day("1900-03-01")
            .zip(super::day("1900-02-28"))
            .map(|(a, b)| a - b),
        Some(1)
    );
    assert_eq!(super::day("2026-02-29"), None);
    assert_eq!(super::day("2026-01"), None);
    assert_eq!(super::day("2020-01-01 invalid"), None);
}

#[test]
fn local_copy_dates_invert_calendar_days() {
    for date in [
        "1970-01-01",
        "2000-02-29",
        "2026-01-01",
        "2026-12-31",
        "2100-03-01",
    ] {
        let days = super::day(date).unwrap();
        assert_eq!(
            super::utc_date(days * 86_400 + 86_399).as_deref(),
            Some(date)
        );
    }
    assert_eq!(super::utc_date(-1).as_deref(), Some("1969-12-31"));
}

#[test]
fn dataset_day_validates_calendar_dates_and_timestamps() {
    assert_eq!(super::dataset_day("2026-12-07"), Some("2026-12-07"));
    assert_eq!(
        super::dataset_day("2026-10-29T09:00:05Z"),
        Some("2026-10-29")
    );
    assert_eq!(super::dataset_day("2026-09"), None);
    assert_eq!(super::dataset_day("2026-02-29"), None);
}

#[test]
fn bundle_notice_formats_retrieved_and_snapshot_copies_for_local_and_hosted() {
    use super::{BundleCopy, BundleNotice, BundleUpdate, CopyRowDate, Unrefreshed};
    use biomcp_types::SourceNotice;

    let msg = |notice: SourceNotice| match notice {
        SourceNotice::RequestGuidance {
            data_date: None,
            message,
            retry_after_seconds: None,
        } => message,
        other => panic!("unexpected notice: {other:?}"),
    };

    let day = super::day("2026-12-02").unwrap() * 86_400;
    let empty = BundleNotice {
        copy: BundleCopy::Retrieved {
            retrieved_at: Some(day),
            newest_date: CopyRowDate::Dated("2026-10-20"),
            stale: false,
        },
        unrefreshed: None,
        empty: true,
        empty_note: Some("A newer approval may be missing."),
        note: None,
        update: Some(BundleUpdate::Sync("example-bundle")),
    };
    assert_eq!(
        msg(empty.into_notice(false)).as_ref(),
        "Local copy retrieved 2026-12-02; newest row date 2026-10-20. A newer approval may be missing. Run biomcp sync example-bundle to refresh the local copy."
    );
    assert_eq!(
        msg(empty.into_notice(true)).as_ref(),
        "Local copy retrieved 2026-12-02; newest row date 2026-10-20. A newer approval may be missing."
    );

    let timed_out = BundleNotice {
        unrefreshed: Some(Unrefreshed::TimedOut),
        ..empty
    };
    assert_eq!(
        msg(timed_out.into_notice(false)).as_ref(),
        "Local copy retrieved 2026-12-02; newest row date 2026-10-20. The copy was not refreshed within the time limit. A newer approval may be missing. Run biomcp sync example-bundle to refresh the local copy."
    );

    let snapshot = BundleNotice {
        copy: BundleCopy::Snapshot {
            source: "Example Catalog",
            release: "October 2026",
            age_months: 3,
        },
        unrefreshed: None,
        empty: true,
        empty_note: Some("Records added after October 2026 are not included."),
        note: None,
        update: Some(BundleUpdate::Manual {
            local: "Download CSV and run biomcp sync example-catalog --file PATH.",
            hosted: "Downloads: https://example.invalid/downloads",
        }),
    };
    assert_eq!(
        msg(snapshot.into_notice(false)).as_ref(),
        "This is the October 2026 Example Catalog snapshot (3 months old). Records added after October 2026 are not included. Download CSV and run biomcp sync example-catalog --file PATH."
    );
    assert_eq!(
        msg(snapshot.into_notice(true)).as_ref(),
        "This is the October 2026 Example Catalog snapshot (3 months old). Records added after October 2026 are not included. Downloads: https://example.invalid/downloads"
    );
}
