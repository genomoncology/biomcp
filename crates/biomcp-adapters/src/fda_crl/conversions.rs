//! openFDA Complete Response Letters without the fetch layer: only the reply conversion.
mod map;
mod raw;
mod record;
mod text;
pub use map::Letter;
pub use record::to_letters;
