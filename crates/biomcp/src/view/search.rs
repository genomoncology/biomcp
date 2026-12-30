//! The columns that lead each search table: the record's ID, its title, then what tells rows apart.
use biomcp_types::{
    AdverseEventPage, ArticlePage, AuthorPage, BiomarkerPage, DiagnosticCompanion, DiagnosticPage,
    DiseasePage, DrugCrlPage, DrugFdaPage, DrugPage, DrugPurpleBookPage, DrugPurpleBookProducts,
    DrugRecallPage, DrugSafetyCommunicationPage, DrugSafetySignalPage, DrugWhoPage,
    DrugWithdrawalPage, GenePage, GwasPage, NciTrialPage, OrganizationPage, PgxDiscovery, PgxPage,
    PhenotypePage, ProteinPage, ResponseBody, StudyPage, TrialPage, VariantPage,
};

/// The most data columns a search table shows, excluding the FDA application link.
pub(super) const WIDEST: usize = 8;

/// A path to one value in a row, with `*` for every record of a list, and the column's name.
/// An empty name takes the field's own.
pub(super) type Column = (&'static str, &'static str);

/// The overview link accompanies the application ID without displacing a data column.
pub(super) const FDA_APPLICATION: Column = ("identity/url", "FDA application");

/// The list whose records say whether the search matched them, and what the note under a table
/// calls the values of those it did not.
pub(super) const MATCHED: (&str, &str) = ("transcripts", "other transcripts' changes");

/// Leading columns in display order for each search table.
pub(super) fn columns(schema: &str) -> Option<&'static [Column]> {
    SEARCHES
        .iter()
        .find(|(name, _)| *name == schema)
        .map(|(_, columns)| *columns)
}

/// What stands between the values of one cell. A search's values can hold commas, as the
/// condition "Carcinoma, Non-Small-Cell Lung" does.
pub(super) fn between(schema: &str) -> &'static str {
    if columns(schema).is_some() || LISTS.contains(&schema) {
        "; "
    } else {
        ", "
    }
}
/// Searches with lists in their rows and no leading columns of their own.
const LISTS: &[&str] = &[
    DiagnosticCompanion::SCHEMA,
    DrugPurpleBookProducts::SCHEMA,
    GwasPage::SCHEMA,
    PgxDiscovery::SCHEMA,
];

