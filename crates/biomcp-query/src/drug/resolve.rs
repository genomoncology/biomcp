//! Resolve drug names to exact source records.
mod combination;
mod header;
#[path = "name_pages.rs"]
mod name_pages;
mod named;
mod products;
#[cfg(test)]
mod rules_tests;
pub(super) use combination::brand;
pub(super) use combination::{
    adds_ingredient, as_records_name, lined, listed, molecules, named_parts, split, unbracketed,
    unjoined,
};
pub(super) use header::{header_mut, header_name_resolution};
pub(super) use named::{
    Rank, applications, carry, get, get_parts, get_parts_and_line, get_with_name_state,
    lookup_deadline, mychem_not_found, within,
};
pub(super) use products::{coded, get_direct_with_name_state};
