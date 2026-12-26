//! Exact gene names in reviewed human entries, read to the end, each kept with its own gene.
use super::{entry, search};
use biodata::{GeneSymbol, Text, UniProtIsoform};
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{Problem, Source};

/// A gene of a reviewed human entry that itself carries the asked name.
#[derive(Debug)]
pub struct NamedGene {
    /// The entry's accession.
    pub record: UniProtIsoform,
    /// The symbol UniProt gives this gene, when it gives one.
    pub symbol: Option<Text>,
}

/// What UniProt's exact gene names say of one name. Only a read with no `gap` that isn't `stale`
/// can show that no gene carries the name.
#[derive(Debug, Default)]
pub struct GeneNameRead {
    /// Every gene read so far that carries the name, in native order.
    pub genes: Vec<NamedGene>,
    /// Why the read is not whole: it failed, ended early or met a row it could not fully read.
    pub gap: Option<RequestError>,
    /// Whether an expired copy answered.
    pub stale: bool,
    /// Fields that could not be read.
    pub problems: Vec<Problem>,
}

/// Read every reviewed human entry UniProt finds by an exact gene name, synonyms included, for a
/// gene name HGNC does not list (1421), and keep the genes that carry it themselves (1675).
pub fn gene_name(leg: &Leg<'_>, name: &str) -> GeneNameRead {
    let mut read = GeneNameRead::default();
    if let Err(error) = gene_name_pages(leg, name, &mut read) {
        read.gap = Some(error);
    }
    read
}

fn gene_name_pages(leg: &Leg<'_>, name: &str, read: &mut GeneNameRead) -> Result<(), RequestError> {
    let bad = || biomcp_fetch::bad_reply(Source::UniProt, Some(200));
    let selector = match name.parse::<GeneSymbol>() {
        Ok(symbol) => search::gene_selector(&symbol),
        // Text outside the symbol alphabet, such as "c MYC", is one name only in quotes.
        Err(_) => format!(
            "gene_exact:\"{}\"",
            name.replace('\\', "\\\\").replace('"', "\\\"")
        ),
    };
    let (mut seen, mut unread) = (Vec::new(), false);
    let mut cursor = None;
    let mut total = None;
    loop {
        let page = search::page(leg, &selector, cursor.as_ref())?;
        read.stale |= page.stale;
        let received = seen.len() + page.rows.results.len();
        if total.is_some_and(|total| total != page.total) || received as u64 > page.total {
            return Err(bad());
        }
        total = Some(page.total);
        for row in page.rows.results {
            let record = row.as_ref().map(|row| row.primary_accession.clone());
            if record.is_some() && seen.contains(&record) {
                return Err(bad());
            }
            unread |= !carriers(row, name, read);
            seen.push(record);
        }
        if received as u64 == page.total {
            // A link to more rows than the total allows leaves the read unfinished.
            if page.cursor.is_some() {
                return Err(bad());
            }
            break;
        }
        if page.cursor.is_none() || page.cursor == cursor {
            return Err(bad());
        }
        cursor = page.cursor;
    }
    if unread { Err(bad()) } else { Ok(()) }
}

/// Add the row's genes that carry the name. False when the row's names could not be fully read,
/// or when it shows no gene with the name UniProt found it by.
fn carriers(
    row: crate::raw::Field<entry::raw::Entry>,
    name: &str,
    read: &mut GeneNameRead,
) -> bool {
    let Some(row) = row.value() else {
        crate::mapped::push_problem(&mut read.problems, Source::UniProt, None, "identity");
        return false;
    };
    let mut p = crate::mapped::Problems {
        source: Source::UniProt,
        record: crate::mapped::record(&row.primary_accession),
        list: Vec::new(),
    };
    let mut found = false;
    if row.human_reviewed() {
        for gene in entry::map::genes(row.genes, &mut p) {
            let mut names = gene.symbol.iter().chain(&gene.others);
            if names.any(|listed| listed.as_str().eq_ignore_ascii_case(name)) {
                found = true;
                read.genes.push(NamedGene {
                    record: row.primary_accession.clone(),
                    symbol: gene.symbol,
                });
            }
        }
        if !found && p.list.is_empty() {
            p.required::<()>("genes", None);
        }
    } else {
        p.required::<()>("reviewed_human", None);
    }
    let whole = p.list.is_empty();
    read.problems.extend(p.list);
    whole
}
