//! Public schema contract tests; file I/O stays outside the pure library.
#![cfg(feature = "schema")]
#[path = "schemas/annotations.rs"]
mod annotations;
#[path = "schemas/article_rows.rs"]
mod article_rows;
#[path = "schemas/compatibility.rs"]
mod compatibility;
#[path = "schemas/compatibility_cases.rs"]
mod compatibility_cases;
#[path = "schemas/compatibility_recursive_cases.rs"]
mod compatibility_recursive_cases;
#[path = "schemas/compatibility_saved_cases.rs"]
mod compatibility_saved_cases;
#[path = "schemas/drug.rs"]
mod drug;
#[path = "schemas/generation.rs"]
mod generation;
#[path = "schemas/ownership.rs"]
mod ownership;
#[path = "schemas/policy.rs"]
mod policy;
#[path = "schemas/reachable.rs"]
mod reachable;
#[path = "schemas/release.rs"]
mod release;
#[path = "schemas/section_totals.rs"]
mod section_totals;
#[path = "schemas/temporal.rs"]
mod temporal;
#[test]
fn search_and_recommendation_rows_offer_only_filled_fields() -> Result<(), String> {
    article_rows::rows_offer_only_filled_fields()
}
#[test]
fn a_schema_file_no_contract_writes_is_refused() -> std::io::Result<()> {
    generation::a_schema_file_no_contract_writes_is_refused()
}
#[test]
fn checked_in_schemas_carry_only_reached_definitions() -> Result<(), Box<dyn std::error::Error>> {
    reachable::checked_in_schemas_carry_only_reached_definitions()
}
#[test]
fn pruning_keeps_definitions_reached_through_kept_ones() {
    reachable::pruning_keeps_definitions_reached_through_kept_ones();
}
#[test]
fn temporal_properties_have_one_type_across_registered_schemas() -> Result<(), String> {
    temporal::temporal_properties_have_one_type_across_registered_schemas()
}
#[test]
fn temporal_property_check_rejects_conflicting_definition_types() -> Result<(), String> {
    temporal::temporal_property_check_rejects_conflicting_definition_types()
}
#[path = "schemas/values.rs"]
mod values;

use biodata::*;
use biomcp_types::Article;
use biomcp_types::*;
use schemars::{JsonSchema, generate::SchemaSettings};
use serde_json::Value;
use std::{fs, path::Path};

struct Contract {
    kind: crate::schemas::policy::ContractKind,
    name: &'static str,
    id: &'static str,
    rust_type: &'static str,
    generate: fn() -> Value,
}

#[expect(
    clippy::expect_used,
    reason = "Schema test setup must serialize a generated schema"
)]
fn generate<T: JsonSchema>() -> Value {
    let mut schema = serde_json::to_value(
        SchemaSettings::draft2020_12()
            .into_generator()
            .into_root_schema_for::<T>(),
    )
    .expect("schema serializes");
    reachable::prune(&mut schema);
    schema
}

macro_rules! contracts {
        ($($ty:ty => ($name:literal, $id:expr $(, $kind:ident)?)),* $(,)?) => {
            vec![$(Contract {
                kind: contracts!(@kind $($kind)?),
                name: $name,
                id: $id,
                rust_type: std::any::type_name::<$ty>(),
                generate: contracts!(@generate $ty $(, $kind)?),
            }),*]
        };
        (@generate $ty:ty, query) => { crate::schemas::generation::query::<$ty> };
        (@generate $ty:ty) => { crate::schemas::generation::reply::<$ty> };
        (@kind query) => { crate::schemas::policy::ContractKind::Query };
        (@kind) => { crate::schemas::policy::ContractKind::Reply };
    }

macro_rules! reply_contracts {
    ($($method:ident: $body:ty => $name:literal),+ $(,)?) => {
        vec![$(Contract {
            kind: policy::ContractKind::Reply,
            name: $name,
            id: <$body as ResponseBody>::SCHEMA,
            rust_type: std::any::type_name::<Envelope<$body>>(),
            generate: generation::reply::<Envelope<$body>>,
        }),+]
    };
}

