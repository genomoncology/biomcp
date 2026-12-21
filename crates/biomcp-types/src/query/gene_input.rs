use crate::text_value;
use crate::{Cytoband, EnsemblGeneId, Error, HgncId, NcbiGeneId, Text};
use std::{fmt, str::FromStr};

/// Namespaces written before a decimal NCBI Gene ID, such as NCBIGene:7157.
const NCBI_PREFIXES: [&str; 4] = ["NCBIGene:", "EntrezGene:", "Entrez:", "GeneID:"];

/// An input classified before source resolution; aliases remain free text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeneInput {
    /// An explicitly namespaced HGNC identifier.
    HgncId(HgncId),
    /// An explicitly namespaced Ensembl gene identifier.
    EnsemblId(EnsemblGeneId),
    /// A decimal NCBI Gene identifier.
    EntrezId(NcbiGeneId),
    /// A symbol or alias for source resolution.
    Text(Text),
}
impl GeneInput {
    /// Trim input and classify explicit identifiers before alias text.
    pub fn new(value: &str) -> Result<Self, Error> {
        let value = value.trim();
        if value
            .get(..5)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("HGNC:"))
        {
            return value
                .parse()
                .map(Self::HgncId)
                .map_err(|_| Error::HgncIdInvalid);
        }
        if value
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("ENSG"))
        {
            return value.parse().map(Self::EnsemblId);
        }
        // NCBI Gene IDs are also written with a namespace, as Monarch, Ensembl and NCBI do.
        let value = NCBI_PREFIXES
            .iter()
            .find_map(|prefix| {
                let (head, digits) = value.split_at_checked(prefix.len())?;
                (head.eq_ignore_ascii_case(prefix)
                    && !digits.is_empty()
                    && digits.bytes().all(|ch| ch.is_ascii_digit()))
                .then_some(digits)
            })
            .unwrap_or(value);
        if !value.is_empty() && value.bytes().all(|ch| ch.is_ascii_digit()) {
            return value
                .parse()
                .map(Self::EntrezId)
                .map_err(|_| Error::NcbiGeneIdInvalid);
        }
        Text::new(value).map(Self::Text)
    }

    /// Recognize free text that can be used as a gene search's cytogenetic band.
    pub fn cytoband(&self) -> Option<Cytoband> {
        match self {
            Self::Text(value) => Cytoband::new(value.as_str()).ok(),
            _ => None,
        }
    }
}
impl FromStr for GeneInput {
    type Err = Error;
    fn from_str(value: &str) -> Result<Self, Error> {
        Self::new(value)
    }
}

impl fmt::Display for GeneInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HgncId(value) => value.fmt(formatter),
            Self::EnsemblId(value) => value.fmt(formatter),
            Self::EntrezId(value) => value.fmt(formatter),
            Self::Text(value) => value.fmt(formatter),
        }
    }
}
text_value!(
    GeneInput,
    "GeneInput",
    {
        let whitespace = biodata::schema_pattern::WHITESPACE;
        let hgnc = HgncId::pattern();
        let ensembl = EnsemblGeneId::pattern();
        let ncbi = NcbiGeneId::pattern();
        format!(
            concat!(
                r"^[{whitespace}]*(?:{}|{}|{}|(?!(?:[Hh][Gg][Nn][Cc]:|[Ee][Nn][Ss][Gg]))",
                r"(?![0-9]+[{whitespace}]*$)[^{whitespace}](?:[\s\S]*[^{whitespace}])?)[{whitespace}]*$"
            ),
            hgnc.trim_start_matches('^').trim_end_matches('$'),
            ensembl.trim_start_matches('^').trim_end_matches('$'),
            ncbi.trim_start_matches('^').trim_end_matches('$'),
            whitespace = whitespace
        )
    },
    "An input classified before source resolution; aliases remain free text."
);
