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

/// Products a search says more about than its rows do.
pub(super) struct Beside<'a> {
    /// Biosimilars it lists for which FDA names no reference product.
    pub(super) unlinked: Vec<&'a PurpleBookPresentation>,
    /// Such biosimilars it leaves out although they share the proper name of the reference it found.
    pub(super) unlinked_omitted: Vec<&'a PurpleBookPresentation>,
    /// Products it leaves out because they combine the ingredient asked with another.
    pub(super) combined_omitted: Vec<&'a PurpleBookPresentation>,
    /// The name asked.
    pub(super) asked: &'a str,
}
impl Beside<'_> {
    fn sentences(&self) -> impl Iterator<Item = String> {
        const UNLINKED: &str = "FDA names no reference product for ";
        let combined = format!(
            "Left out, as a combination of {} with another ingredient: ",
            self.asked
        );
        [
            (&self.unlinked, UNLINKED.to_owned(), "."),
            (
                &self.unlinked_omitted,
                UNLINKED.to_owned(),
                ", so this search did not match it.",
            ),
            (&self.combined_omitted, combined, "."),
        ]
        .into_iter()
        .filter(|(rows, ..)| !rows.is_empty())
        .map(|(rows, before, after)| {
            let names: BTreeSet<_> = rows
                .iter()
                .map(|row| format!("{} ({}, {})", row.name, row.proper_name, row.bla))
                .collect();
            let names = names.into_iter().collect::<Vec<_>>().join("; ");
            format!("{before}{names}{after}")
        })
    }
}

pub(super) fn for_search(
    leg: &Leg<'_>,
    month: &ReleaseMonth,
    release_month: &str,
    full_roster: bool,
    empty: bool,
    beside: &Beside<'_>,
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
    let note = beside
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
