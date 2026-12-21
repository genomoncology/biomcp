//! A ChEMBL ID opens the record the drug's names open (1420 review). MyChem serves a small
//! molecule's ChEMBL ID from its structure record, but keys a biologic's ChEMBL-only record by
//! the ID itself; the record carrying the drug's UNII, DrugBank and RxNorm links states the ID
//! as a cross-reference, and that is the record `get drug pembrolizumab` opens.
use crate::drug::selected_parts;
use crate::{Ctx, Outcome};
use biomcp_types::{DrugGet, DrugNameMatch, DrugNameResolution, DrugSource, ReplyData};

/// The one other record that states a typed ChEMBL ID, opened in place of MyChem's
/// ChEMBL-only record for it; `None` when the ID opened a structure record or several or no
/// other records state it.
pub(in crate::drug) fn richer(
    cx: &Ctx<'_>,
    keys: &[DrugGet],
    native: &[Outcome],
) -> Option<Vec<Outcome>> {
    let key = keys.first()?;
    let id = key.input().as_str();
    let chembl_only = key.source() == DrugSource::Mychem
        && native.iter().all(|out| match &out.body {
            ReplyData::DrugCard {
                body: Some(card), ..
            } => card.header.id.to_string().eq_ignore_ascii_case(id),
            _ => false,
        });
    if !chembl_only || !id.to_ascii_uppercase().starts_with("CHEMBL") {
        return None;
    }
    let command = cx.fetch.command_deadline(cx.budget);
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::mychem::SPEC, command.deadline())
        .fresh(cx.fresh);
    let found = biomcp_adapters::mychem::chembl_xref_records(&leg, id);
    command.finish(leg.command_remaining());
    let [other] = found.ok()?.try_into().ok()?;
    let other: biodata::DrugId = other.parse().ok()?;
    let resolved = keys
        .iter()
        .map(|query| query.with_native_id(other.clone()))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let mut opened = selected_parts(cx, &resolved);
    for out in &mut opened {
        let ReplyData::DrugCard {
            body: Some(card), ..
        } = &mut out.body
        else {
            return None;
        };
        card.header.name_resolution = Some(DrugNameResolution {
            input: key.input().clone(),
            basis: DrugNameMatch::Generic,
            ranking: "the record stating the ChEMBL ID among its cross-references".into(),
            total: 1,
            reason: Some(
                format!(
                    "MyChem keys a ChEMBL-only record by {id}; {other} states {id} with the \
                     drug's other identifiers and is the record its names open."
                )
                .into(),
            ),
            alternatives: Box::default(),
        });
    }
    Some(opened)
}
