//! CPIC's ClinPGx accession for one drug name, so a ClinPGx drug search uses a source join ID,
//! and the CPIC drug any of a drug's names finds, so a brand or synonym finds its pairs.
use super::{SPEC, case_insensitive, regex_literal};
use biodata::ClinPgxAccession;
use biomcp_fetch::{Arg, BadReply, Freshness, Input, Leg, Read, Reply, RequestError};
use serde::Deserialize;

#[derive(Deserialize)]
struct Drug {
    clinpgxid: Option<ClinPgxAccession>,
}
#[derive(Deserialize)]
#[serde(transparent)]
struct Drugs(Vec<Drug>);
impl Reply for Drugs {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

/// One CPIC drug row: the name CPIC lists its pairs under, and its ClinPGx accession.
pub use biodata::PgxDrugIdentity as CpicDrug;
#[derive(Deserialize)]
#[serde(transparent)]
struct CpicDrugs(Vec<CpicDrug>);
impl Reply for CpicDrugs {
    fn check(&self) -> Result<(), BadReply> {
        Ok(())
    }
}

/// The accession CPIC records for the one drug its case-insensitive name match finds.
///
/// No row, several rows or a row without an accession return `None`.
pub fn clinpgx_drug(leg: &Leg<'_>, name: &str) -> Result<Option<ClinPgxAccession>, RequestError> {
    let filter = case_insensitive(name);
    let endpoint = SPEC.get("/drug").fresh(Freshness::Days(1));
    let rows = leg
        .call(
            &endpoint,
            Input::Params(&[
                ("select", Arg::Text("clinpgxid")),
                ("name", Arg::Text(&filter)),
                ("limit", Arg::Num(2)),
            ]),
            Read::<Drugs>::json(),
        )?
        .value;
    Ok(match rows.0.as_slice() {
        [only] => only.clinpgxid.clone(),
        _ => None,
    })
}

/// Most CPIC drugs read for one set of names; more than one already means the names disagree.
const NAMED_ROWS: u64 = 5;

/// The CPIC drugs whose name matches any of `names`, ignoring case, in one request.
pub fn drugs_named(leg: &Leg<'_>, names: &[&str]) -> Result<Vec<CpicDrug>, RequestError> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let alternatives: Vec<_> = names.iter().map(|name| regex_literal(name)).collect();
    let filter = format!("imatch.^({})$", alternatives.join("|"));
    let endpoint = SPEC.get("/drug").fresh(Freshness::Days(1));
    let rows = leg
        .call(
            &endpoint,
            Input::Params(&[
                ("select", Arg::Text("name,clinpgxid")),
                ("name", Arg::Text(&filter)),
                ("order", Arg::Text("name.asc")),
                ("limit", Arg::Num(NAMED_ROWS)),
            ]),
            Read::<CpicDrugs>::json(),
        )?
        .value;
    Ok(rows.0)
}
