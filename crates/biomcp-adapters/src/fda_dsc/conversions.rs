//! FDA Drug Safety Communications without the fetch layer: only the communication conversion.
pub(crate) mod html;
mod page;
mod read_map;
mod record;
mod spec;
pub use record::to_communication;
pub(crate) use spec::SITE;
pub use spec::index_url;
