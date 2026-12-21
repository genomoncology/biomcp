//! Primary chromosome recognition for variant selectors and source joins.
use biodata::{Chromosome, parse_chromosome, without_chr_prefix};

/// Recognize a primary chromosome in an optional source coordinate or reference join.
///
/// Other labels can name scaffolds or accessions. They supply no primary chromosome
/// for that join. Use `parse_chromosome` when the field requires a primary chromosome.
pub fn primary_chromosome(value: &str) -> Option<Chromosome> {
    parse_chromosome(value).ok()
}

// The public variant selectors use named chromosomes, including the mitochondrial alias.
pub(crate) fn parse_named_chromosome(value: &str) -> Option<Chromosome> {
    let chromosome = primary_chromosome(value)?;
    let name = without_chr_prefix(value);
    if name == chromosome.name() || name == "M" {
        Some(chromosome)
    } else {
        None
    }
}
