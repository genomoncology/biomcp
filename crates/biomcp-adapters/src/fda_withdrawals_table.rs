//! FDA's table of withdrawn cancer accelerated approvals, as BioMCP reads it and as its public
//! conversion turns a saved copy into BioData's withdrawals.
use crate::{Mapped, fda_html};
use biodata::Text;
use biomcp_decode::BadReply;
use biomcp_types::{DrugWithdrawal, Source};

const SOURCE: Source = Source::FdaWithdrawnApprovals;
/// The table's path on FDA's website.
pub(crate) const PATH: &str = "/drugs/cancer-approvals/withdrawn-cancer-accelerated-approvals";

/// Turn a saved copy of FDA's withdrawn cancer accelerated approvals page into BioData's
/// withdrawals, one per indication in table order, with no network, as BioMCP reads the table:
/// each cell's visible wording as FDA printed it, dates included, and the approval notice the
/// indication links. A page without the table, or whose table holds no rows, is refused. Only the
/// first table under FDA's headings is read: BioMCP names a later one as a refused member and keeps
/// the first table's rows, and so does the conversion.
pub fn to_withdrawals(page: &[u8]) -> Result<Vec<biodata::DrugWithdrawal>, crate::ConvertError> {
    let body = std::str::from_utf8(page).map_err(|_| crate::ConvertError::Decode)?;
    Ok(decode(body)?.value)
}

/// Every row of FDA's table, in table order, with the approval notice each indication links. A
/// page without the table, or with an empty one, is not FDA's table; a later table under the
/// same headings is named as a refused member.
pub(crate) fn decode(body: &str) -> Result<Mapped<Vec<DrugWithdrawal>>, BadReply> {
    let url = Text::new(&format!("{}{PATH}", crate::fda_dsc::SITE)).map_err(|_| BadReply)?;
    let table = fda_html::rows(
        body,
        SOURCE,
        url.as_str(),
        |[drug, indication, approval, withdrawal]| {
            drug == "Drug Name"
                && indication == "Accelerated Approval (AA) Indication"
                && approval == "Accelerated Approval Date"
                && withdrawal.starts_with("Withdrawal Date")
        },
    )?;
    if table.value.is_empty() {
        return Err(BadReply);
    }
    let value = table
        .value
        .into_iter()
        .map(|[drug, indication, approval, withdrawal]| {
            let indication_url = fda_html::anchors(indication.html)
                .next()
                .map(|(href, _)| approval_url(href))
                .transpose()?;
            Ok({
                let mut record = DrugWithdrawal::new(
                    drug.text.into(),
                    indication.text.into(),
                    approval.text.into(),
                    withdrawal.text.into(),
                    url.clone(),
                );
                record.indication_url = indication_url;
                record
            })
        })
        .collect::<Result<_, BadReply>>()?;
    Ok(Mapped {
        value,
        problems: table.problems,
        refusals: table.refusals,
    })
}

fn approval_url(href: &str) -> Result<Text, BadReply> {
    let url = if href.starts_with("/drugs/") {
        Text::new(&format!("{}{href}", crate::fda_dsc::SITE))
    } else if href.starts_with("https://") {
        Text::new(href)
    } else {
        return Err(BadReply);
    };
    url.map_err(|_| BadReply)
}
