//! HGNC's withdrawn-symbols file: one row per withdrawn record, and its public conversion.
use crate::Mapped;
use biodata::{GeneSymbol, HgncId, HgncStatus, Text, WithdrawnGene};
#[cfg(feature = "fetch")]
use biomcp_fetch::{Keys, Row};
use biomcp_types::Source;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct Withdrawn {
    #[serde(rename = "HGNC_ID")]
    pub hgnc_id: Option<String>,
    #[serde(rename = "STATUS")]
    pub status: Option<String>,
    #[serde(rename = "WITHDRAWN_SYMBOL")]
    pub symbol: Option<String>,
    #[serde(rename = "MERGED_INTO_REPORT(S) (i.e HGNC_ID|SYMBOL|STATUS)")]
    pub merged: Option<String>,
}
#[cfg(feature = "fetch")]
impl Row for Withdrawn {
    fn keys(&self) -> Keys {
        super::raw::identity(cell(self.hgnc_id.as_deref()), cell(self.symbol.as_deref()))
    }
}

fn cell(value: Option<&str>) -> &str {
    value.unwrap_or("")
}

/// Turn a saved HGNC withdrawn-symbols file (`/withdrawn.txt`, TSV) into BioData withdrawn
/// records, in file order, with no network. Each keeps every merge destination the file
/// names, and a status outside the file's two listed ones as HGNC spells it; a row without its
/// HGNC identity, symbol or a status is left out, as BioMCP leaves it out.
pub fn to_withdrawn(reply: &[u8]) -> Result<Vec<WithdrawnGene>, crate::ConvertError> {
    let lines = biomcp_decode::table::tsv(reply).map_err(|_| crate::ConvertError::Decode)?;
    Ok(map(crate::convert::rows::<Withdrawn>(lines)?).value)
}

/// Map withdrawn rows, refusing a row that lacks its identity, symbol or status.
pub(super) fn map(rows: Vec<Withdrawn>) -> Mapped<Vec<WithdrawnGene>> {
    let mut problems = Vec::new();
    let mut refusals = crate::Refusal::None;
    let value = rows
        .into_iter()
        .filter_map(|row| {
            let id = cell(row.hgnc_id.as_deref()).parse::<HgncId>().ok();
            let mut f = crate::mapped::Problems {
                source: Source::Hgnc,
                record: id.and_then(crate::mapped::record),
                list: Vec::new(),
            };
            let id = f.required("hgnc_id", id);
            let symbol = f.required("symbol", GeneSymbol::new(cell(row.symbol.as_deref())).ok());
            let status = status(cell(row.status.as_deref()), &mut f);
            let merged_into = merged_into(cell(row.merged.as_deref()), &mut f);
            problems.extend(f.list);
            let (Some(hgnc_id), Some(symbol), Some((hgnc_status, unlisted_hgnc_status))) =
                (id, symbol, status)
            else {
                refusals = crate::Refusal::Refused;
                return None;
            };
            Some({
                let mut record = WithdrawnGene::new(hgnc_id, symbol);
                record.hgnc_status = hgnc_status;
                record.unlisted_hgnc_status = unlisted_hgnc_status;
                record.merged_into = merged_into.into();
                record
            })
        })
        .collect();
    Mapped {
        refusals,
        value,
        problems,
    }
}

/// The withdrawn file's status: one of its two listed statuses, or a status outside the list kept
/// as HGNC spells it. An empty or unreadable status is a problem that refuses the row.
fn status(
    cell: &str,
    f: &mut crate::mapped::Problems,
) -> Option<(Option<HgncStatus>, Option<Text>)> {
    match cell {
        "Entry Withdrawn" => Some((Some(HgncStatus::EntryWithdrawn), None)),
        "Merged/Split" => Some((Some(HgncStatus::MergedSplit), None)),
        "" => f.required("hgnc_status", None),
        other => f
            .text("hgnc_status", Some(other))
            .map(|text| (None, Some(text))),
    }
}

/// The HGNC identities a merge-destination cell names, each `HGNC_ID|SYMBOL|STATUS`.
fn merged_into(cell: &str, f: &mut crate::mapped::Problems) -> Vec<HgncId> {
    if cell.is_empty() {
        return Vec::new();
    }
    cell.split(", ")
        .filter_map(|part| {
            let id = part
                .split('|')
                .next()
                .and_then(|id| id.parse::<HgncId>().ok());
            f.required("merged_into", id)
        })
        .collect()
}
