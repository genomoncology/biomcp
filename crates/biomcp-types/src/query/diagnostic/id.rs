use biodata::{DeviceRecallNumber, DiagnosticDeviceId, GtrTestId, PmaNumber, Text, WhoProductId};
use serde::Serialize;
/// Checked source-native diagnostic identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum DiagnosticId {
    /// Complete GTR accession and version.
    Gtr(GtrTestId),
    /// GTR accession whose current version will be looked up.
    GtrAccession(Text),
    /// WHO product listing.
    Who(WhoProductId),
    /// PMA base application.
    Pma(PmaNumber),
    /// FDA humanitarian device exemption, recognized for source scope reporting.
    HumanitarianDevice(DiagnosticDeviceId),
    /// FDA clearance number.
    Clearance(DiagnosticDeviceId),
    /// FDA device recall number.
    Recall(DeviceRecallNumber),
}
impl DiagnosticId {
    pub(super) fn gtr(input: &Text) -> Option<Self> {
        if let Ok(id) = input.as_str().parse() {
            return Some(Self::Gtr(id));
        }
        // Reuse the native ID parser for the accession portion.
        format!("{input}.1")
            .parse::<GtrTestId>()
            .ok()
            .map(|_| Self::GtrAccession(input.clone()))
    }

    /// Recognize a native HDE number so the PMA source can explain its scope.
    pub fn humanitarian_device(input: &str) -> Option<DiagnosticDeviceId> {
        if !input.starts_with('H') {
            return None;
        }
        input.parse().ok()
    }

    /// Unchanged wire spelling.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gtr(id) => id.as_str(),
            Self::GtrAccession(id) => id.as_str(),
            Self::Who(id) => id.as_str(),
            Self::Pma(id) => id.as_str(),
            Self::Clearance(id) | Self::HumanitarianDevice(id) => id.as_str(),
            Self::Recall(id) => id.as_str(),
        }
    }
}
impl std::fmt::Display for DiagnosticId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