#[path = "schemas/commands.rs"]
mod commands;

#[path = "schemas/disease.rs"]
mod disease;

#[path = "schemas/registry.rs"]
mod registry;
use registry::{common_registry, research_registry};

fn article_registry() -> Vec<Contract> {
    contracts! {
        Article => ("article", "biomcp.article/5"),
        EuropePmcId => ("europepmc-id", "biodata.europepmc-id/2"),
        Pmid => ("pmid", "biodata.pmid/2"),
        Pmcid => ("pmcid", "biodata.pmcid/2"),
        Doi => ("doi", "biodata.doi/2"),
    }
}

fn registry() -> Vec<Contract> {
    let mut contracts = contracts! {
        HttpHealth => ("http-health", "biomcp.http-health/2"),
        Markdown => ("markdown", "biodata.markdown/2"),
        ErrorEnvelope => ("error", "biomcp.error/5"),
        CellLineSearch => ("cell-line-search-query", "biomcp.cell-line-search-query/2", query),
        Request => ("request", "biomcp.request/32", query),
        HgncId => ("hgnc-id", "biodata.hgnc-id/2"),
        PartialDate => ("partial-date", "biodata.partial-date/2"),
        Position1 => ("position1", "biodata.position1/1"),
        Span0 => ("span0", "biodata.span0/1"),
        Text => ("text", "biodata.text/2"),
        Source => ("source", "biomcp.source/1"),
        Reason => ("reason", "biomcp.reason/2"),
        ProblemCode => ("problem-code", "biomcp.problem-code/1"),
        Problem => ("problem", "biomcp.problem/2"),
        GeneInput => ("gene-input", "biomcp.gene-input/2", query),
        Gene => ("gene", "biodata.gene/9"),
        GeneHeader => ("gene-header", "biomcp.gene-header/7"),
        GeneResolution => ("gene-resolution", "biomcp.gene-resolution/9"),
        NcbiGeneId => ("ncbi-gene-id", "biodata.ncbi-gene-id/2"),
        EnsemblGeneId => ("ensembl-gene-id", "biodata.ensembl-gene-id/2"),
        GeneSymbol => ("gene-symbol", "biodata.gene-symbol/2"),
        UniProtAcc => ("uniprot-acc", "biodata.uniprot-acc/1"),
        OmimId => ("omim-id", "biodata.omim-id/1"),
        AccessionBase => ("accession-base", "biodata.accession-base/2"),
        SourceGeneRef => ("gene-ref", "biodata.gene-ref/3"),
        Cytoband => ("cytoband", "biodata.cytoband/1"),
        GeneLocation => ("gene-location", "biodata.gene-location/1"),
        GenomicInterval => ("genomic-interval", "biodata.genomic-interval/2"),
        GeneStatus => ("gene-status", "biodata.gene-status/1"),
        LocusGroup => ("locus-group", "biodata.locus-group/1"),
        LocusType => ("locus-type", "biodata.locus-type/1"),
        MatchKind => ("match-kind", "biodata.match-kind/1"),
        Mane => ("mane", "biodata.mane/1"),
        Summary => ("gene-summary", "biodata.gene-summary/4"),
        SummarySource => ("summary-source", "biodata.summary-source/1"),
        HgncStatus => ("hgnc-status", "biodata.hgnc-status/2"),
        Build => ("build", "biodata.build/2"),
        Strand => ("strand", "biodata.strand/1"),
        SavedRef => ("saved-ref", "biomcp.saved-ref/1"),
        SavedSearch => ("saved-search", "biomcp.saved-search/1"),
        SavedList => ("saved-list", "biomcp.saved-list/1"),
        SavedSnapshot => ("saved-snapshot", "biomcp.saved-snapshot/1"),
        ChangeReport => ("change-report", "biomcp.change-report/1"),
        SavedNote => ("saved-note", "biomcp.saved-note/1"),
    };
    contracts.extend(common_registry());
    contracts.extend(article_registry());
    contracts.extend(research_registry());
    contracts.extend(disease::registry());
    contracts.extend(variant_contracts());
    contracts.extend(trial_contracts());
    contracts.extend(drug_contracts());
    contracts.extend(commands::registry());
    contracts.extend(biomcp_types::reply_types!(reply_contracts));
    contracts
}

