//! Shared snapshot currency notices for FDA Purple Book searches and manual imports.
use super::decode::ReleaseMonth;
use biomcp_fetch::{BundleCopy, BundleNotice, BundleUpdate, Leg, Unrefreshed};
use biomcp_types::{PurpleBookPresentation, SourceNotice};
use std::collections::BTreeSet;

pub(super) const HELP: &str = "FDA does not allow automatic download. Download the monthly CSV from \
    https://purplebooksearch.fda.gov/downloads and run biomcp sync purple-book --file PATH.";
const HOSTED_HELP: &str = "FDA does not allow automatic download. FDA downloads: \
    https://purplebooksearch.fda.gov/downloads";
const MONTHLY_NOTE: &str =
    "FDA updates the list monthly. FDA downloads: https://purplebooksearch.fda.gov/downloads";

/// Biosimilars for which FDA names no reference product: those a search lists, and those it
/// leaves out although they share the proper name of the reference it found.
pub(super) struct Unlinked<'a> {
    pub(super) listed: Vec<&'a PurpleBookPresentation>,
    pub(super) omitted: Vec<&'a PurpleBookPresentation>,
}
impl Unlinked<'_> {
    fn sentences(&self) -> impl Iterator<Item = String> {
        [
            (&self.listed, ""),
            (&self.omitted, ", so this search did not match it"),
        ]
        .into_iter()
        .filter(|(rows, _)| !rows.is_empty())
        .map(|(rows, effect)| {
            let names: BTreeSet<_> = rows
                .iter()
                .map(|row| format!("{} ({}, {})", row.name, row.proper_name, row.bla))
                .collect();
            let names = names.into_iter().collect::<Vec<_>>().join("; ");
            format!("FDA names no reference product for {names}{effect}.")
        })
    }
}

pub(super) fn for_search(
    leg: &Leg<'_>,
    month: &ReleaseMonth,
    release_month: &str,
    full_roster: bool,
    empty: bool,
    unlinked: &Unlinked<'_>,
) -> SourceNotice {
    let unrefreshed = leg.is_fresh().then_some(if leg.is_offline() {
        Unrefreshed::Offline
    } else {
        Unrefreshed::ManualOnly
    });
    let legacy_note = (!full_roster).then(|| {
        format!(
            "This import contains only biosimilars. Reimport the complete {release_month} CSV to search all products."
        )
    });
    let cutoff_note = (full_roster && empty).then(|| {
        format!("Products approved or designated after {release_month} are not included.")
    });
    let needs_update = !full_roster || empty || unrefreshed.is_some();
    let note = legacy_note
        .as_deref()
        .or_else(|| (!needs_update).then_some(MONTHLY_NOTE));
    let note = unlinked
        .sentences()
        .chain(note.map(Into::into))
        .collect::<Vec<String>>()
        .join(" ");
    leg.format_bundle_notice(BundleNotice {
        copy: BundleCopy::Snapshot {
            source: "Purple Book",
            release: release_month,
            age_months: month.age_in_months(leg.utc_month()),
        },
        unrefreshed,
        empty,
        empty_note: cutoff_note.as_deref(),
        note: (!note.is_empty()).then_some(note.as_str()),
        update: needs_update.then_some(BundleUpdate::Manual {
            local: HELP,
            hosted: HOSTED_HELP,
        }),
    })
}

pub(super) fn for_sync(leg: &Leg<'_>, month: &ReleaseMonth, guidance: &str) -> SourceNotice {
    let release = month.label();
    leg.format_bundle_notice(BundleNotice {
        copy: BundleCopy::Snapshot {
            source: "Purple Book",
            release: &release,
            age_months: month.age_in_months(leg.utc_month()),
        },
        unrefreshed: None,
        empty: false,
        empty_note: None,
        note: if guidance.is_empty() {
            Some(MONTHLY_NOTE)
        } else {
            Some(guidance)
        },
        update: None,
    })
}

/// Explain why a reply cannot state the age of an unread snapshot.
pub fn unavailable_notice() -> SourceNotice {
    SourceNotice::RequestGuidance {
        data_date: None,
        message: "The active Purple Book snapshot could not be read. FDA downloads: https://purplebooksearch.fda.gov/downloads"
            .into(),
        retry_after_seconds: None,
    }
}
