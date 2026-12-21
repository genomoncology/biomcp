//! Parse and build checked gene-and-protein selectors.
use super::ProteinQuery;
use crate::GeneSymbol;

/// Parse two checked tokens. A phrase never guesses a gene or amino-acid spelling.
pub(super) fn parse_shorthand(value: &str) -> Option<(GeneSymbol, ProteinQuery)> {
    let (gene, protein) = shorthand_words(value)?;
    let protein = protein.parse::<ProteinQuery>().ok()?;
    (!protein.is_synonymous()).then_some((gene.parse().ok()?, protein))
}

pub(super) fn shorthand_words(value: &str) -> Option<(&str, &str)> {
    if value.len() > crate::VariantInput::MAX_BYTES
        || !value.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
    {
        return None;
    }
    let mut words = value.split_ascii_whitespace();
    let gene = words.next()?;
    let protein = words.next()?;
    words.next().is_none().then_some((gene, protein))
}