fn variant_contracts() -> Vec<Contract> {
    contracts! {
        PopulationFrequency => ("population-frequency", "biodata.population-frequency/9"),
        Statement => ("statement", "biodata.statement/8"),
    }
}

fn drug_contracts() -> Vec<Contract> {
    contracts! {
        DrugId => ("drug-id", "biodata.drug-id/2"),
        DrugIdentityLevel => ("drug-identity-level", "biodata.drug-identity-level/1"),
        DrugIdentity => ("drug-identity", "biodata.drug-identity/6"),
        DrugIdentityRelation => ("drug-identity-relation", "biodata.drug-identity-relation/7"),
        DrugProduct => ("drug-product", "biodata.drug-product/7"),
        DrugLabelReference => ("drug-label-reference", "biodata.drug-label-reference/5"),
        DrugLabelSection => ("drug-label-section", "biodata.drug-label-section/5"),
        DrugNativeTarget => ("drug-native-target", "biodata.drug-native-target/3"),
        DrugDiseaseReference => ("drug-disease-reference", "biodata.drug-disease-reference/3"),
        DrugStage => ("drug-stage", "biodata.drug-stage/1"),
        DrugNativeReference => ("drug-native-reference", "biodata.drug-native-reference/2"),
        DrugTargetRelation => ("drug-target-relation", "biodata.drug-target-relation/9"),
        DrugIndicationClaim => ("drug-indication-claim", "biodata.drug-indication-claim/9"),
        DrugInteractionClaim => ("drug-interaction-claim", "biodata.drug-interaction-claim/9"),
        AuthorizationDate => ("authorization-date", "biodata.authorization-date/4"),
        AuthorizationEvent => ("authorization-event", "biodata.authorization-event/5"),
        DrugNameSelector => ("drug-name-selector", "biomcp.drug-name-selector/1", query),
        DrugWhoRow => ("drug-who-row", "biodata.drug-who-row/4"),
        DrugSource => ("drug-source", "biomcp.drug-source/1"),
        DrugSection => ("drug-section", "biomcp.drug-section/1"),
        DrugHeader => ("drug-header", "biomcp.drug-header/4"),
        DrugRecallHeader => ("drug-recall-header", "biodata.drug-recall-header/4"),
    }
}

fn trial_contracts() -> Vec<Contract> {
    contracts! {
        TrialConditionResolution => ("trial-condition-resolution", "biomcp.trial-condition-resolution/5"),
        NctId => ("nct-id", "biodata.nct-id/1"),
        TrialHeader => ("trial-header", "biomcp.trial-header/8"),
    }
}

/// Checked-in contracts list names alphabetically at every depth, as they did before
/// serde_json kept insertion order (0972), so the files and the binary that reads them stay as they were.
fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let mut names: Vec<_> = fields.iter().collect();
            names.sort_unstable_by(|left, right| left.0.cmp(right.0));
            Value::Object(
                names
                    .into_iter()
                    .map(|(name, field)| (name.clone(), sorted(field)))
                    .collect(),
            )
        }
        Value::Array(items) => Value::Array(items.iter().map(sorted).collect()),
        _ => value.clone(),
    }
}

