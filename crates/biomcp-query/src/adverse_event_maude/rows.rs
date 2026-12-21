use biodata::{MaudeDevice, MaudeNarrative};
use biomcp_types::{AdverseEventDevice, AdverseEventNarrativeItem};
/// Preserve the complete reviewed native row without administrative fields.
pub(super) fn device(index: u32, device: MaudeDevice) -> AdverseEventDevice {
    AdverseEventDevice { index, device }
}
/// Preserve the complete reviewed native row without administrative fields.
pub(super) fn narrative(index: u32, narrative: MaudeNarrative) -> AdverseEventNarrativeItem {
    AdverseEventNarrativeItem { index, narrative }
}
