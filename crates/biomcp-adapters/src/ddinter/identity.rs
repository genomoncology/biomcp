#[cfg(feature = "fetch")]
use super::NativeRow;
#[cfg(feature = "fetch")]
use super::PartRow;
use biodata::{DrugIdentity, DrugIdentityLevel, Text};
#[cfg(feature = "fetch")]
use biomcp_types::DrugHeader;
#[cfg(feature = "fetch")]
use std::collections::BTreeSet;
#[cfg(feature = "fetch")]
/// Literal source-name candidates in native partition and row order.
pub(super) fn candidates(mut rows: Vec<PartRow>, query: &str) -> crate::Mapped<Vec<DrugHeader>> {
    rows.sort_by(|a, b| (&a.part, a.row).cmp(&(&b.part, b.row)));
    let query = query.to_lowercase();
    let mut seen = BTreeSet::new();
    let mut items = Vec::new();
    let mut refusals = crate::Refusal::None;
    for row in rows {
        for (id, name) in identities(&row.value) {
            if name.is_some_and(|name| name.to_lowercase().contains(&query))
                && seen.insert(id.to_owned())
            {
                match identity(id, name) {
                    Ok(identity) => items.push(header(identity)),
                    Err(_) => refusals = crate::Refusal::Refused,
                }
            }
        }
    }
    crate::Mapped {
        value: items,
        problems: Vec::new(),
        refusals,
    }
}
#[cfg(feature = "fetch")]
pub(super) fn identities(row: &NativeRow) -> [(&str, Option<&str>); 2] {
    [(row.id_a(), row.name_a()), (row.id_b(), row.name_b())]
}
pub(super) fn identity(id: &str, name: Option<&str>) -> Result<DrugIdentity, biodata::Error> {
    Ok({
        let mut record = DrugIdentity::new(
            id.parse()?,
            Text::new("ddinter")?,
            DrugIdentityLevel::Unknown,
        );
        // The CSV describes drug pairs, without identifying ingredient/product level.
        record.name = name.map(crate::native_text::admit).transpose()?;

        record
    })
}
#[cfg(feature = "fetch")]
pub(super) fn header(identity: DrugIdentity) -> DrugHeader {
    // DDInter identities carry the namespace `ddinter`, the drug source's own spelling.
    DrugHeader::of(identity)
}
