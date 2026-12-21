//! HGNC identity resolution preserving source ambiguity and withdrawn identity.
mod name_rule;
mod resolve;
pub(crate) use name_rule::{
    GeneName, found, gene_name, respelled, respelled_note, run_named, synonym_note,
    uniprot_synonyms,
};
pub(crate) use resolve::{
    also_named, also_note, named_genes, named_note, needs_uniprot_lookup, resolve,
};

pub(crate) mod get;
mod next;
pub(crate) mod search;
mod spans;

mod sections;
