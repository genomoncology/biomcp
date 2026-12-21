//! openFDA labels without the fetch layer: only the label record conversion.
mod admit;
mod map;
mod raw;
mod record;
mod text_name;
mod wire;
use biomcp_types::OPENFDA_LABEL_HEADINGS as HEADINGS;
pub use record::to_drugs;