const SEARCHES: &[(&str, &[Column])] = &[
    (
        TrialPage::SCHEMA,
        &[
            ("nct_id", ""),
            ("title", ""),
            ("status", ""),
            ("phases", ""),
            ("conditions", ""),
            ("interventions", ""),
            ("matched_arms/*/label", "Matched arms"),
            ("sponsor", ""),
            ("start_date", ""),
        ],
    ),
    (
        NciTrialPage::SCHEMA,
        &[
            ("id/id", "ID"),
            ("title", ""),
            ("status", ""),
            ("phases", ""),
            ("study_type", ""),
            ("matched_site/name", "Matched site"),
            ("matching_sites", ""),
            ("start_date", ""),
            ("completion_date", ""),
        ],
    ),
    (
        ArticlePage::SCHEMA,
        &[
            ("pmid", ""),
            ("header/title", ""),
            ("sentence/text", "Sentence"),
            ("header/journal", ""),
            ("header/date", ""),
            ("header/first_author", ""),
            ("header/doi", "DOI"),
            ("counts/cited_by", ""),
            ("header/types", ""),
            ("header/europepmc_id", "Europe PMC ID"),
        ],
    ),
    (
        VariantPage::SCHEMA,
        &[
            ("record/id", "ID"),
            ("label", "Name"),
            ("transcripts/*/hgvs_p", "Protein change"),
            ("transcripts/*/hgvs_c", "Coding change"),
            ("identity/genes/*/label", "Genes"),
            ("classifications/*/classification", "Classification"),
            ("classifications/*/review_status", "Review status"),
            ("identity/ids", "Identifiers"),
            ("source", ""),
        ],
    ),
    (
        GenePage::SCHEMA,
        &[
            ("hgnc_id", ""),
            ("symbol", ""),
            ("name", ""),
            ("location", ""),
            ("locus_group", ""),
            ("status", ""),
            ("match/kind", "Matched field"),
            ("match/text", "Matched text"),
        ],
    ),
    (
        DrugPage::SCHEMA,
        &[
            ("id", ""),
            ("name", ""),
            ("type", ""),
            ("matched_name", ""),
            ("application_numbers", ""),
            ("route", ""),
            ("effective_date", ""),
            ("source", ""),
            ("url", ""),
        ],
    ),
    (
        DrugFdaPage::SCHEMA,
        &[
            ("id", ""),
            ("name", ""),
            ("original_approval_date", ""),
            ("original_approval/date", "Original approval date"),
            ("latest_submission/date", "Latest submission date"),
            (
                "latest_submission/submission_type",
                "Latest submission type",
            ),
            ("latest_submission/status", "Latest submission status"),
            FDA_APPLICATION,
        ],
    ),
    (
        DrugCrlPage::SCHEMA,
        &[
            ("application_numbers", ""),
            ("company_name", ""),
            ("letter_date", ""),
            ("letter_type", ""),
            ("approval_status", ""),
            ("matched_in", ""),
            ("file_name", ""),
        ],
    ),
    (
        DrugPurpleBookPage::SCHEMA,
        &[
            ("bla", ""),
            ("name", ""),
            ("proper_name", ""),
            ("applicant", ""),
            ("approval_date", ""),
            ("license_type", ""),
            ("reference_name", ""),
            ("strength", ""),
        ],
    ),
    (
        DrugRecallPage::SCHEMA,
        &[("recall_number", ""), ("product_description", "")],
    ),
    (
        DrugSafetyCommunicationPage::SCHEMA,
        &[
            ("id", ""),
            ("title", ""),
            ("date", ""),
            ("issued", ""),
            ("updated", ""),
            ("drugs", ""),
            ("matched_in", ""),
            ("url", ""),
        ],
    ),
    (
        DrugSafetySignalPage::SCHEMA,
        &[("product", ""), ("signal", ""), ("quarter", "")],
    ),
    (
        DrugWhoPage::SCHEMA,
        &[
            ("reference", ""),
            ("inn_dosage_form_strength", ""),
            ("product_type", ""),
            ("therapeutic_area", ""),
            ("applicant", ""),
            ("dosage_form", ""),
            ("prequalified_on", ""),
            ("basis_of_listing", ""),
        ],
    ),
    (
        DrugWithdrawalPage::SCHEMA,
        &[("drug", ""), ("indication", "")],
    ),
    (
        DiseasePage::SCHEMA,
        &[
            ("concept/id", "ID"),
            ("concept/label", "Name"),
            ("ontology", ""),
            ("obsolete", ""),
            ("attribution/source", "Source"),
            ("attribution/url", "URL"),
        ],
    ),
    (
        DiagnosticPage::SCHEMA,
        &[
            ("header/id", ""),
            ("id", ""),
            ("header/pma_number", ""),
            ("header/supplement_number", ""),
            ("header/k_number", ""),
            ("header/recall_number", ""),
            ("header/name", ""),
            ("header/trade_name", ""),
            ("header/device_name", ""),
            ("product_name", ""),
            ("product_description", ""),
            ("header/applicant", ""),
            ("header/firm", ""),
            ("manufacturer", ""),
            ("header/laboratory/name", "Laboratory"),
            ("header/decision_date", ""),
            ("header/decision_description", ""),
            ("header/initiated", ""),
            ("header/status", ""),
            ("classification", ""),
            ("marker", ""),
            ("reason", ""),
            ("header/url", ""),
        ],
    ),
    (
        AdverseEventPage::SCHEMA,
        &[
            ("id", ""),
            ("event_type", ""),
            ("serious/meaning", "Serious"),
            ("first_received", ""),
            ("source", ""),
            ("serious/code", "Serious code"),
        ],
    ),
    (
        AuthorPage::SCHEMA,
        &[("id", ""), ("name", ""), ("affiliations", "")],
    ),
    (BiomarkerPage::SCHEMA, &[("name", ""), ("type", "")]),
    (
        OrganizationPage::SCHEMA,
        &[
            ("name", ""),
            ("family", ""),
            ("city", ""),
            ("state_or_province", ""),
            ("country", ""),
            ("count", ""),
        ],
    ),
    (
        PgxPage::SCHEMA,
        &[
            ("pairid/id", "ID"),
            ("genesymbol", "Gene"),
            ("drugname", "Drug"),
            ("cpiclevel", "CPIC level"),
            ("clinpgxlevel", "ClinPGx level"),
            ("pgxtesting", "PGx testing"),
            ("guidelinename", "Guideline"),
            ("guidelineurl", "Guideline URL"),
        ],
    ),
    (
        PhenotypePage::SCHEMA,
        &[
            ("id", ""),
            ("label", ""),
            ("match_type", ""),
            ("matched_field", ""),
            ("match_score", ""),
            ("attribution/url", "URL"),
        ],
    ),
    (
        ProteinPage::SCHEMA,
        &[
            ("protein/accession", ""),
            ("protein/name", ""),
            ("gene_names", ""),
            ("protein/length", ""),
            ("entry_id", ""),
            ("reviewed", ""),
            ("url", ""),
        ],
    ),
    (StudyPage::SCHEMA, &[("studyId", "ID"), ("name", "")]),
];
