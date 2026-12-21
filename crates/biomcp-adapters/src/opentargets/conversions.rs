//! Open Targets without the fetch layer: its drug mapping and the drug reply conversion.
mod map;
mod raw;
mod record;
pub use map::{
    Drug, Indications, Mechanisms, Search, header, indications as map_indications, search_headers,
    targets as map_targets,
};
pub use record::{Evidence, to_drug};
