//! Which of several gene symbols CPIC lists, asked in one request instead of one each.
use super::read::{Page, ordered, read};
use biodata::{GeneSymbol, Text};
use biomcp_fetch::{Arg, Leg, RequestError};
use biomcp_types::Source;

/// Rows read at once, more than CPIC's whole pair view holds. A longer list is refused, so a
/// symbol past its end is never reported as missing.
const ROWS: u32 = 1000;

/// The symbols among `names` that CPIC has a gene record for, in CPIC's spelling.
pub fn genes_listed(leg: &Leg<'_>, names: &[GeneSymbol]) -> Result<Vec<GeneSymbol>, RequestError> {
    let filter = super::case_insensitive_any(names.iter().map(GeneSymbol::as_str));
    let page = read::<super::raw::PgxGeneIdentity>(
        leg,
        super::GENE_PATH,
        &[
            ("select", Arg::Text("symbol")),
            ("symbol", Arg::Text(&filter)),
            ("order", Arg::Text("symbol.asc")),
            ("limit", Arg::Num(ROWS.into())),
            ("offset", Arg::Num(0)),
        ],
        0,
        ROWS,
        true,
        |rows, _range| rows.iter().all(|row| named(names, &row.symbol)),
    )?;
    all(page, |row| row.symbol)
}

/// The symbols among `names` that CPIC has a pair for, at the level asked for when there is one.
pub fn pair_genes_listed(
    leg: &Leg<'_>,
    names: &[GeneSymbol],
    level: Option<&Text>,
) -> Result<Vec<GeneSymbol>, RequestError> {
    let filter = super::case_insensitive_any(names.iter().map(GeneSymbol::as_str));
    let level = level.map(|level| super::case_insensitive(level.as_str()));
    let mut args = vec![
        ("select", Arg::Text("genesymbol,pairid")),
        ("genesymbol", Arg::Text(&filter)),
        ("order", Arg::Text("pairid.asc")),
        ("limit", Arg::Num(ROWS.into())),
        ("offset", Arg::Num(0)),
    ];
    if let Some(level) = &level {
        args.push(("cpiclevel", Arg::Text(level)));
    }
    let page =
        read::<super::raw::PgxPair>(leg, "/pair_view", &args, 0, ROWS, true, |rows, _range| {
            rows.iter().all(|row| named(names, &row.genesymbol))
                && ordered(rows.iter().map(|row| row.pairid.id))
        })?;
    all(page, |row| row.genesymbol)
}

fn named(names: &[GeneSymbol], symbol: &GeneSymbol) -> bool {
    names
        .iter()
        .any(|name| name.as_str().eq_ignore_ascii_case(symbol.as_str()))
}

/// Every row's symbol, or a bad reply when a row was refused: its gene would look unlisted.
fn all<T>(
    page: Page<T>,
    symbol: impl Fn(T) -> GeneSymbol,
) -> Result<Vec<GeneSymbol>, RequestError> {
    if page.items.len() as u64 != page.total {
        return Err(biomcp_fetch::bad_reply(Source::Cpic, None));
    }
    Ok(page.items.into_iter().map(symbol).collect())
}
