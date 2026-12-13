//! A publisher's vocabulary value is never decoded straight into a closed enum, where a value
//! the list lacks would be dropped (decision 2026-12-13-unknown-publisher-vocabulary-values-are-
//! kept-as-text). Adapters read the text and type it beside the text they keep. This catches the
//! drops the `.ok()` audit cannot see: a closed enum read through the shared problems helper
//! (`Field<T>`), parsed (`parse::<T>`), or returned by a hand-written mapper (`-> Option<T>`).
use super::super::{Check, rust_files};
use super::tokens;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

/// BioData's closed vocabularies and the checked date used in source decoding. BioMCP's own
/// are read from biomcp-types. A new closed BioData vocabulary is added here.
const BIODATA_CLOSED: &[&str] = &[
    "AlphaGenomeBiosampleType",
    "AlphaGenomeDataType",
    "AlphaGenomeEndedness",
    "AlphaGenomeNonfiniteKind",
    "AlphaGenomeOntologyType",
    "AlphaGenomeStrand",
    "AnnotationKind",
    "ArticleBodyPartKind",
    "AssertionKind",
    "AuthorCountScope",
    "Build",
    "CitationIntent",
    "CtgovStudyType",
    "CtgovTrialPhase",
    "CtgovTrialStatus",
    "Direction",
    "DrugIdentityLevel",
    "DrugRecallClassification",
    "FaersSeriousnessStatus",
    "GeneStatus",
    "GenotypeFilter",
    "GtrMethodList",
    "GtrTestType",
    "GwasCatalogAlleleKind",
    "HgncStatus",
    "License",
    "LocusGroup",
    "LocusType",
    "MatchKind",
    "NciTrialPhase",
    "NciTrialStatus",
    "OncokbGeneType",
    "PartialDate",
    "PathwaySpecies",
    "PhenotypeHierarchyRelation",
    "PhenotypeSynonymClass",
    "PopulationDataType",
    "PopulationSex",
    "Predicate",
    "Proposition",
    "ProteinCoordinateConvention",
    "ProteinIsoformStatus",
    "ProteinSequenceAvailability",
    "PublicationRelationDirection",
    "PublicationRelationKind",
    "PublicationType",
    "PurpleBookLicense",
    "RnaUnit",
    "StudyFileKind",
    "SummarySource",
    "SupplementFileKind",
    "TrialArmKind",
    "TrialContactRole",
    "TrialDateKind",
    "TrialInterventionKind",
    "TrialOfficialRole",
    "TrialOutcomeKind",
    "TrialReferenceKind",
    "TrialSex",
    "TrialSiteStatus",
    "WhoDateStatus",
];

/// Reviewed sites: each keeps the publisher's text beside the typed value (rule 3), or types a
/// value that is not publisher vocabulary.
const ALLOWED: &[(&str, &str, &str)] = &[
    (
        "allele_registry/map.rs",
        "Build",
        "the registry's assembly is kept as ReferenceAssembly; Build only maps chromosomes",
    ),
    (
        "gtr/raw.rs",
        "GtrTestType",
        "an unlisted test type is kept as unlisted_test_type",
    ),
    (
        "purple_book/decode.rs",
        "PurpleBookLicense",
        "an unlisted license type is kept as unlisted_license_type",
    ),
    (
        "uniprot/entry/sections_map.rs",
        "ProteinIsoformStatus",
        "an unlisted isoform status is kept as unlisted_sequence_status",
    ),
    (
        "hgnc/fields.rs",
        "LocusGroup",
        "an unlisted locus group is kept as unlisted_locus_group",
    ),
    (
        "hgnc/fields.rs",
        "LocusType",
        "an unlisted locus type is kept as unlisted_locus_type",
    ),
    (
        "pubmed/map.rs",
        "PublicationType",
        "types is a deliberate projection of PubMed's clinically useful types (PM, question 2054)",
    ),
    (
        "nci/trial_map.rs",
        "TrialOutcomeKind",
        "NCI's outcome code is kept as kind_code beside the derived collection",
    ),
    (
        "assertion.rs",
        "Proposition",
        "a derived proposition beside the assertion's own classification label",
    ),
    (
        "civic/claim_vocab.rs",
        "Proposition",
        "a derived common statement beside the native CIViC claim, which keeps its wording",
    ),
    (
        "civic/claim_vocab.rs",
        "Predicate",
        "a derived common statement beside the native CIViC claim, which keeps its wording",
    ),
    (
        "civic/variant_claims.rs",
        "Direction",
        "a derived common statement beside the native CIViC claim, which keeps its wording",
    ),
    (
        "gwas/receive.rs",
        "GwasCatalogAlleleKind",
        "derived from the shape of an identifier that is itself kept",
    ),
    (
        "myvariant/search_build.rs",
        "Build",
        "a build calculated from coordinates (rule 2), not a stated vocabulary value",
    ),
    (
        "chembl/records.rs",
        "DrugNameMatch",
        "BioMCP's own account of how a typed name matched, not publisher vocabulary",
    ),
    (
        "mychem/names.rs",
        "DrugNameMatch",
        "BioMCP's own account of how a typed name matched, not publisher vocabulary",
    ),
    (
        "openfda_label/map.rs",
        "DrugNameMatch",
        "BioMCP's own account of how a typed name matched, not publisher vocabulary",
    ),
    (
        "openfda_label/mod.rs",
        "DrugNameMatch",
        "BioMCP's own account of how a typed name matched, not publisher vocabulary",
    ),
    (
        "registry.rs",
        "Source",
        "BioMCP's own source registry, not publisher vocabulary",
    ),
    (
        "registry.rs",
        "Use",
        "BioMCP's own source registry, not publisher vocabulary",
    ),
    (
        "article_rights/lookup.rs",
        "License",
        "a license decides whether text may be shown, so it is calculated (rule 2)",
    ),
    (
        "pmc_oa/mod.rs",
        "License",
        "a license decides whether text may be shown, so it is calculated (rule 2)",
    ),
    (
        "semantic_scholar/pdf.rs",
        "License",
        "a license decides whether text may be shown, so it is calculated (rule 2)",
    ),
];

