//! Relation pages from one exact, versioned GTR test.
use super::DiagnosticCountUnit;
use crate::DiagnosticGet;
use biodata::GtrTestId;

page!(
    diagnostic,
    DiagnosticGenes,
    biodata::GtrGeneRow,
    DiagnosticGet,
    "biomcp.diagnostic-genes/7",
    "Native GTR gene relation rows without variant-coverage inference.",
    [
        /// Exact owning test accession and version for every row.
        pub test_id: GtrTestId,
    ]
);
page!(
    diagnostic,
    DiagnosticConditions,
    biodata::GtrConditionRow,
    DiagnosticGet,
    "biomcp.diagnostic-conditions/7",
    "Native GTR condition rows without ontology or clinical conversion.",
    [
        /// Exact owning test accession and version for every row.
        pub test_id: GtrTestId,
    ]
);
