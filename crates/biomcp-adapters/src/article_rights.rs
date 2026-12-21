//! Record-owned permissions shared by article adapters and retained replies.
mod policy;
pub(crate) mod pubmed;
#[cfg(feature = "fetch")]
pub(crate) use policy::withheld_item;
pub use policy::{
    item_unchecked, return_unchecked, take_unchecked, text_unchecked, text_withheld,
    unchecked_notice,
};
pub(crate) use policy::{parse_pmid, unchecked, withheld};
#[cfg(feature = "fetch")]
mod abstracts;
#[cfg(feature = "fetch")]
mod lookup;
#[cfg(feature = "fetch")]
mod pubmed_book;
#[cfg(feature = "fetch")]
#[cfg(test)]
#[path = "article_rights/pubmed_book_tests.rs"]
mod pubmed_book_tests;
#[cfg(feature = "fetch")]
pub(crate) mod pubtator;
#[cfg(feature = "fetch")]
pub(crate) mod semantic;
#[cfg(feature = "fetch")]
pub use lookup::{Licenses, licenses};
#[cfg(feature = "fetch")]
pub(crate) use policy::{europepmc, litsense, permitted};
#[cfg(feature = "fetch")]
use policy::{is_abstract, pmid};
#[cfg(feature = "fetch")]
pub use policy::{items, snapshot};
