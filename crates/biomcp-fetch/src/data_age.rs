//! Disclose publisher dataset dates without treating acquisition as publication.
use crate::{Fetch, Leg, RecordError, record::Recordings};
use biomcp_types::{CopyReceipt, SourceNotice, SourceOutcome};
use std::{fs, io::Read, path::Path};

/// Provenance of one checked response, independent of other replies in its leg.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplyMetadata {
    /// Credential-free request identity.
    pub identity: [u8; 32],
    /// Whether the copy came from a provider, cache or recording.
    pub origin: biomcp_types::CopyOrigin,
    /// Original fetch time in Unix seconds, absent in legacy recordings without a timestamp.
    pub fetched: Option<i64>,
    /// Native exact count and selected bounds, when supplied by the provider.
    pub content_range: Option<crate::ContentRange>,
    /// Bounded native count and next link, only on UniProt search replies.
    pub pagination: Option<crate::Pagination>,
    /// Whether this is an expired copy that could not be refreshed.
    pub stale: bool,
}

/// How the newest record date inside a retrieved bundle copy is described.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyRowDate<'a> {
    /// At least one row in the copy carried a checked date; holds the newest one.
    Dated(&'a str),
    /// The copy's rows were inspected and none carried a checked date.
    Undated,
    /// This source does not track per-row dates in its copy currency notice.
    NotApplicable,
}

/// How a local bundle copy identifies when it was taken or released.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BundleCopy<'a> {
    /// A locally downloaded copy with its retrieval time (UTC Unix seconds) and optional newest row date.
    Retrieved {
        /// Local retrieval time in UTC Unix seconds from [`crate::BundleInfo::retrieved_at`].
        retrieved_at: Option<i64>,
        /// Newest checked row date in the copy, when applicable.
        newest_date: CopyRowDate<'a>,
        /// Whether the copy is past its declared refresh window.
        stale: bool,
    },
    /// A publisher-dated snapshot shipped or imported by release label.
    Snapshot {
        /// Human-readable source label.
        source: &'a str,
        /// Publisher release label (e.g. `"October 2026"`).
        release: &'a str,
        /// Age of the release in whole months relative to the current UTC month.
        age_months: i64,
    },
}

/// How a caller on a local install can update a bundle copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BundleUpdate<'a> {
    /// Standard automatic sync command for the named bundle.
    Sync(&'a str),
    /// Manual download/import guidance with separate local (with sync command) and hosted text.
    Manual {
        /// Guidance shown on local installs, including the manual sync command.
        local: &'a str,
        /// Guidance shown on hosted servers, omitting the sync command.
        hosted: &'a str,
    },
}

/// Why a `--fresh` read answered from the existing copy instead of refreshing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unrefreshed {
    /// Offline mode never contacts the network.
    Offline,
    /// The refresh did not complete within the read's bundle time limit.
    TimedOut,
    /// The refresh failed (network/publisher error, size limit, or concurrent sync).
    Failed,
    /// The publisher does not allow automatic refresh.
    ManualOnly,
}

/// Shared currency notice for local bundle sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BundleNotice<'a> {
    /// When BioMCP's copy was taken or released, and its newest row date if applicable.
    pub copy: BundleCopy<'a>,
    /// Why `--fresh` left the existing copy alone, when `--fresh` was requested and did not refresh.
    pub unrefreshed: Option<Unrefreshed>,
    /// Whether the search returned no matching rows.
    pub empty: bool,
    /// Source-specific note explaining what a newer publisher release might have added (on empty).
    pub empty_note: Option<&'a str>,
    /// Optional extra source note (such as update cadence or partial-import guidance).
    pub note: Option<&'a str>,
    /// How a local user can refresh the copy; omitted in hosted mode.
    pub update: Option<BundleUpdate<'a>>,
}

impl BundleCopy<'_> {
    fn describe(self, hosted: bool) -> String {
        match self {
            Self::Retrieved {
                retrieved_at,
                newest_date,
                stale,
            } => {
                let retrieved = retrieved_at
                    .and_then(utc_date)
                    .unwrap_or_else(|| "on an unknown date".into());
                let mut head = format!("Local copy retrieved {retrieved}");
                if hosted && stale {
                    head.push_str(", past its refresh date");
                }
                match newest_date {
                    CopyRowDate::Dated(date) => {
                        head.push_str("; newest row date ");
                        head.push_str(date);
                        head.push('.');
                    }
                    CopyRowDate::Undated => head.push_str("; no dated rows."),
                    CopyRowDate::NotApplicable => head.push('.'),
                }
                if hosted && stale {
                    head.push_str(" This hosted server answers from that copy.");
                }
                head
            }
            Self::Snapshot {
                source,
                release,
                age_months,
            } => {
                let unit = if age_months == 1 { "month" } else { "months" };
                format!("This is the {release} {source} snapshot ({age_months} {unit} old).")
            }
        }
    }
}