#[test]
fn checked_in_schema_definition_names_have_one_body() -> Result<(), Box<dyn std::error::Error>> {
    release::checked_in_schema_definition_names_have_one_body()
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "Schema contract tests own file and environment I/O outside the pure library"
)]
fn checked_in_schemas_match_types() {
    let update = std::env::var_os("UPDATE_SCHEMAS").is_some_and(|value| value == "1");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas");
    let reviews = policy::read_reviews().expect("read reviewed schema transitions");
    // Collect and check the whole registry before writing any contract.
    let pending: Vec<_> = registry()
        .into_iter()
        .map(|contract| {
            let mut new = (contract.generate)();
            new["$id"] = contract.id.into();
            generation::command_descriptions(&mut new, contract.id);
            compatibility::check_reviewed(&new, &new, contract.kind, &reviews)
                .unwrap_or_else(|error| panic!("{}: {error}", contract.name));
            let path = root.join(format!("{}.json", contract.name));
            let published = contract.id.starts_with("biodata.").then(|| {
                let document = generation::published(contract.id)
                    .unwrap_or_else(|| panic!("the pinned BioData lacks {}", contract.id));
                let parsed = serde_json::from_str(document).expect("parse published schema");
                generation::same_shape(parsed, &new, contract.id);
                document
            });
            if path.exists() {
                let mut old: Value =
                    serde_json::from_str(&fs::read_to_string(&path).expect("read contract"))
                        .expect("parse contract");
                if published.is_some() {
                    old = generation::reply_view(old);
                }
                compatibility::check_reviewed(&old, &new, contract.kind, &reviews)
                    .unwrap_or_else(|error| panic!("{}: {error}", contract.name));
            } else {
                assert!(update, "missing {}", path.display());
            }
            let bytes = published.map_or_else(
                || {
                    format!(
                        "{}\n",
                        serde_json::to_string_pretty(&sorted(&new)).expect("serialize schema")
                    )
                },
                str::to_owned,
            );
            (path, bytes)
        })
        .collect();
    if update {
        fs::create_dir_all(&root).expect("create schema directory");
    }
    generation::refuse_stray_files(&root, pending.iter().map(|(path, _)| path));
    for (path, bytes) in pending {
        // The CLI embeds these files. Rewriting identical bytes forces another build.
        if fs::read(&path).is_ok_and(|old| old == bytes.as_bytes()) {
            continue;
        }
        assert!(
            update,
            "schema drift at {}; review compatibility before UPDATE_SCHEMAS=1",
            path.display()
        );
        fs::write(&path, bytes).expect("write contract");
    }
}

#[test]
fn consumed_queries_stay_inside_the_flat_command_grammar() {
    for schema in [
        generate::<BiomarkerSearch>(),
        generate::<BiomarkerGet>(),
        generate::<StudySearch>(),
        generate::<StudyGet>(),
        generate::<GeneGet>(),
        generate::<GeneSearch>(),
        generate::<ArticleSearch>(),
    ] {
        assert_eq!(schema["type"], "object");
        assert!(schema.get("oneOf").is_none());
        if schema.get("anyOf").is_some() {
            assert!(
                compatibility::selectors(&schema)
                    .expect("selector union")
                    .is_some()
            );
        }
        for property in schema["properties"]
            .as_object()
            .expect("query properties")
            .values()
        {
            flat_value(&schema, property);
        }
    }
}
#[expect(
    clippy::expect_used,
    reason = "The grammar contract must fail on unresolved generated schema references"
)]
fn flat_value(root: &Value, node: &Value) {
    if let Some(reference) = node.get("$ref").and_then(Value::as_str) {
        flat_value(
            root,
            root.pointer(reference.strip_prefix('#').expect("local reference"))
                .expect("resolved reference"),
        );
    } else if let Some(branches) = node.get("anyOf").and_then(Value::as_array) {
        assert_eq!(
            branches.len(),
            2,
            "Query schemas must stay inside the supported flat command grammar"
        );
        assert_eq!(
            branches
                .iter()
                .filter(|branch| branch["type"] == "null")
                .count(),
            1,
            "Query schemas must stay inside the supported flat command grammar"
        );
        for branch in branches.iter().filter(|branch| branch["type"] != "null") {
            flat_value(root, branch);
        }
    } else if node["type"] == "array" {
        let items = node.get("items").expect("array items");
        assert_ne!(
            items["type"], "array",
            "Query schemas must stay inside the supported flat command grammar"
        );
        flat_value(root, items);
    } else {
        assert!(
            ["string", "integer", "boolean"].contains(&node["type"].as_str().expect("scalar type")),
            "Query schemas must stay inside the supported flat command grammar"
        );
    }
}

