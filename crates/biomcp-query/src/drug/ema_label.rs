//! On-demand reading and searching of EMA European product information and opinion summaries.
mod answers;
mod hints;
mod load;
mod render;

use biomcp_types::Source;

const SOURCE: Source = Source::Ema;

pub(super) use load::get_parts;