impl BundleNotice<'_> {
    /// Format this notice for local or hosted callers, omitting sync commands when `hosted` is true.
    pub fn into_notice(self, hosted: bool) -> SourceNotice {
        let mut message = self.copy.describe(hosted);
        if let Some(reason) = self.unrefreshed {
            message.push(' ');
            message.push_str(match reason {
                Unrefreshed::Offline => {
                    "The copy was not refreshed because --offline does not contact the network."
                }
                Unrefreshed::TimedOut => "The copy was not refreshed within the time limit.",
                Unrefreshed::Failed | Unrefreshed::ManualOnly => "The copy was not refreshed.",
            });
        }
        if let Some(note) = self.note.filter(|s| !s.is_empty()) {
            message.push(' ');
            message.push_str(note);
        }
        if self.empty
            && let Some(empty_note) = self.empty_note.filter(|s| !s.is_empty())
        {
            message.push(' ');
            message.push_str(empty_note);
        }
        if let Some(update) = self.update {
            match update {
                BundleUpdate::Sync(bundle) => {
                    if !hosted {
                        message.push_str(" Run biomcp sync ");
                        message.push_str(bundle);
                        message.push_str(" to refresh the local copy.");
                    }
                }
                BundleUpdate::Manual {
                    local,
                    hosted: hosted_text,
                } => {
                    let text = if hosted { hosted_text } else { local };
                    if !text.is_empty() {
                        message.push(' ');
                        message.push_str(text);
                    }
                }
            }
        }
        SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        }
    }
}