#[test]
fn generated_schemas_preserve_release_contracts() -> Result<(), Box<dyn std::error::Error>> {
    release::generated_schemas_preserve_release_contracts()
}

#[test]
fn published_reply_contracts_are_open_and_query_choices_stay_closed() {
    for contract in registry() {
        let mut schema = (contract.generate)();
        schema["$id"] = contract.id.into();
        compatibility::check_reviewed(&schema, &schema, contract.kind, &policy::Reviews::default())
            .unwrap_or_else(|error| panic!("{}: {error}", contract.name));
        match contract.kind {
            policy::ContractKind::Reply => assert_open(&schema, contract.name),
            policy::ContractKind::Query => {
                assert!(
                    schema.get("x-extensible-enum").is_none(),
                    "{}",
                    contract.name
                );
            }
        }
    }
    for (schema, expected) in [
        (generation::reply::<biomcp_types::Source>(), "hgnc"),
        (generation::reply::<biomcp_types::Reason>(), "not-found"),
        (generation::reply::<biomcp_types::DrugSource>(), "chembl"),
        (generation::reply::<biodata::Proposition>(), "pathogenicity"),
        (generation::reply::<biodata::Predicate>(), "is_causal_for"),
    ] {
        assert!(schema.get("enum").is_none(), "reply enum remains closed");
        assert!(
            schema["x-extensible-enum"]
                .as_array()
                .unwrap()
                .contains(&expected.into())
        );
        let validator = jsonschema::draft202012::new(&schema).unwrap();
        assert!(validator.is_valid(&serde_json::json!("future_value")));
        assert!(!validator.is_valid(&serde_json::json!(42)));
    }
    let drug = generation::query::<biomcp_types::DrugGet>();
    let validator = jsonschema::draft202012::new(&drug).unwrap();
    assert!(validator.is_valid(&serde_json::json!({"input":"CHEMBL941","source":"chembl"})));
    assert!(
        !validator.is_valid(&serde_json::json!({"input":"CHEMBL941","source":"future_source"}))
    );
    let schema = generation::query::<biomcp_types::GeneGet>();
    assert_eq!(schema["additionalProperties"], false);
    let validator = jsonschema::draft202012::new(&schema).unwrap();
    assert!(validator.is_valid(&serde_json::json!({"input":["KRAS"]})));
    assert!(!validator.is_valid(&serde_json::json!({"input":["KRAS"],"future_field":true})));
}

fn assert_open(value: &Value, name: &str) {
    match value {
        Value::Object(object) => {
            assert_ne!(
                object.get("additionalProperties"),
                Some(&Value::Bool(false)),
                "{name}"
            );
            assert!(
                !object.contains_key("x-enum-open"),
                "unpublished marker in {name}"
            );
            for child in object.values() {
                assert_open(child, name);
            }
        }
        Value::Array(items) => {
            for child in items {
                assert_open(child, name);
            }
        }
        _ => {}
    }
}

#[test]
fn population_frequencies_share_one_bounded_fraction() {
    let schema = generate::<biodata::PopulationFrequency>();
    for field in ["allele_frequency", "faf95"] {
        assert_eq!(
            schema["properties"][field]["anyOf"][0]["$ref"], "#/$defs/Fraction",
            "{field} uses Fraction"
        );
    }
    assert_eq!(schema["$defs"]["Fraction"]["minimum"], 0.0);
    assert_eq!(schema["$defs"]["Fraction"]["maximum"], 1.0);
}

