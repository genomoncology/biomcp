//! HGNC identity resolution preserving source ambiguity and withdrawn identity.
mod name_rule;
mod resolve;
pub(crate) use name_rule::{
    Gap, GeneName, Listing, NameUse, fallback, found, gene_name, protein_note, respelled,
    run_listed, run_named, run_named_for,
};
pub(crate) use resolve::{
    also_named, also_note, lookup_name, named_genes, named_note, needs_uniprot_lookup, resolve,
};

pub(crate) mod get;
mod next;
pub(crate) mod search;
mod spans;

mod sections;
