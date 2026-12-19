//! Filter MyGene GRCh37 spans against the gene's HGNC location and GRCh38 spans.
use biodata::{
    Build, Chromosome, Cytoband, GeneLocation, GeneLocationKind, GeneSymbol, GenomicInterval,
};

pub(super) struct FilteredSpans {
    pub spans: Box<[GenomicInterval]>,
    pub notices: Vec<String>,
}

/// Keep a GRCh37 span only when its chromosome agrees with the gene's HGNC location or GRCh38
/// spans; keep multiple spans on the right chromosome and note source conflicts or multiplicity.
pub(super) fn filter(
    symbol: &GeneSymbol,
    location: Option<&GeneLocation>,
    raw: &[GenomicInterval],
) -> FilteredSpans {
    let mut allowed = hgnc_chromosomes(location);
    for span in raw {
        if span.build == Some(Build::GRCh38) {
            push_unique(&mut allowed, span.chromosome);
        }
    }

    let mut kept = Vec::with_capacity(raw.len());
    let mut dropped_count = 0usize;
    let mut dropped_chroms = Vec::new();
    for &span in raw {
        if span.build == Some(Build::GRCh37) && !allowed.contains(&span.chromosome) {
            dropped_count += 1;
            push_unique(&mut dropped_chroms, span.chromosome);
        } else {
            kept.push(span);
        }
    }

    let mut notices = Vec::new();
    if dropped_count > 0 {
        notices.push(conflict_notice(
            symbol,
            dropped_count,
            &dropped_chroms,
            &allowed,
        ));
    }
    push_multiple_notices(symbol, &kept, &mut notices);

    FilteredSpans {
        spans: kept.into_boxed_slice(),
        notices,
    }
}

fn conflict_notice(
    symbol: &GeneSymbol,
    dropped_count: usize,
    dropped_chroms: &[Chromosome],
    allowed: &[Chromosome],
) -> String {
    let dropped_list = join_chromosomes(dropped_chroms);
    let dropped_word = chromosome_word(dropped_chroms.len());
    if allowed.is_empty() {
        if dropped_count == 1 {
            format!(
                "MyGene listed a GRCh37 span for {symbol} on {dropped_word} {dropped_list} \
                 without a matching HGNC location or GRCh38 chromosome and it was omitted."
            )
        } else {
            format!(
                "MyGene listed {dropped_count} GRCh37 spans for {symbol} on {dropped_word} \
                 {dropped_list} without a matching HGNC location or GRCh38 chromosome and they \
                 were omitted."
            )
        }
    } else {
        let allowed_list = join_chromosomes(allowed);
        let allowed_word = chromosome_word(allowed.len());
        if dropped_count == 1 {
            format!(
                "MyGene listed a GRCh37 span for {symbol} on {dropped_word} {dropped_list} that \
                 conflicts with {allowed_word} {allowed_list} and was omitted."
            )
        } else {
            format!(
                "MyGene listed {dropped_count} GRCh37 spans for {symbol} on {dropped_word} \
                 {dropped_list} that conflict with {allowed_word} {allowed_list} and were omitted."
            )
        }
    }
}

fn push_multiple_notices(symbol: &GeneSymbol, kept: &[GenomicInterval], notices: &mut Vec<String>) {
    let mut counts: Vec<(Option<Build>, Chromosome, usize)> = Vec::new();
    for span in kept {
        if let Some((_, _, count)) = counts
            .iter_mut()
            .find(|(build, chr, _)| *build == span.build && *chr == span.chromosome)
        {
            *count += 1;
        } else {
            counts.push((span.build, span.chromosome, 1));
        }
    }
    for (build, chr, count) in counts {
        if count > 1 {
            let build_label = build.map_or_else(|| "genomic".to_owned(), |b| b.to_string());
            notices.push(format!(
                "MyGene lists {count} {build_label} spans for {symbol} on chromosome {chr} with \
                 no source field distinguishing one; all are kept."
            ));
        }
    }
}

fn hgnc_chromosomes(location: Option<&GeneLocation>) -> Vec<Chromosome> {
    let mut chroms = Vec::new();
    let Some(location) = location else {
        return chroms;
    };
    match location.kind() {
        GeneLocationKind::Mitochondrial => {
            if let Some(mt) = Chromosome::new(25) {
                push_unique(&mut chroms, mt);
            }
        }
        GeneLocationKind::Cytobands { first, additional } => {
            if let Some(chr) = cytoband_chromosome(first) {
                push_unique(&mut chroms, chr);
            }
            for band in additional {
                if let Some(chr) = cytoband_chromosome(band) {
                    push_unique(&mut chroms, chr);
                }
            }
        }
        GeneLocationKind::Range { start, end } => {
            if let Some(chr) = cytoband_chromosome(start) {
                push_unique(&mut chroms, chr);
            }
            if let Some(chr) = cytoband_chromosome(end) {
                push_unique(&mut chroms, chr);
            }
        }
        GeneLocationKind::Unparsed => {
            for part in location.as_str().split(" and ") {
                for clause in part.split(" or ") {
                    if let Some(chr) = leading_chromosome(clause.trim()) {
                        push_unique(&mut chroms, chr);
                    }
                }
            }
        }
    }
    chroms
}

fn cytoband_chromosome(band: &Cytoband) -> Option<Chromosome> {
    let (prefix, _) = band.as_str().split_once(['p', 'q'])?;
    nuclear_chromosome(prefix)
}

fn leading_chromosome(clause: &str) -> Option<Chromosome> {
    if clause == "mitochondria" {
        return Chromosome::new(25);
    }
    let (prefix, rest) = if let Some(rest) = clause.strip_prefix('X') {
        ("X", rest)
    } else if let Some(rest) = clause.strip_prefix('Y') {
        ("Y", rest)
    } else {
        let digit_len = clause.bytes().take_while(u8::is_ascii_digit).count();
        if digit_len == 0 {
            return None;
        }
        clause.split_at_checked(digit_len)?
    };
    let valid_boundary =
        rest.is_empty() || rest.starts_with([' ', 'p', 'q']) || rest.starts_with("cen");
    valid_boundary.then(|| nuclear_chromosome(prefix)).flatten()
}

fn nuclear_chromosome(prefix: &str) -> Option<Chromosome> {
    let number = match prefix {
        "1" => 1,
        "2" => 2,
        "3" => 3,
        "4" => 4,
        "5" => 5,
        "6" => 6,
        "7" => 7,
        "8" => 8,
        "9" => 9,
        "10" => 10,
        "11" => 11,
        "12" => 12,
        "13" => 13,
        "14" => 14,
        "15" => 15,
        "16" => 16,
        "17" => 17,
        "18" => 18,
        "19" => 19,
        "20" => 20,
        "21" => 21,
        "22" => 22,
        "X" => 23,
        "Y" => 24,
        _ => return None,
    };
    Chromosome::new(number)
}

fn push_unique(chroms: &mut Vec<Chromosome>, chromosome: Chromosome) {
    if !chroms.contains(&chromosome) {
        chroms.push(chromosome);
    }
}

fn join_chromosomes(chroms: &[Chromosome]) -> String {
    chroms
        .iter()
        .copied()
        .map(Chromosome::name)
        .collect::<Vec<_>>()
        .join(", ")
}

fn chromosome_word(count: usize) -> &'static str {
    if count == 1 {
        "chromosome"
    } else {
        "chromosomes"
    }
}
