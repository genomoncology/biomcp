//! Source outcomes retain publisher metadata and one atomic status.
use crate::{Source, SourceStatus, SourceStatusView};
use serde::{Deserialize, Serialize};
biodata::wire_enum! {
/// State of a source actually asked by the command.
SourceState {
    /// Checked data is current.
    Ok => "ok",
    /// Checked stale data answered.
    Stale => "stale",
    /// Another process is synchronizing the bundle.
    Syncing => "syncing",
    /// The source failed.
    Failed => "failed",
    /// User settings prevented the source request.
    Skipped => "skipped",
}
}
biodata::wire_enum! {
/// Where BioMCP obtained the copy used in the answer.
CopyOrigin {
    /// An HTTP response fetched for this read.
    Live => "live",
    /// A previously fetched response served from the local cache.
    Cache => "cache",
    /// Data shipped with BioMCP.
    Bundled => "bundled",
    /// A response served directly from a saved recording.
    Archive => "archive",
}
}
/// Acquisition provenance of one copy used by the source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CopyReceipt {
    /// Where the selected copy came from.
    pub origin: CopyOrigin,
    /// The copy's original acquisition in Unix seconds, when known to that precision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acquired: Option<i64>,
    /// Capture date when the copy is dated only to a calendar day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured: Option<crate::PartialDate>,
    /// Latest day the copy can have been captured, when its capture date was not recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captured_by: Option<crate::PartialDate>,
    /// Immutable content revision when the retained copy has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<crate::Text>,
}
impl CopyReceipt {
    /// Describe the consumption of a shipped copy.
    pub fn bundled(captured: Option<crate::PartialDate>) -> Self {
        Self {
            origin: CopyOrigin::Bundled,
            acquired: None,
            captured,
            captured_by: None,
            revision: None,
        }
    }

    /// Describe a shipped copy known only to have been captured no later than `bound`.
    pub fn bundled_by(bound: crate::PartialDate) -> Self {
        Self {
            captured_by: Some(bound),
            ..Self::bundled(None)
        }
    }

    /// Describe the consumption of a retained catalog or dataset.
    pub fn cached(acquired: Option<i64>, revision: Option<crate::Text>) -> Self {
        Self {
            origin: CopyOrigin::Cache,
            acquired,
            captured: None,
            captured_by: None,
            revision,
        }
    }
}
/// Version text a registry reported through a request separate from the returned records.
pub type RegistryVersion = biodata::SourceReleaseVersion;

/// One source's outcome with source notices and request guidance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct SourceOutcome {
    /// Asked source.
    pub source: Source,
    /// Reviewed source use category; publisher terms remain authoritative: see `help sources`.
    #[serde(rename = "use")]
    pub usage: crate::Use,
    #[serde(flatten)]
    status: SourceStatusView,
    /// Exact provider search term.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<crate::Text>,
    /// Provider matching count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    /// Number of retrieved identities.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retrieved_count: Option<u32>,
    /// Acquisition provenance of contributing copies without their own dated payload.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copies: Vec<CopyReceipt>,
    /// Version from a registry request made independently of the returned records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registry_version: Option<RegistryVersion>,
    /// Source notices and request recovery guidance.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<SourceNotice>,
}

impl SourceOutcome {
    /// Build a source report with one complete status.
    pub fn new(source: Source, usage: crate::Use, status: SourceStatus) -> Self {
        Self {
            source,
            usage,
            status: status.into(),
            term: None,
            count: None,
            retrieved_count: None,
            copies: Vec::new(),
            registry_version: None,
            notices: Vec::new(),
        }
    }

    /// Explain the source's scope while reserving disabled-source notices for policy guidance.
    pub fn guide(&mut self, message: impl Into<Box<str>>) {
        if self.reason == Some(crate::Reason::Disabled) {
            return;
        }
        self.notices.push(SourceNotice::RequestGuidance {
            data_date: None,
            message: message.into(),
            retry_after_seconds: None,
        });
    }

    /// Replace state and reason together.
    ///
    /// Individual fields remain read-only, including on a mutable outcome.
    /// ```compile_fail
    /// fn invalid(mut source: biomcp_types::SourceOutcome) {
    ///     source.reason = Some(biomcp_types::Reason::Unsupported);
    /// }
    /// ```
    /// A copied read-only view cannot be installed as a status.
    /// ```compile_fail
    /// fn invalid(mut source: biomcp_types::SourceOutcome) {
    ///     let mut view = (*source).clone();
    ///     view.reason = Some(biomcp_types::Reason::Unsupported);
    ///     source.set_status(view);
    /// }
    /// ```
    pub fn set_status(&mut self, status: SourceStatus) {
        self.status = status.into();
    }

