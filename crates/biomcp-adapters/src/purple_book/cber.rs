//! The monthly CSV omits the regulating center. The advanced search table publishes it.
use biodata::PartialDate;
use biomcp_decode::BadReply;
use biomcp_types::DrugNameMatch;

const TABLE: &str = include_str!("cber.tsv");

/// Date the shipped advanced-search results were captured.
pub fn cber_capture_date() -> Result<PartialDate, BadReply> {
    TABLE
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("# captured "))
        .ok_or(BadReply)?
        .parse()
        .map_err(|_| BadReply)
}

/// One row of the shipped list: the BLA number, proprietary name and proper name.
#[derive(Clone, Copy)]
struct Row {
    number: &'static str,
    brand: &'static str,
    proper: &'static str,
}

fn rows() -> impl Iterator<Item = Row> + Clone {
    TABLE.lines().filter_map(|line| {
        let (number, names) = line.split_once('\t')?;
        let (brand, proper) = names.split_once('\t')?;
        Some(Row {
            number,
            brand,
            proper,
        })
    })
}

/// A product listed under CBER in FDA's Purple Book: a copyable handle on one row of the shipped
/// list, which the drug-name resolver passes by value; `record` gives the row as BioData's.
#[derive(Clone, Copy, Debug)]
pub struct CberProduct {
    /// Position of the product's row in the shipped list.
    index: usize,
}

impl CberProduct {
    fn row(self) -> Row {
        rows().nth(self.index).unwrap_or(Row {
            number: "",
            brand: "",
            proper: "",
        })
    }
    /// FDA's six-digit BLA number.
    pub fn number(self) -> &'static str {
        self.row().number
    }
    /// Proprietary name when it identifies this center.
    pub fn brand(self) -> &'static str {
        self.row().brand
    }
    /// Proper name when it identifies this center.
    pub fn proper(self) -> &'static str {
        self.row().proper
    }
    /// The row as BioData's licence list row.
    pub fn record(self) -> biodata::PurpleBookLicensedProduct {
        let row = self.row();
        biodata::PurpleBookLicensedProduct::new(
            row.number.into(),
            row.brand.into(),
            row.proper.into(),
        )
    }
    /// Exact licence page, independent of the available local Purple Book search.
    pub fn url(self) -> String {
        format!(
            "{}/index.cfm?blaNo={}&event=productdetails",
            super::SPEC.base,
            self.number()
        )
    }
}

/// Resolve an exact published name to one CBER licence, preferring the proprietary name.
pub fn cber_product(name: &str) -> Option<CberProduct> {
    let indexed = rows().enumerate();
    for field in [|row: &Row| row.brand, |row: &Row| row.proper] {
        let mut matches = indexed.clone().filter(|(_, row)| {
            let value = field(row);
            !value.is_empty() && DrugNameMatch::same_identity(value, name)
        });
        if let Some((index, first)) = matches.next() {
            return matches
                .all(|(_, row)| row.number == first.number)
                .then_some(CberProduct { index });
        }
    }
    None
}