impl Leg<'_> {
    /// Return the current UTC year and month, using the recorded date if replay pins it.
    pub fn utc_month(&self) -> (i64, i64) {
        let today = match self.fetch.recordings.as_ref() {
            Recordings::Replay {
                today: Some(today), ..
            } => *today,
            _ => crate::cache::now().div_euclid(86_400),
        };
        let (year, month, _) = civil_date(today);
        (year, month)
    }

    /// Attach provenance from a contributing local or shipped copy.
    pub fn retain_copy(&self, receipt: CopyReceipt) {
        let mut report = self
            .report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !report.copies.contains(&receipt) {
            report.copies.push(receipt);
        }
    }

    /// Disclose acquisition of checked responses whose payload has no copy date.
    pub fn retain_reply_copies(&self) {
        let mut report = self
            .report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut seen = std::collections::BTreeSet::new();
        report.copies = report
            .replies
            .iter()
            .filter(|reply| seen.insert((reply.identity, reply.fetched)))
            .map(|reply| CopyReceipt {
                origin: reply.origin,
                acquired: reply.fetched,
                captured: None,
                captured_by: None,
                revision: None,
            })
            .collect();
    }

    /// Retain a native dataset date or timestamp after the adapter identifies its role.
    /// Invalid dates and dates without day precision are disclosed without an age claim.
    pub fn data_date(&self, date: &str) {
        self.retain_date_notice(self.fetch.data_date_notice(date));
    }

    /// Return the publisher dataset date already retained on this leg, if any.
    pub fn retained_data_date(&self) -> Option<String> {
        let report = self
            .report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        report.data_notices.iter().find_map(|notice| match notice {
            SourceNotice::RequestGuidance {
                data_date: Some(date),
                ..
            } => Some(date.as_str().to_owned()),
            _ => None,
        })
    }

    /// Decode the newest fresh cached HTTP 200 JSON reply for this leg's source and endpoint URL.
    /// Skipped when `--fresh` is active so callers bypass cached dates too.
    pub fn latest_cached_json<T: serde::de::DeserializeOwned>(
        &self,
        endpoint: &crate::Endpoint,
    ) -> Option<T> {
        if self.fresh {
            return None;
        }
        let cache = self.fetch.cache.as_ref()?;
        let base_url = if endpoint.publisher {
            endpoint.path.to_string()
        } else {
            format!("{}{}", self.spec.base.trim_end_matches('/'), endpoint.path)
        };
        let limit = endpoint.byte_limit.unwrap_or(self.fetch.config.max_body);
        let body = cache
            .latest_fresh_body(self.spec.source, &base_url, limit, self.budget())
            .ok()
            .flatten()?;
        serde_json::from_slice(&body).ok()
    }

    /// Make one bounded non-retrying request on an isolated child leg to learn a publisher dataset
    /// date when a search found nothing. Failures and stale fallbacks are dropped without marking
    /// this leg failed or stale.
    pub fn probe_data_date<T: crate::Reply>(
        &self,
        endpoint: &crate::Endpoint,
        input: crate::Input<'_>,
        read: crate::Read<'_, T>,
    ) -> Option<(T, String)> {
        let probe_leg = self.fetch.leg(self.spec, self.deadline).fresh(self.fresh);
        let probe_endpoint = endpoint.clone().no_retry().without_json_absence();
        let received = probe_leg.call(&probe_endpoint, input, read).ok()?;
        let report = probe_leg.finish();
        if report.stale {
            return None;
        }
        let date = received.value.data_date()?;
        self.data_date(&date);
        Some((received.value, date))
    }

    /// Disclose that the publisher dataset date could not be learned for an empty search.
    pub fn unknown_data_date(&self) {
        self.retain_date_notice(self.fetch.unknown_data_date_notice());
    }

    /// Disclose the release from a request independent of the returned records.
    pub fn registry_release(
        &self,
        date: Option<&str>,
        version: Option<&biomcp_types::RegistryVersion>,
    ) {
        if let Some(date) = date {
            self.retain_date_notice(self.fetch.registry_date_notice(date));
        } else if let Some(version) = version {
            self.report
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .registry_version = Some(version.clone());
        }
    }

    fn retain_date_notice(&self, notice: SourceNotice) {
        let mut report = self
            .report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !report.data_notices.contains(&notice) {
            report.data_notices.push(notice);
        }
    }
    /// Report a validated local copy past its refresh date.
    /// Hosted reads remain complete and state the selected copy's retrieval date.
    pub(crate) fn past_refresh(&self, retrieved_at: Option<i64>) {
        if self.fetch.hosted {
            self.hosted_copy_date(retrieved_at, true);
        } else {
            self.report
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .stale = true;
        }
    }

    /// Format the shared bundle currency notice for this leg's hosted or local mode.
    pub fn format_bundle_notice(&self, notice: BundleNotice<'_>) -> SourceNotice {
        notice.into_notice(self.fetch.hosted)
    }

    /// Record the shared bundle currency notice on this leg, replacing any generic
    /// hosted copy-date notice already added by the bundle reader.
    pub fn bundle_notice(&self, notice: BundleNotice<'_>) {
        let notice = self.format_bundle_notice(notice);
        let mut report = self
            .report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        report.data_notices.retain(|existing| {
            !matches!(
                existing,
                SourceNotice::RequestGuidance {
                    data_date: None,
                    message,
                    retry_after_seconds: None,
                } if message.starts_with("Local copy retrieved ")
            )
        });
        if !report.data_notices.contains(&notice) {
            report.data_notices.push(notice);
        }
    }

    pub(crate) fn hosted_copy_date(&self, retrieved_at: Option<i64>, stale: bool) {
        let retrieved = retrieved_at
            .and_then(utc_date)
            .unwrap_or_else(|| "on an unknown date".into());
        let message = if stale {
            format!(
                "Local copy retrieved {retrieved}, past its refresh date. This hosted server answers from that copy."
            )
        } else {
            format!("Local copy retrieved {retrieved}.")
        };
        let notice = SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        };
        let mut report = self
            .report
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !report.data_notices.contains(&notice) {
            report.data_notices.push(notice);
        }
    }
}

impl crate::LegReport {
    /// The UTC day of the oldest stored copy this leg served in place of a newer reply.
    pub fn stale_day(&self) -> Option<String> {
        let copies = self.replies.iter().filter(|reply| reply.stale);
        copies
            .filter_map(|reply| reply.fetched)
            .min()
            .and_then(utc_date)
    }
}

impl Fetch {
    /// Retain the independent registry check on a continuation, including old snapshots.
    pub fn retain_registry_date(&self, source: &mut SourceOutcome, date: &str) {
        let updated = self.registry_date_notice(date);
        if let Some(notice) = source.notices.iter_mut().find(|notice| {
            matches!(notice,
                SourceNotice::RequestGuidance { data_date: Some(known), .. }
                | SourceNotice::RegistryRelease { data_date: Some(known), .. }
                if known.as_str() == date
            )
        }) {
            *notice = updated;
        } else {
            source.notices.push(updated);
        }
    }

