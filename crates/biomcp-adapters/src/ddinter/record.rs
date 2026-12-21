//! DDInter's public conversion: one downloaded partition file as BioData's interaction claims.
use super::pairs::Pair;

/// Turn one of DDInter's downloaded partition files (`ddinter_downloads_code_{part}.csv`, where
/// `part` is the file's code, such as `A`) into BioData's interaction claims, with no network:
/// one claim per pair of drugs, in the file's order and the first row's drug order, with the
/// published level, each drug's DDInter ID and name, and the file and row of every row that
/// states the pair (a pair stated twice, in either order, is one claim with two origins), as
/// BioMCP's interaction pages map them. A part code DDInter does not publish is refused, and so is
/// a row with the wrong number of cells or a drug ID that is not DDInter's, as BioMCP's download
/// refuses them.
pub fn to_interactions(
    part: &str,
    file: &[u8],
) -> Result<Vec<biodata::DrugInteractionClaim>, crate::ConvertError> {
    if !super::parts::PART_PATHS
        .iter()
        .any(|(code, _)| *code == part)
    {
        return Err(crate::ConvertError::Record);
    }
    // Read as the download reads each partition: an empty cell is an absent value.
    let lines = biomcp_decode::table::csv(file, 0, false)?;
    let numbers: Vec<u64> = lines.iter().map(|line| line.number as u64).collect();
    let rows: Vec<super::NativeRow> = crate::convert::rows(lines)?;
    let mut pairs: Vec<Pair> = Vec::new();
    for (row, number) in rows.into_iter().zip(numbers) {
        let mut drugs = [row.id_a(), row.id_b()];
        drugs.sort_unstable();
        let stated = pairs.iter_mut().find(|pair| {
            let mut named = pair.drugs();
            named.sort_unstable();
            named == drugs
        });
        match stated {
            Some(pair) => pair.also(part, number),
            None => pairs.push(Pair::published(row, part, number)),
        }
    }
    pairs
        .iter()
        .map(|pair| pair.claim().map(|claim| claim.value))
        .collect::<Result<_, _>>()
        .map_err(|_| crate::ConvertError::Record)
}
