//! Disease matches and gene links as supplied by one named HPO release.
use crate::DiseaseSearch;
use biodata::HpoDiseaseMatch;

page!(@body, HpoDiseasePage, HpoDiseaseMatch, DiseaseSearch, "biomcp.disease-hpo-page/1",
    "One page of disease matches from a named HPO release.", [Eq],
    "Distinct original disease IDs in identifier order.", [
        /// Publisher release tag shared by all three files.
        pub release: Box<str>,
    ], []);
