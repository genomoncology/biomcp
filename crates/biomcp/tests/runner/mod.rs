mod argument_recovery;
mod corporate;
mod credential_containment;
mod drug_identity;
mod drug_name_load;
mod drug_names;
mod enum_case;
mod key_reload;
mod local_files;
mod protein_commands;
tool_only! { mod trial_condition; }
tool_only! { pub(super) mod other_source_value_proof; }
mod article_abstract;
mod article_hyphen;
mod article_lean;
mod article_pools;
mod article_save;
mod article_save_reply;
mod assertions;
mod author_pools;
pub(super) mod case_main;
mod status_words;
tool_only! { pub(super) mod cell_line; }
tool_only! { mod disease_mydisease; }
tool_only! { mod disease_ols; }
tool_only! { mod disease_seer; }
mod execution;
mod faers_names;
mod faers_search;
mod fields_sweep;
mod native_fields;
#[path = "../support/pool_contracts.rs"]
mod pool_contract;
#[path = "../support/synthetic_contracts.rs"]
mod required_contract;
tool_only! { pub(super) mod tools_api; }
tool_only! { pub(super) mod proof_requirements; }
mod features;
use crate::runner::transcript::trial as transcript_trial;
mod alphagenome;
mod alphagenome_tls;
mod biodata_schemas;
mod bundle_pinned;
mod bundle_refresh;
mod bundle_sync;
mod bundle_wait;
mod cache_admission;
mod cache_contention;
mod call_queue;
mod capture;
mod citation_values;
mod cli_errors;
mod clinpgx;
mod configuration;
mod cpic;
mod declared_use;
mod diagnostic_cdx;
mod diagnostic_retirements;
mod diagnostic_who;
mod disease_monarch;
mod disease_next;
mod drug_approvals;
mod drug_civic;
mod drug_civic_fixtures;
mod drug_label;
mod drug_next;
mod evidence;
mod faers_get;
mod fda_signals_fallback;
mod gene_names;
mod held_proxy;
mod help_contract;
mod help_examples;
mod hgnc_sync;
mod hosted_cancel;
mod hosted_deadline;
mod hosted_pacing;
mod housekeeping;
mod http;
#[cfg(unix)]
mod http_busy;
mod http_capacity;
mod http_limits;
#[cfg(unix)]
mod key_input;
mod key_registration;
pub(super) mod launch;
mod licensed_cache;
mod maude;
mod maude_budget;
mod mcp;
mod mcp_boundaries;
mod mcp_hosted;
mod nci;
mod offset_walks;
mod recurrence;
mod remote_tools;
mod replay;
mod request_keys;
mod saved_terms;
mod socket_read;
mod source_pacing;
mod source_status;
tool_only! { mod negative_cases; }
use biomcp_test_support::network_stub;
mod first_read;
mod normalization;
mod oncokb;
mod oncokb_context;
mod orphadata_api;
mod orphadata_sync;
mod output_stream;
mod pathway_budgets;
mod pathway_commands;
mod pathway_get_pages;
mod pathway_sections;
mod pdf;
mod pdf_child;
mod pgx_retirements;
mod phenotype;
mod process;
pub(super) mod proof;
mod protein_budgets;
mod protein_coordinates;
mod protein_domains;
mod protein_sections;
mod protocol;
mod publication;
mod reply_comparison;
mod research;
mod response_cases;
mod revision_continuity;
mod schema;
mod skill;
tool_only! { mod schema_evolution; }
mod schema_proof;
tool_only! { mod semantic_tables; }
mod cache_errors;
mod saved_files;
mod saved_hosted;
mod snapshot_errors;
mod source_queries;
mod source_terms;
mod source_text;
mod store_clean;
mod store_coexistence;
mod study_catalog;
mod transcript;
mod trial_binding;
mod trial_continuation;
mod trial_gene;
mod trial_get;
mod trial_results;
mod trial_sites;
mod vaers;
mod variant;
mod variant_civic;
mod variant_hotspots;
mod variant_population;
mod wikipathways;
mod word_next;
mod word_order;

