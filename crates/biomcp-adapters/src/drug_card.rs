//! Drug card helpers that hold no fetch policy, shared by the live drug reads and the public
//! conversions: the kinds of name ChEMBL's synonym types state, and a mapped card as BioData's
//! `DrugRecord`.

/// Whether a ChEMBL synonym type names an official drug name.
pub(crate) fn official_name(syn_type: Option<&str>) -> bool {
    matches!(syn_type, Some("INN" | "USAN" | "BAN" | "JAN" | "FDA"))
}
/// Whether a ChEMBL synonym type names a brand or trade name.
pub(crate) fn brand_name(syn_type: Option<&str>) -> bool {
    matches!(syn_type, Some("TRADE_NAME"))
}
/// Whether a ChEMBL synonym type names a research or development code.
pub(crate) fn code_name(syn_type: Option<&str>) -> bool {
    matches!(syn_type, Some("RESEARCH_CODE"))
}

/// The BioData record of a mapped drug card: its identity, its names listed once each by kind
/// (as the card's reply lists them), its revision and its links. What BioMCP adds to a card (the
/// retrieval date, sections, next steps, a computed file revision) is not part of the record.
pub(crate) fn record(card: biomcp_types::DrugCard) -> biodata::DrugRecord {
    {
        let mut record = biodata::DrugRecord::new(card.header.identity, card.details.partitioned());
        record.cross_references = card.cross_references;
        record.parents = card.parents;
        record.products = card.products;
        record.formulations = card.formulations;
        record
    }
}
