use jsonschema::{Retrieve, Uri, Validator};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    sync::Arc,
};

pub(super) const ARTIFACTS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/schemas.rs"));
// Only a resolution anchor. The custom retriever never performs external I/O.
const BASE: &str = "https://schema.invalid/";
const DIAGNOSTIC_CHARS: usize = 160;
#[expect(
    clippy::disallowed_types,
    reason = "Each embedded validator compiles once, on first use, and is shared across trials"
)]
type Compiled = std::sync::OnceLock<Result<Validator, String>>;
pub(super) struct Registry {
    artifacts: BTreeMap<String, Value>,
    retriever: Memory,
    validators: BTreeMap<String, Compiled>,
    words: BTreeSet<String>,
}

impl Registry {
    pub(super) fn embedded() -> Result<Arc<Self>, String> {
        #[expect(
            clippy::disallowed_types,
            reason = "Compile the immutable embedded schemas once and share the same fallible result across trials"
        )]
        static EMBEDDED: std::sync::OnceLock<Result<Arc<Registry>, String>> =
            std::sync::OnceLock::new();
        EMBEDDED
            .get_or_init(|| {
                let artifacts = ARTIFACTS
                    .iter()
                    .map(|(id, text)| {
                        serde_json::from_str(text)
                            .map(|value| ((*id).to_owned(), value))
                            .map_err(|_| {
                                format!("schema validation: invalid artifact {}", bounded(id))
                            })
                    })
                    .collect::<Result<_, _>>()?;
                Self::lazy(artifacts).map(Arc::new)
            })
            .clone()
    }

    tool_only! {
    /// Compile every artifact now, so an unresolvable reference fails at construction.
    pub(super) fn new(artifacts: BTreeMap<String, Value>) -> Result<Self, String> {
        let registry = Self::lazy(artifacts)?;
        registry.compile_all()?;
        Ok(registry)
    }
    }

    // Compiling every embedded schema took about 4.5 s of each runner start, and the
    // runner proofs start it once per probe case, so validators compile on first use (0960).
    fn lazy(artifacts: BTreeMap<String, Value>) -> Result<Self, String> {
        if let Some(id) = artifacts.iter().find_map(|(id, value)| {
            (value.get("$id").and_then(Value::as_str) != Some(id)).then_some(id)
        }) {
            return Err(format!(
                "schema validation: artifact identity mismatch {}",
                bounded(id)
            ));
        }
        let retriever = Memory(Arc::new(
            artifacts
                .iter()
                .map(|(id, value)| (format!("{BASE}{id}"), value.clone()))
                .collect(),
        ));
        let validators = artifacts
            .keys()
            .map(|id| (id.clone(), Compiled::new()))
            .collect();
        let mut words = BTreeSet::new();
        artifacts
            .values()
            .for_each(|value| choices(value, &mut words));
        Ok(Self {
            artifacts,
            retriever,
            validators,
            words,
        })
    }

    tool_only! {
    /// Compile every artifact; the first one that cannot compile is the error.
    pub(super) fn compile_all(&self) -> Result<(), String> {
        self.artifacts
            .keys()
            .try_for_each(|id| self.validator(id).map(|_| ()))
    }
    }

    /// Every listed choice and constant the schemas name that is a word, not a bare number,
    /// in lower case: command vocabulary such as sources, sections and kinds.
    pub(super) fn words(&self) -> &BTreeSet<String> {
        &self.words
    }

    fn validator(&self, id: &str) -> Result<&Validator, String> {
        let (artifact, compiled) = self
            .artifacts
            .get(id)
            .zip(self.validators.get(id))
            .ok_or_else(|| format!("schema validation: unknown identity {}", bounded(id)))?;
        compiled
            .get_or_init(|| {
                jsonschema::options()
                    .with_base_uri(BASE)
                    .with_retriever(self.retriever.clone())
                    .build(artifact)
                    .map_err(|_| {
                        format!("schema validation: cannot compile artifact {}", bounded(id))
                    })
            })
            .as_ref()
            .map_err(Clone::clone)
    }

    pub(super) fn validate(
        &self,
        value: &Value,
        args: &[String],
        success: bool,
    ) -> Result<(), String> {
        if let [command, id] = args
            && success
            && command == "schema"
            && let Some(artifact) = self.artifacts.get(id)
        {
            return if value == artifact {
                Ok(())
            } else {
                Err(format!(
                    "schema validation: raw artifact differs from requested {}",
                    bounded(id)
                ))
            };
        }
        let id = value
            .get("schema")
            .and_then(Value::as_str)
            .ok_or("schema validation: result requires a string schema identity")?;
        let validator = self.validator(id)?;
        check_empty_lists(value, id, validator)?;
        reject_nulls(value, "", id)?;
        if let Some(error) = validator.iter_errors(value).next() {
            return Err(format!(
                "schema validation: {} at {} violates {} ({})",
                bounded(id),
                bounded(&error.instance_path().to_string()),
                bounded(&error.schema_path().to_string()),
                error.kind().keyword()
            ));
        }
        Ok(())
    }
}

fn check_empty_lists(value: &Value, id: &str, validator: &Validator) -> Result<(), String> {
    if reject_empty_lists(value, "", id, &BTreeSet::new()).is_ok() {
        return Ok(());
    }
    // Generated reply schemas declare collections that serialize an empty default.
    // Inspect only the schema branches that apply to this reply.
    let evaluation = validator.evaluate(value);
    let allowed = evaluation
        .iter_annotations()
        .filter_map(|annotation| {
            annotation
                .annotations
                .value()
                .get("default")
                .and_then(Value::as_array)
                .filter(|items| items.is_empty())
                .map(|_| annotation.instance_location.as_str())
        })
        .collect();
    reject_empty_lists(value, "", id, &allowed)
}

