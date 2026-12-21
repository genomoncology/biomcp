//! A gene with a variant name in another form, such as CFTR F508del, TP53 R213X, BRCA1
//! 185delAG, MTHFR 677C>T or the star allele DPYD*2A. Only the names ClinVar itself carries
//! resolve them; nothing is translated here, and only text written in variant notation is read
//! as a name.

/// The gene and the name, when `value` is a gene and a name in variant notation.
pub(super) fn split(value: &str) -> Option<(crate::GeneSymbol, crate::Text)> {
    // A gene and protein change in another letter case, such as braf v600e, is respelled as one
    // before it could read as a name.
    if super::variant_shorthand::parse_shorthand(&value.to_ascii_uppercase()).is_some() {
        return None;
    }
    let (gene, name, starred) = match super::variant_shorthand::shorthand_words(value) {
        Some((gene, name)) => (gene, name, false),
        None => {
            let word = value.trim();
            let (gene, allele) = word.split_once('*')?;
            if allele.is_empty() || word.contains(char::is_whitespace) {
                return None;
            }
            (gene, word, true)
        }
    };
    let gene = gene.parse::<crate::GeneSymbol>().ok()?;
    let written = (2..=64).contains(&name.len())
        && name.bytes().any(|b| b.is_ascii_digit())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".>_*-+():".contains(&b));
    if !written || !(starred || notation(name)) {
        return None;
    }
    Some((gene, crate::Text::new(name).ok()?))
}

/// Words variant names are written in: amino acids, change operators (with `delta` for the
/// legacy Δ, as in deltaF508) and intron prefixes.
const NOTATION: [&str; 33] = [
    "delins", "delta", "del", "ins", "dup", "inv", "fs", "ext", "Ter", "IVS", "Ala", "Arg", "Asn",
    "Asp", "Cys", "Gln", "Glu", "Gly", "His", "Ile", "Leu", "Lys", "Met", "Phe", "Pro", "Ser",
    "Thr", "Trp", "Tyr", "Val", "Sec", "Pyl", "Xaa",
];

/// A name written in variant notation, such as F508del, p.Glu23ValfsTer17, 185delAG or
/// 677C>T: after an optional `p.`-style prefix, every run of letters is made of notation
/// words and single capital letters, at most three capitals in a row unless all are bases, so
/// text such as V600bogus, or V600BOGUS as the upper-case retry spells it, is not a name.
/// Punctuation is limited to what positions and changes are written with; `=` (no change)
/// stays a refused protein change.
fn notation(name: &str) -> bool {
    let name = ["p.", "c.", "g.", "n.", "r.", "m."]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .unwrap_or(name);
    name.split(|c: char| !c.is_ascii_alphabetic())
        .all(|run| spelled(run.as_bytes(), 0, true))
}

/// `capitals` counts the single capitals just read and `bases` says whether all were A, C, G
/// or T.
fn spelled(run: &[u8], capitals: usize, bases: bool) -> bool {
    if run.is_empty() {
        return true;
    }
    let single = run.first().is_some_and(|letter| {
        let bases = bases && b"ACGT".contains(letter);
        letter.is_ascii_uppercase()
            && (capitals < 3 || bases)
            && spelled(run.get(1..).unwrap_or_default(), capitals + 1, bases)
    });
    single
        || NOTATION.iter().any(|word| {
            run.strip_prefix(word.as_bytes())
                .is_some_and(|rest| spelled(rest, 0, true))
        })
}
