//! Parse EU QRD Summary of Product Characteristics (SmPC) sections from EMA Product
//! Information PDF text and page or search sections with the same bounds as US labels.
mod paging;
mod parse;
mod qrd;
mod sections;
#[cfg(test)]
#[path = "smpc_tests.rs"]
mod smpc_tests;

pub use paging::{find_in_parts, page_section};
pub use parse::parse_smpc;
pub use sections::{ParsedProductInfo, ParsedSection, Selector, known_section, parse_selector};