    /// The reply reports time remaining before the rate-limited source may be read again,
    /// whether the publisher or BioMCP's own backoff after its refusal sets it.
    pub fn publisher_wait(&self) -> bool {
        self.reason == Some(crate::Reason::RateLimited)
            && self.notices.iter().any(|notice| {
                matches!(
                    notice,
                    SourceNotice::RequestGuidance {
                        retry_after_seconds: Some(seconds),
                        ..
                    } if *seconds > 0
                )
            })
    }

    /// A failed upstream read can be retried now without changing its selectors.
    pub fn retryable(&self) -> bool {
        self.state == SourceState::Failed
            && self
                .reason
                .is_some_and(|reason| reason.allows_retry(self.publisher_wait()))
    }

    /// Copy the complete source status without separating state from reason.
    pub fn status(&self) -> SourceStatus {
        self.status.status()
    }
}

impl std::ops::Deref for SourceOutcome {
    type Target = SourceStatusView;
    fn deref(&self) -> &Self::Target {
        &self.status
    }
}

/// A source notice or request recovery step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum SourceNotice {
    /// Source-stated spellings actually searched.
    DrugNameSearch {
        /// Whole caller-supplied name.
        input: crate::Text,
        /// Names actually searched; ambiguous identities retain the typed name only.
        names: Box<[crate::Text]>,
        /// Why the names were expanded or retained.
        message: Box<str>,
    },
    /// Variant spellings and registry fields actually searched.
    VariantSearch {
        /// Whole caller-supplied variant or criteria text.
        input: crate::Text,
        /// Spellings of the same change actually searched, including the typed text.
        spellings: Box<[crate::Text]>,
        /// Codon forms searched, which match trials written for any change at that position.
        #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
        codon: Box<[crate::Text]>,
        /// What was searched, where, and how to search the typed text only.
        message: Box<str>,
    },
    /// Local request limits, source observations and recovery guidance.
    RequestGuidance {
        /// Retained publisher dataset date, independent of acquisition and record events.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        data_date: Option<biodata::SourceReleaseDate>,
        /// Reviewed guidance; any quoted provider wording remains source data.
        message: Box<str>,
        /// Seconds left before another source request may be admitted.
        #[serde(skip_serializing_if = "Option::is_none")]
        retry_after_seconds: Option<u64>,
    },
    /// Release metadata from a registry request made independently of the returned records.
    RegistryRelease {
        /// Date or processing timestamp the registry reported, when available.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        data_date: Option<biodata::SourceReleaseDate>,
        /// Description of the independently checked release.
        message: Box<str>,
    },
    /// Registered conditions lack the literal words requested in a condition search.
    ConditionWordMismatch {
        /// The source searches several fields and can expand terms; no expansion cause is inferred.
        message: Box<str>,
    },
    /// A checked provider answer survived a local cache failure.
    CacheProblem {
        /// Bounded local failure without paths or database diagnostics.
        reason: CacheProblem,
    },
    /// The source still has graph pages after the bounded fetch window.
    GraphTruncated {
        /// Default-source command offering another graph view.
        fallback: crate::Text,
    },
    /// An empty LitVar lookup can be repeated with a caller-supplied rsID.
    LitvarRsidHint {
        /// Guidance that never supplies or infers an rsID.
        message: Box<str>,
    },
    /// PubMed supplied a named ESearch warning without changing its phrases.
    PubmedWarning {
        /// Original provider warning name, including names added by PubMed later.
        name: String,
        /// Original provider phrases, preserving whitespace and quotes.
        #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
        phrases: Box<[String]>,
    },
    /// PubMed did not index these words.
    NotFoundWords {
        /// Whole source words.
        #[serde(default, skip_serializing_if = "<[_]>::is_empty")]
        words: Box<[crate::Text]>,
    },
}

biodata::wire_enum! {
/// A local cache or recording failure, independent of what the provider returned.
CacheProblem {
    /// The cache connection or file was busy.
    Busy => "busy",
    /// A SQLite operation failed.
    Database => "database",
    /// Cache JSON could not be encoded or decoded.
    Encoding => "encoding",
    /// A cache filesystem operation failed.
    Filesystem => "filesystem",
    /// Cache state or synchronization was inconsistent.
    Internal => "internal",
    /// Cache content exceeded a supported bound or failed validation.
    Limit => "limit",
    /// A stored snapshot could not be encoded or decoded.
    Snapshot => "snapshot",
    /// Cache ownership or schema validation failed.
    Version => "version",
    /// The --record folder already holds a recording or another capture owns it.
    RecordingConflict => "recording-conflict",
    /// Reading or writing a recording file failed.
    RecordingIo => "recording-io",
    /// No recording matches this source request.
    RecordingMissing => "recording-missing",
    /// Every recorded reply for this request was already replayed.
    RecordingExhausted => "recording-exhausted",
    /// A recording file or its reply file name is invalid or unsafe.
    RecordingMalformed => "recording-malformed",
    /// A recording exceeded its size or sequence bound.
    RecordingLimit => "recording-limit",
    /// A text reply to record was not valid UTF-8.
    RecordingNonUtf8 => "recording-non-utf8",
}
}