pub(super) fn output_limit(name: &str) -> Result<usize, String> {
    let limits: std::collections::BTreeMap<String, usize> =
        serde_saphyr::from_str(&launch::fixture_text("runner-output-budgets.yaml")?)
            .map_err(|error| error.to_string())?;
    limits
        .get(name)
        .copied()
        .ok_or_else(|| format!("missing output budget: {name}"))
}

use libtest_mimic::Trial;
use serde_json::Value;
use std::{fs, path::Path, sync::Arc};

mod case_data;
use case_data::{Case, Step, collect, read_case};
mod sequence;
use sequence::run_sequence;

fn case_name(path: &Path, root: &Path) -> Result<String, String> {
    Ok(path
        .strip_prefix(root)
        .map_err(|error| error.to_string())?
        .iter()
        .map(|part| part.to_str().ok_or("case path must be UTF-8"))
        .collect::<Result<Vec<_>, _>>()?
        .join("/"))
}

pub(super) fn discover(root: &Path) -> Result<Vec<Trial>, String> {
    let mut paths = Vec::new();
    collect(root, &mut paths).map_err(|error| format!("{}: {error}", root.display()))?;
    paths.sort();
    if paths.is_empty() {
        return Err(format!("{}: no YAML cases", root.display()));
    }
    let registry = schema::Registry::embedded()?;
    let trials = paths
        .into_iter()
        .map(|path| {
            let name = case_name(&path, root)?;
            let case = read_case(&path)?;
            let name = format!("{}/{name}", case.feature);
            let registry = Arc::clone(&registry);
            Ok(transcript_trial(name, move || {
                run_case(&path, &registry).map(|_| ()).map_err(Into::into)
            }))
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(trials)
}

pub(super) fn validate_features(trials: &[Trial], complete: bool) -> Result<(), String> {
    features::validate(
        launch::feature_list(),
        trials.iter().map(Trial::name),
        complete,
    )
}

fn run_case(path: &Path, registry: &schema::Registry) -> Result<Value, String> {
    run_case_owned(path, registry, None)
}

fn run_case_owned(
    path: &Path,
    registry: &schema::Registry,
    replay_owner: Option<Arc<tempfile::TempDir>>,
) -> Result<Value, String> {
    let case = read_case(path)?;
    run_loaded_case(case, path, registry, replay_owner)
}

fn run_loaded_case(
    mut case: case_data::Case,
    path: &Path,
    registry: &schema::Registry,
    replay_owner: Option<Arc<tempfile::TempDir>>,
) -> Result<Value, String> {
    if case.story.trim().is_empty() || case.steps.is_empty() {
        return Err("case requires a story and at least one step".into());
    }
    load_floors(&mut case, path)?;
    let expectations = case
        .steps
        .iter()
        .enumerate()
        .map(|(index, step)| {
            if step.mcp_call.is_some()
                && (step.run.is_some()
                    || step.mcp.is_some()
                    || step.follow.is_some()
                    || step.walk.is_some())
            {
                return Err("named MCP call requires its own step".into());
            }
            if (step.hosted || step.http) && step.mcp.is_none() {
                return Err("a hosted or HTTP step requires mcp".into());
            }
            if step.hosted && step.http {
                return Err("a step is hosted or plain HTTP, not both".into());
            }
            if step.run.is_none()
                && step.mcp.is_none()
                && step.mcp_call.is_none()
                && step.follow.is_none()
            {
                return Err("step requires run, mcp or mcp_call".into());
            }
            assertions::prepare(step)
                .map_err(|error| format!("{}; step {}: {error}", case.story, index + 1))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut environment = launch::Environment::new().map_err(|error| error.to_string())?;
    if let Some(owner) = replay_owner {
        environment = environment.with_replay_owner(owner);
    }
    environment
        .case_config(&case)
        .map_err(|error| error.to_string())?;
    let replay = response_cases::replay(&environment, case.replay.as_deref(), case.cache_acquired)?;
    let mut previous = None;
    for (index, (step, expectations)) in case.steps.iter().zip(&expectations).enumerate() {
        transcript::case_step(index);
        previous = Some(
            run_sequence(
                step,
                &environment,
                expectations,
                registry,
                replay.as_deref(),
                previous.as_ref(),
                index.checked_sub(1).and_then(|index| case.steps.get(index)),
            )
            .map_err(|error| format!("{}; step {}: {error}", case.story, index + 1))?,
        );
    }
    previous.ok_or_else(|| "case requires at least one step".into())
}

pub(super) fn protocol_trials() -> Vec<Trial> {
    let mut trials = argument_recovery::trials();
    trials.extend(enum_case::trials());
    trials.push(help_examples::trial());
    trials.extend(protocol::trials());
    trials.extend(article_abstract::trials());
    trials.extend(article_lean::trials());
    trials.extend(article_pools::trials());
    trials.extend(configuration::trials());
    trials.extend(cli_errors::trials());
    trials.extend(bundle_wait::trials());
    trials.extend(bundle_refresh::trials());
    trials.extend(bundle_sync::trials());
    trials.extend(hgnc_sync::live_trials());
    trials.extend(source_pacing::trials());
    trials.extend(recurrence::trials());
    trials.extend(replay::trials());
    trials.extend(output_stream::trials());
    trials.extend(research::trials());
    trials.extend(trial_gene::trials());
    trials.extend(trial_continuation::trials());
    trials.extend(cache_contention::trials());
    trials.extend(cache_admission::trials());
    trials.extend(corporate::trials());
    trials.extend(drug_identity::trials());
    trials.push(drug_names::trial());
    trials.extend(source_queries::trials());
    trials.extend(article_hyphen::trials());
    trials.extend(key_registration::trials());
    trials.extend(pdf::trials());
    trials.push(skill::trial());
    trials.push(biodata_schemas::trial());
    transport_trials(&mut trials);
    trials.extend(alphagenome_tls::trials());
    trials.extend(housekeeping::trials());
    trials.extend(clinpgx::trials());
    trials.extend(variant_hotspots::trials());
    trials.extend(source_status::trials());
    trials.extend(vaers::trials());
    trials.extend(trial_get::trials());
    trials.extend(trial_results::trials());
    trials.extend(trial_sites::trials());
    trials.extend(retained_source_trials());
    trials.extend(cache_errors::trials());
    trials.extend(variant_assertion_wire::trials());
    trials.extend(evidence::trials());
    trials.extend(variant::trials());
    trials.extend(variant_population::trials());
    trials.extend(oncokb_context::trials());
    trials.extend(variant_assertions::trials());
    trials.extend(pathway_sections::trials());
    trials.extend(oncokb::trials());
    trials.extend(gene_names::trials());
    trials.extend(drug_label::trials());
    trials.extend(study_catalog::trials());
    trials.extend(pathway_commands::trials());
    trials.extend(gwas_search::trials());
    trials.extend(diagnostic_who::trials());
    trials.extend(help_contract::trials());
    trials.extend(wikipathways::trials());
    trials.extend(word_next::trials());
    trials.extend(variant_civic::trials());
    trials.extend(protein_domains::trials());
    trials.extend(faers_get::trials());
    trials.extend(faers_search::trials());
    trials.extend(cpic::trials());
    trials.extend(maude::trials());
    trials.extend(disease_monarch::trials());
    trials.extend(normalization::trials());
    trials.extend(gwas_get::trials());
    trials.extend(phenotype::trials());
    trials.extend(drug_next::trials());
    trials.extend(drug_approvals::trials());
    trials.extend(nci::trials());
    trials.extend(drug_civic::trials());
    trials.extend(std::iter::once(citation_values::trial()).chain(fields_sweep::trials()));
    trials.extend(transcript_trials());
    trials
}

fn transport_trials(trials: &mut Vec<Trial>) {
    trials.extend(credential_containment::trials());
    trials.extend(http::trials());
    trials.extend(remote_tools::trials());
    trials.extend(mcp_boundaries::trials());
    trials.extend(mcp_hosted::trials());
    trials.extend(request_keys::trials());
    trials.extend(declared_use::trials());
    trials.extend(hosted_pacing::trials());
    trials.extend(hosted_deadline::trials());
    trials.extend(licensed_cache::trials());
}

fn retained_source_trials() -> Vec<Trial> {
    let mut trials = snapshot_errors::trials();
    trials.extend(trial_binding::trials());
    trials.extend(author_pools::trials());
    trials.extend(faers_names::trials());
    trials.extend(drug_name_load::trials());
    trials.extend(protein_sections::trials());
    trials.push(protein_commands::refused_pool_trial());
    trials.extend(orphadata_sync::trials());
    trials.extend(revision_continuity::trials());
    trials.extend(disease_next::trials());
    trials.extend(diagnostic_cdx::trials());
    trials.extend(first_read::trials());
    trials.extend(fda_signals_fallback::trials());
    trials.extend(source_text::trials());
    trials.extend(offset_walks::trials());
    trials
}

fn transcript_trials() -> Vec<Trial> {
    let mut trials = call_queue::trials();
    trials.extend(hosted_cancel::trials());
    trials.extend(pdf_child::trials());
    trials.extend([
        transcript_trial(pool_contract::ARTICLE_SAVES.0, || {
            article_save::check().map_err(Into::into)
        }),
        transcript_trial("mcp-parity/ping-passes-held-provider-call", || {
            held_proxy::check().map_err(Into::into)
        }),
    ]);
    trials
}

fn load_floors(case: &mut Case, path: &Path) -> Result<(), String> {
    for step in &mut case.steps {
        for expected in step.expect.values_mut().filter_map(Value::as_object_mut) {
            for (key, value) in expected.iter_mut() {
                if !matches!(key.as_str(), "includes_all_of" | "equals_file") {
                    continue;
                }
                let Some(file) = value.as_str() else {
                    continue;
                };
                if !Path::new(file)
                    .components()
                    .all(|p| matches!(p, std::path::Component::Normal(_)))
                {
                    return Err("floor must be beside its case".into());
                }
                let floor = path.parent().ok_or("case has no parent")?.join(file);
                *value = serde_json::from_slice(&fs::read(floor).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}
fn continuation<'a>(previous: &'a Value, kind: &str) -> Result<&'a Value, String> {
    previous
        .get("next")
        .and_then(Value::as_array)
        .ok_or("follow action absent")?
        .iter()
        .find(|step| step.get("kind").and_then(Value::as_str) == Some(kind))
        .ok_or_else(|| "follow action absent".into())
}
fn action(previous: &Value, kind: &str) -> Result<Vec<String>, String> {
    let action = continuation(previous, kind)?;
    action
        .get("args")
        .and_then(Value::as_array)
        .ok_or("follow requires typed arguments")?
        .iter()
        .map(|a| {
            a.as_str()
                .map(str::to_owned)
                .ok_or_else(|| "follow requires typed arguments".into())
        })
        .collect()
}
mod variant_assertion_wire;
mod variant_assertions;

mod gwas_budgets;
mod gwas_get;
mod gwas_search;

mod reply_readback;

tool_only! {
    pub(super) fn tool_trials() -> Result<Vec<Trial>, String> {
        let registry = schema::Registry::embedded()?;
        let mut trials = proof::trials();
        trials.push(proof_requirements::trial());
        trials.push(reply_comparison::trial());
        trials.extend(hgnc_sync::trials());
        trials.extend(schema_proof::trials(registry));
        trials.extend(source_terms::trials());
        Ok(trials)
    }
}

use biomcp_test_support::capture as capture_support;
use biomcp_test_support::fixtures as fixture_paths;
use biomcp_test_support::hash as stable_hash;

use biomcp_test_support::recordings as recording_support;

/// A full server keeps the hosted code and leading text, names its limit and the
/// wait this call had, and says in whole seconds when to retry.
fn capacity_refusal(reply: &serde_json::Value, limit: usize) -> bool {
    let retry = reply
        .pointer("/error/data/retry_after_seconds")
        .and_then(serde_json::Value::as_u64)
        .filter(|seconds| *seconds > 0);
    reply
        .pointer("/error/message")
        .and_then(serde_json::Value::as_str)
        .zip(retry)
        .is_some_and(|(message, retry)| {
            message.starts_with("Tool capacity exceeded")
                && message.contains(&format!("at most {limit} tool calls at once"))
                && message.contains(" seconds for a turn")
                && message.contains(&format!("Retry this call after {retry} seconds"))
        })
}
