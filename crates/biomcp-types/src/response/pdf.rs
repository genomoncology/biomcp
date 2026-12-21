//! Mechanically extracted publisher text, with explicit reader bounds.
use serde::{Deserialize, Serialize};
/// One small contiguous source-text window, without summary or interpretation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PdfText {
    /// Original document URL.
    #[cfg_attr(feature = "schema", schemars(extend("format" = "uri")))]
    pub url: biodata::Text,
    /// Native PDF pages when readable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<u32>,
    /// Extraction outcome; no-text includes scanned PDFs and does not imply OCR.
    pub state: PdfTextState,
    /// Zero-based mechanical text-fragment offset.
    pub offset: u32,
    /// Number of fragments in the readable document.
    pub total: u32,
    /// Verbatim extracted text in document order; omitted when unavailable or when a find returns passages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<biodata::DocumentText>,
    /// Why a partial read may miss text, for the reply's notice; not serialized.
    #[serde(skip)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub missing: Option<PdfMissing>,
    /// The reader kept a Symbol-font character with no known standard equivalent.
    #[serde(skip)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub private_symbol: bool,
}
/// Why a partial PDF read may miss text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfMissing {
    /// Text drawn in a font without a usable character map read as gibberish and was cut out.
    Gibberish,
    /// A part of a page could not be read and was skipped.
    Skipped,
    /// Both.
    Both,
}
/// One verbatim passage that contains the found text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PdfTextHit {
    /// Zero-based text fragment holding the passage start; read it with the fragment offset.
    pub fragment: u32,
    /// Verbatim extracted text from shortly before the match through at most 3,072 escaped bytes.
    pub text: biodata::DocumentText,
}
biodata::wire_enum! {
    /// Bounded PDF text reader outcome.
    PdfTextState {
        /// Embedded text was read.
        Text => "text",
        /// No embedded text was found; scans require OCR outside this reader.
        NoText => "no-text",
        /// The PDF exceeds the byte, page or expanded-text bound.
        TooLarge => "too-large",
        /// Unread: the embedded text could not be decoded and reads as gibberish, so none is returned.
        Garbled => "garbled",
        /// Embedded text was read, but a part of a page could not be read, so some text may be missing.
        Partial => "partial",
        /// Unread: the file is damaged or its structure is irregular; fetch it another way.
        Damaged => "damaged",
        /// Unread: the PDF requires a password or uses a feature BioMCP cannot read.
        Unsupported => "unsupported",
        /// Unread: reading went over the memory or time limit and was stopped, so it could not be read safely.
        Refused => "refused"
    }
}
impl PdfTextState {
    /// Whether text was read and is returned.
    #[must_use]
    pub fn readable(&self) -> bool {
        matches!(self, Self::Text | Self::Partial)
    }
}