    fn registry_date_notice(&self, date: &str) -> SourceNotice {
        let mut message = format!("Separate registry release check reported {date}.");
        if self.older_than_limit(date) {
            use std::fmt::Write;
            let _ = write!(
                message,
                " Old data: registry date exceeds the configured {}-day age limit.",
                self.config.source_data_max_age_days
            );
        }
        SourceNotice::RegistryRelease {
            data_date: Some(date.into()),
            message: message.into(),
        }
    }
    /// Reassess retained publisher dates when returning stored continuations.
    pub fn refresh_data_dates(&self, sources: &mut [SourceOutcome]) {
        for source in sources {
            for notice in &mut source.notices {
                match notice {
                    SourceNotice::RequestGuidance {
                        data_date: Some(date),
                        ..
                    } => {
                        *notice = self.data_date_notice(date.as_str());
                    }
                    SourceNotice::RegistryRelease {
                        data_date: Some(date),
                        ..
                    } => {
                        *notice = self.registry_date_notice(date.as_str());
                    }
                    _ => {}
                }
            }
        }
    }

    /// Describe one native publisher dataset date using the current configured age limit.
    pub fn data_date_notice(&self, date: &str) -> SourceNotice {
        let max_days = self.config.source_data_max_age_days;
        let message = if self.older_than_limit(date) {
            format!(
                "Publisher dataset date: {date}. Old data: exceeds the configured {max_days}-day age limit. Retrieval does not establish a newer data date."
            )
        } else {
            format!(
                "Publisher dataset date: {date}. This is distinct from retrieval and record event dates."
            )
        };
        SourceNotice::RequestGuidance {
            data_date: Some(date.into()),
            message: message.into(),
            retry_after_seconds: None,
        }
    }

    /// Disclose that an empty search could not learn the publisher dataset date.
    pub fn unknown_data_date_notice(&self) -> SourceNotice {
        SourceNotice::RequestGuidance {
            data_date: None,
            message: "Publisher dataset date is unknown. An empty search without a dataset date cannot confirm how current the source is.".into(),
            retry_after_seconds: None,
        }
    }
    fn older_than_limit(&self, value: &str) -> bool {
        day(value).is_some_and(|date| {
            let today = crate::cache::now().div_euclid(86_400);
            today.saturating_sub(date) > i64::from(self.config.source_data_max_age_days)
        })
    }
}

/// Read the optional YYYY-MM-DD calendar date pinned by a replay fixture.
pub(crate) fn replay_day(dir: &Path) -> Result<Option<i64>, RecordError> {
    const MAX_BYTES: u64 = 12;
    let path = dir.join("today.txt");
    let meta = match path.symlink_metadata() {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if !meta.is_file() {
        return Err(RecordError::Malformed);
    }
    let mut text = String::new();
    fs::File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_string(&mut text)?;
    let date = text.trim_end_matches(['\r', '\n']);
    if text.len() as u64 > MAX_BYTES || date.len() != 10 {
        return Err(RecordError::Malformed);
    }
    day(date).map(Some).ok_or(RecordError::Malformed)
}

/// Return the validated `YYYY-MM-DD` day prefix of a publisher dataset date or timestamp,
/// if it carries day precision.
pub fn dataset_day(value: &str) -> Option<&str> {
    day(value)?;
    value.get(..10)
}

fn day(value: &str) -> Option<i64> {
    let date = value.get(..10)?;
    if value.len() != 10 {
        value.parse::<biomcp_types::SourceTimestampValue>().ok()?;
    }
    // Reuse the public calendar validator, including leap-year checks.
    format!("{date}T00:00:00Z")
        .parse::<biomcp_types::SourceTimestampValue>()
        .ok()?;
    let mut parts = date.split('-');
    let mut year: i64 = parts.next()?.parse().ok()?;
    let month: i64 = parts.next()?.parse().ok()?;
    let day: i64 = parts.next()?.parse().ok()?;
    // Gregorian civil date to Unix days, with March starting each leap-year cycle.
    year -= i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month = month + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * month + 2) / 5 + day - 1;
    Some(
        era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year
            - 719_468,
    )
}

fn utc_date(seconds: i64) -> Option<String> {
    let (year, month, day) = civil_date(seconds.div_euclid(86_400));
    (0..=9999)
        .contains(&year)
        .then(|| format!("{year:04}-{month:02}-{day:02}"))
}

// Unix days to a Gregorian civil date, the inverse of `day`.
fn civil_date(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
#[path = "../tests/record/data_age.rs"]
mod tests;