#[test]
fn source_forms_and_profile_members_match_admitted_subject_levels()
-> Result<(), Box<dyn std::error::Error>> {
    let schema = generate::<VariantRef>();
    let branches = schema["oneOf"].as_array().ok_or("reference branches")?;
    for (level, field, count) in [("source", "forms", 2), ("profile", "members", 3)] {
        let branch = branches
            .iter()
            .find(|branch| branch["properties"]["level"]["const"] == level)
            .ok_or("reference level")?;
        let items = branch["properties"][field]["items"]["oneOf"]
            .as_array()
            .ok_or("flat tagged item branches")?;
        assert_eq!(items.len(), count);
        for item in items {
            assert_eq!(item["type"], "object");
            assert_eq!(item["properties"]["level"]["type"], "string");
            assert!(item["properties"]["level"]["const"].is_string());
            assert!(
                item["required"]
                    .as_array()
                    .ok_or("required fields")?
                    .iter()
                    .any(|field| field == "level")
            );
            assert!(item.get("allOf").is_none());
            assert!(item.get("$ref").is_none());
        }
    }
    let validator = jsonschema::draft202012::new(&schema)?;
    let allele = serde_json::json!({"level":"allele", "id":"VCV000013961.3"});
    let protein =
        serde_json::json!({"level":"protein", "gene":{"label":"EGFR"}, "label":"source label"});
    let source = |forms| {
        serde_json::json!({
            "level":"source", "record":"civic:1", "feature":"native feature", "forms":forms
        })
    };
    let profile = |members| {
        serde_json::json!({
            "level":"profile", "record":"1", "label":"native profile", "members":members
        })
    };
    for (value, valid) in [
        (source(vec![allele.clone()]), true),
        (source(vec![protein.clone()]), true),
        (profile(vec![allele.clone(), protein, source(vec![])]), true),
        (source(vec![source(vec![])]), false),
        (source(vec![profile(vec![])]), false),
        (profile(vec![profile(vec![])]), false),
        (profile(vec![source(vec![source(vec![allele])])]), false),
    ] {
        assert_eq!(validator.is_valid(&value), valid, "schema: {value}");
        assert_eq!(
            serde_json::from_value::<VariantRef>(value.clone()).is_ok(),
            valid,
            "admission: {value}"
        );
    }
    Ok(())
}

#[test]
fn identifier_objects_use_namespace_and_id() -> Result<(), Box<dyn std::error::Error>> {
    release::identifier_objects_use_namespace_and_id()
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "Schema contracts read published files at the existing test I/O boundary"
)]
fn every_command_path_has_one_grammar_or_one_shared_rewrite()
-> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas");
    let schemas = fs::read_dir(root)?
        .map(|entry| {
            let schema: Value = serde_json::from_str(&fs::read_to_string(entry?.path())?)?;
            Ok(schema
                .get("$id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned())
        })
        .collect::<Result<std::collections::BTreeSet<_>, Box<dyn std::error::Error>>>()?;
    commands::every_path_has_one_grammar_or_one_shared_rewrite(&schemas)
}

#[test]
fn section_rules_keep_the_complete_source_owned_prose() -> Result<(), String> {
    generation::section_rules_keep_the_complete_source_owned_prose()
}

#[test]
fn required_component_annotations_are_metadata_with_checked_sources() -> Result<(), String> {
    annotations::required_component_annotations_are_metadata_with_checked_sources()
}

#[test]
fn every_object_with_a_native_total_also_states_its_total() -> Result<(), String> {
    section_totals::every_object_with_a_native_total_also_states_its_total()
}

#[test]
fn every_section_with_rows_states_its_total_at_the_top() -> Result<(), String> {
    section_totals::every_section_with_rows_states_its_total_at_the_top()
}
