//! Checked protein substitutions and no-change notation; no allele inference.
//! <https://hgvs-nomenclature.org/21.1.3/recommendations/protein/substitution/>
use biodata::text_value;
use std::str::FromStr;
const AMINO: &[(&str, &str)] = &[
    ("A", "Ala"),
    ("R", "Arg"),
    ("N", "Asn"),
    ("D", "Asp"),
    ("C", "Cys"),
    ("E", "Glu"),
    ("Q", "Gln"),
    ("G", "Gly"),
    ("H", "His"),
    ("I", "Ile"),
    ("L", "Leu"),
    ("K", "Lys"),
    ("M", "Met"),
    ("F", "Phe"),
    ("P", "Pro"),
    ("S", "Ser"),
    ("T", "Thr"),
    ("W", "Trp"),
    ("Y", "Tyr"),
    ("V", "Val"),
    ("U", "Sec"),
    ("O", "Pyl"),
    ("*", "Ter"),
];
/// Explicit protein substitution or no-change notation with checked residue codes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProteinQuery {
    original: Box<str>,
    from: usize,
    position: u32,
    to: Option<usize>,
}
impl FromStr for ProteinQuery {
    type Err = super::gene::QueryInvalid;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let original = value;
        let value = value.strip_prefix("p.").unwrap_or(value);
        let first = value
            .find(|c: char| c.is_ascii_digit())
            .ok_or_else(|| super::gene::QueryInvalid::new(&["variant"]))?;
        let end = value
            .rfind(|c: char| c.is_ascii_digit())
            .ok_or_else(|| super::gene::QueryInvalid::new(&["variant"]))?
            + 1;
        let residue = |v: &str| {
            AMINO
                .iter()
                .position(|(one, three)| v == *one || v == *three)
                .ok_or_else(|| super::gene::QueryInvalid::new(&["variant"]))
        };
        let digits = value
            .get(first..end)
            .ok_or_else(|| super::gene::QueryInvalid::new(&["variant"]))?;
        if digits.starts_with('0') {
            return Err(super::gene::QueryInvalid::new(&["variant"]));
        }
        if !digits.bytes().all(|c| c.is_ascii_digit()) {
            return Err(super::gene::QueryInvalid::new(&["variant"]));
        }
        let position = digits
            .parse()
            .map_err(|_| super::gene::QueryInvalid::new(&["variant"]))?;
        let from = residue(
            value
                .get(..first)
                .ok_or_else(|| super::gene::QueryInvalid::new(&["variant"]))?,
        )?;
        let alternate = value
            .get(end..)
            .ok_or_else(|| super::gene::QueryInvalid::new(&["variant"]))?;
        let to = if alternate == "=" {
            None
        } else {
            Some(residue(alternate)?)
        };
        let original = if to.is_none() {
            let (_, three) = AMINO
                .get(from)
                .ok_or_else(|| super::gene::QueryInvalid::new(&["variant"]))?;
            format!("p.{three}{position}=").into_boxed_str()
        } else {
            original.into()
        };
        Ok(Self {
            original,
            from,
            position,
            to,
        })
    }
}
impl ProteinQuery {
    /// Whether this notation explicitly states that the residue is unchanged.
    pub(crate) fn is_synonymous(&self) -> bool {
        self.to.is_none()
    }
    /// Literal spellings searched by readers, in stable order.
    pub(crate) fn forms(&self) -> [String; 4] {
        let (from, from_three) = AMINO.get(self.from).copied().unwrap_or(("", ""));
        let (to, to_three) = self
            .to
            .and_then(|to| AMINO.get(to).copied())
            .unwrap_or(("=", "="));
        let one = format!("{from}{}{to}", self.position);
        let three = format!("{from_three}{}{to_three}", self.position);
        [
            one.clone(),
            three.clone(),
            format!("p.{one}"),
            format!("p.{three}"),
        ]
    }

    /// Literal spellings for SnpEff, which also writes stop-gains with a three-letter residue and `*`.
    pub(crate) fn snpeff_forms(&self) -> impl Iterator<Item = String> {
        let star = self.to.and_then(|to| {
            let (alternate, _) = AMINO.get(to)?;
            let (_, residue) = AMINO.get(self.from)?;
            (*alternate == "*").then(|| format!("{residue}{}*", self.position))
        });
        let prefixed = star.as_ref().map(|form| format!("p.{form}"));
        self.forms().into_iter().chain(star).chain(prefixed)
    }
}

impl ProteinQuery {
    /// Whether this is a change to another amino acid, not a stop or an unchanged residue.
    pub(crate) fn is_missense(&self) -> bool {
        self.to
            .is_some_and(|to| to != self.from && AMINO.get(to).is_some_and(|(one, _)| *one != "*"))
    }
    /// The codon written without its change, and the same codon with any change (`X`).
    pub(crate) fn codon_forms(&self) -> [String; 2] {
        let from = AMINO.get(self.from).map_or("", |(one, _)| *one);
        let codon = format!("{from}{}", self.position);
        [codon.clone(), format!("{codon}X")]
    }
}

impl std::fmt::Display for ProteinQuery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.original)
    }
}
// The description is the valid value a refused --protein names, so it says how to write one.
// X is not read as a stop: trial registries write X for any change at a codon (G12X), as
// `VariantSpellings` does, so R213X could mean either (1496).
text_value!(
    ProteinQuery,
    "ProteinQuery",
    protein_pattern(true),
    concat!(
        "A protein change in one- or three-letter residue codes, with or without p.: V600E, ",
        "p.Val600Glu, R213* or R213Ter for a stop, V600= for no change. X is not read, since ",
        "sources write it both for a stop and for any change."
    )
);

pub(super) fn protein_pattern(synonymous: bool) -> String {
    let residues = AMINO
        .iter()
        .flat_map(|(one, three)| [regex_escape(one), (*three).to_owned()])
        .collect::<Vec<_>>()
        .join("|");
    let no_change = if synonymous { "|=" } else { "" };
    format!(
        "^(p\\.)?({residues}){}({residues}{no_change})$",
        biodata::schema_pattern::decimal(u32::MAX.into())
    )
}
fn regex_escape(value: &str) -> String {
    if value == "*" {
        "\\*".into()
    } else {
        value.into()
    }
}

/// Check a consumer search substitution and return its literal source spellings.
pub fn protein_query_forms(text: &str) -> Result<[String; 4], super::gene::QueryInvalid> {
    text.parse::<ProteinQuery>().map(|p| p.forms())
}