fn reject_empty_lists(
    value: &Value,
    path: &str,
    schema: &str,
    allowed: &BTreeSet<&str>,
) -> Result<(), String> {
    match value {
        Value::Array(items) => {
            if items.is_empty()
                && !allowed.contains(path)
                && !gnomad_filters(path, schema)
                && !trial_secondary_ids(path, schema)
            {
                return Err(format!("product reply contains an empty list at {path}"));
            }
            for (index, item) in items.iter().enumerate() {
                reject_empty_lists(item, &format!("{path}/{index}"), schema, allowed)?;
            }
        }
        Value::Object(fields) => {
            for (name, item) in fields {
                let name = name.replace('~', "~0").replace('/', "~1");
                reject_empty_lists(item, &format!("{path}/{name}"), schema, allowed)?;
            }
        }
        _ => {}
    }
    Ok(())
}

// GnomadCounts.filters preserves supplied [] separately from an absent source field.
// See gnomad/variant/raw.rs and response/variant_population.rs; other empty lists still fail.
fn gnomad_filters(path: &str, schema: &str) -> bool {
    use biomcp_types::{ResponseBody, VariantCard, VariantPage, VariantPopulationResult};
    let population = if schema == VariantPopulationResult::SCHEMA {
        if let Some(index) = path
            .strip_prefix("/result/groups/")
            .and_then(|p| p.strip_suffix("/filters"))
        {
            return index.parse::<usize>().is_ok();
        }
        path.strip_prefix("/result/population/data/")
    } else {
        let candidates = if schema == VariantCard::SCHEMA {
            path.strip_prefix("/result/candidates/")
        } else if schema == VariantPage::SCHEMA {
            path.strip_prefix("/result/items/")
        } else {
            None
        };
        candidates
            .and_then(|p| p.split_once('/'))
            .filter(|(index, _)| index.parse::<usize>().is_ok())
            .and_then(|(_, p)| p.strip_prefix("sections/population/data/"))
    };
    matches!(
        population,
        Some("exome/filters" | "genome/filters" | "joint/data/filters")
    )
}

// An empty list records that the registry supplied no cross-references.
fn trial_secondary_ids(path: &str, schema: &str) -> bool {
    use biomcp_types::{NciTrialCards, NciTrialPage, ResponseBody, TrialCards};
    let Some((index, field)) = path
        .strip_prefix("/result/items/")
        .and_then(|rest| rest.split_once('/'))
    else {
        return false;
    };
    index.parse::<usize>().is_ok()
        && matches!(
            (schema, field),
            (
                TrialCards::SCHEMA | NciTrialCards::SCHEMA,
                "card/secondary_ids"
            ) | (NciTrialPage::SCHEMA, "secondary_ids")
        )
}

// DiseaseAssociation explicitly preserves a publisher null separately from a missing aggregator.
// Only its association-row position in the four public response types admits that value.
fn explicit_null(path: &str, schema: &str) -> bool {
    use biomcp_types::{
        DiseaseGenes, DiseasePhenotypes, PhenotypeDiseases, PhenotypeGenes, ResponseBody,
    };
    let association = [
        DiseaseGenes::SCHEMA,
        DiseasePhenotypes::SCHEMA,
        PhenotypeDiseases::SCHEMA,
        PhenotypeGenes::SCHEMA,
    ]
    .contains(&schema);
    association
        && path
            .strip_prefix("/result/items/")
            .and_then(|rest| rest.strip_suffix("/association/aggregator_knowledge_source"))
            .is_some_and(|index| index.parse::<usize>().is_ok())
}

fn reject_nulls(value: &Value, path: &str, schema: &str) -> Result<(), String> {
    match value {
        Value::Null if !explicit_null(path, schema) => {
            return Err(format!("product reply contains null at {path}"));
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                reject_nulls(item, &format!("{path}/{index}"), schema)?;
            }
        }
        Value::Object(fields) => {
            for (name, item) in fields {
                let name = name.replace('~', "~0").replace('/', "~1");
                reject_nulls(item, &format!("{path}/{name}"), schema)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn choices(value: &Value, words: &mut BTreeSet<String>) {
    match value {
        Value::Object(fields) => {
            for (name, item) in fields {
                match (name.as_str(), item) {
                    ("enum", Value::Array(items)) => {
                        items.iter().for_each(|item| word(item, words))
                    }
                    ("const", item) => word(item, words),
                    _ => choices(item, words),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| choices(item, words)),
        _ => {}
    }
}

fn word(value: &Value, words: &mut BTreeSet<String>) {
    if let Some(text) = value.as_str()
        && !text.chars().all(|c| c.is_ascii_digit())
    {
        words.insert(text.to_lowercase());
    }
}

#[derive(Clone)]
struct Memory(Arc<BTreeMap<String, Value>>);

impl Retrieve for Memory {
    fn retrieve(&self, uri: &Uri<String>) -> Result<Value, Box<dyn Error + Send + Sync>> {
        self.0
            .get(uri.as_str())
            .cloned()
            .ok_or_else(|| "unregistered schema reference; external retrieval disabled".into())
    }
}

fn bounded(text: &str) -> String {
    let mut chars = text.chars();
    let prefix: String = chars.by_ref().take(DIAGNOSTIC_CHARS).collect();
    if chars.next().is_some() {
        format!("{prefix}…")
    } else {
        prefix
    }
}
