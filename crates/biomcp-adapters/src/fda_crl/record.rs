use super::{map, raw};
use crate::{ConvertError, Mapped, Refusal};

/// Convert one saved openFDA Complete Response Letters reply into mapped letters.
pub fn to_letters(reply: &[u8]) -> Result<Mapped<Vec<map::Letter>>, ConvertError> {
    let mut items = Vec::new();
    let mut problems = Vec::new();
    let mut refusals = Refusal::None;
    for row in crate::openfda::rows::<raw::Record>(reply)? {
        let mapped = map::mapped(row);
        problems.extend(mapped.problems);
        refusals.include(mapped.refusals);
        items.push(mapped.value);
    }
    Ok(Mapped {
        value: items,
        problems,
        refusals,
    })
}