pub(super) fn check(root: &Path) -> Check {
    let closed = closed(root)?;
    let base = root.join("crates/biomcp-adapters/src");
    let files: Vec<_> = rust_files(&base)?
        .into_iter()
        .map(|path| {
            let relative = path
                .strip_prefix(&base)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default();
            fs::read_to_string(&path).map(|text| (relative, tokens(&text)))
        })
        .collect::<Result<_, _>>()?;
    let local = declared(&files);
    let mut found = BTreeSet::new();
    for (path, source) in &files {
        let adapter = path.split('/').next().unwrap_or_default();
        let own = local.get(adapter);
        let mut names: BTreeMap<String, String> = closed
            .iter()
            .filter(|name| own.is_none_or(|own| !own.contains(*name)))
            .map(|name| (name.clone(), name.clone()))
            .collect();
        names.extend(aliases(source, &closed));
        for name in decoded(source, &names) {
            found.insert((path.clone(), name));
        }
    }
    let mut violations = Vec::new();
    for (path, name) in &found {
        if !ALLOWED.iter().any(|(p, n, _)| p == path && n == name) {
            violations.push(format!(
                "crates/biomcp-adapters/src/{path}: publisher vocabulary read into closed {name}; \
                 keep the publisher's text beside it, then list the site with its reason"
            ));
        }
    }
    // Like the value audit, the allowances belong to the repository: an isolated proof tree has
    // no audit file, so it plants reads without owing every listed one.
    let repository = root
        .join("crates/biomcp/tests/ratchets/adapter_value_audit.json")
        .is_file();
    for (path, name, _) in ALLOWED {
        if repository && !found.contains(&((*path).to_owned(), (*name).to_owned())) {
            violations.push(format!("{path}: stale closed-vocabulary allowance {name}"));
        }
    }
    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations.join("\n").into())
    }
}

/// BioData's closed vocabularies and each `wire_enum!` or `canonical_enum!` in biomcp-types.
fn closed(root: &Path) -> Result<BTreeSet<String>, Box<dyn std::error::Error>> {
    let mut names: BTreeSet<String> = BIODATA_CLOSED.iter().map(|n| (*n).to_owned()).collect();
    for path in rust_files(&root.join("crates/biomcp-types/src"))? {
        let source = tokens(&fs::read_to_string(&path)?);
        for (index, token) in source.iter().enumerate() {
            if !matches!(token.as_str(), "wire_enum" | "canonical_enum")
                || source.get(index + 1..index + 3) != Some(&["!".into(), "{".into()])
            {
                continue;
            }
            let mut at = index + 3;
            while source.get(at).is_some_and(|t| t == "#") {
                let mut depth = 0usize;
                while let Some(token) = source.get(at) {
                    at += 1;
                    match token.as_str() {
                        "[" => depth += 1,
                        "]" => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                }
            }
            if source.get(at).is_some_and(|t| t == "described") {
                at += 1;
            }
            if let Some(name) = source.get(at) {
                names.insert(name.clone());
            }
        }
    }
    Ok(names)
}

/// Types each adapter declares itself, such as a raw `Status` record, which shadow a vocabulary.
fn declared(files: &[(String, Vec<String>)]) -> BTreeMap<String, BTreeSet<String>> {
    let mut result: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (path, source) in files {
        let adapter = path.split('/').next().unwrap_or_default().to_owned();
        for pair in source.windows(2) {
            if let [keyword, name] = pair
                && matches!(keyword.as_str(), "struct" | "enum" | "type")
            {
                result
                    .entry(adapter.clone())
                    .or_default()
                    .insert(name.clone());
            }
        }
    }
    result
}

/// `use biodata::PublicationType as P` makes `P` name that closed vocabulary in its file.
fn aliases(source: &[String], closed: &BTreeSet<String>) -> BTreeMap<String, String> {
    source
        .windows(3)
        .filter_map(|window| match window {
            [name, keyword, alias] if keyword == "as" && closed.contains(name) => {
                Some((alias.clone(), name.clone()))
            }
            _ => None,
        })
        .collect()
}

/// Closed names read as `Field<T>`, `parse::<T>` or `-> Option<T>`, with any module path.
fn decoded(source: &[String], names: &BTreeMap<String, String>) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    for index in 0..source.len() {
        let at = |offset: usize, word: &str| source.get(index + offset).is_some_and(|t| t == word);
        let start = if at(0, "Field") && at(1, "<") {
            index + 2
        } else if (at(0, "parse") && at(1, ":") && at(2, ":") && at(3, "<"))
            || (at(0, "-") && at(1, ">") && at(2, "Option") && at(3, "<"))
        {
            index + 4
        } else {
            continue;
        };
        let mut position = start;
        while source.get(position + 1).is_some_and(|t| t == ":")
            && source.get(position + 2).is_some_and(|t| t == ":")
        {
            position += 3;
        }
        if let Some(name) = source.get(position).and_then(|name| names.get(name))
            && source.get(position + 1).is_some_and(|t| t == ">")
            // Checked dates remain available for parsing and comparing values after admission.
            && (name != "PartialDate" || at(0, "Field"))
        {
            result.insert(name.clone());
        }
    }
    result
}
