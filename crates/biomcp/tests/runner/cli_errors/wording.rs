//! Every fixed message reads as a sentence in the terminal, and every command it gives runs.
#[path = "../../../src/plain.rs"]
mod plain;
use super::{Check, trial};
use biomcp_types::ErrorMessage;
use libtest_mimic::Trial;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The migration tables, which name every message sent with `usage.retired`.
const TABLES: &[&str] = &[
    include_str!("../../../src/retired.rs"),
    include_str!("../../../src/retired/adverse_event.rs"),
    include_str!("../../../src/retired/author.rs"),
    include_str!("../../../src/retired/cell_line.rs"),
    include_str!("../../../src/retired/diagnostic.rs"),
    include_str!("../../../src/retired/disease.rs"),
    include_str!("../../../src/retired/drug.rs"),
    include_str!("../../../src/retired/pathway.rs"),
    include_str!("../../../src/retired/pgx.rs"),
    include_str!("../../../src/retired/phenotype.rs"),
    include_str!("../../../src/retired/protein.rs"),
    include_str!("../../../src/retired/study.rs"),
];

/// A call each new message leads to, with its open words filled in.
const REPLACEMENTS: &[(ErrorMessage, &str)] = &[
    (ErrorMessage::DrugTargetRemoved, "get protein BRAF chembl"),
    (ErrorMessage::DrugsRemoved, "get protein BRAF chembl"),
    (
        ErrorMessage::DrugFiltersRemoved,
        "search drug imatinib --source chembl",
    ),
    (ErrorMessage::DrugShortageRemoved, "help get drug"),
    (
        ErrorMessage::PgxSelectorRemoved,
        "get pgx recommendations --gene CYP2C19 --source cpic --drug-id RxNorm:32968",
    ),
    (
        ErrorMessage::PgxFrequenciesRemoved,
        "get pgx --gene DPYD --source cpic",
    ),
    (
        ErrorMessage::ProteinSelectorRemoved,
        "search protein kinase",
    ),
    (
        ErrorMessage::ProteinSelectorRemoved,
        "search protein --gene BRAF",
    ),
    (
        ErrorMessage::ProteinUnreviewedRemoved,
        "search protein kinase",
    ),
    (
        ErrorMessage::AdverseVersionRemoved,
        "get adverse-event 10003300",
    ),
    (
        ErrorMessage::DiagnosticManufacturerRemoved,
        "search diagnostic --source who-ivd --manufacturer Abbott",
    ),
    (
        ErrorMessage::DiagnosticWhoTypeRemoved,
        "search diagnostic --source who-ivd --marker HIV",
    ),
    (
        ErrorMessage::DiseaseOpenTargetsRemoved,
        "get disease MONDO:0005105 genes --source monarch",
    ),
    (
        ErrorMessage::DiseasePhenotypeFilterRemoved,
        "search disease --phenotype HP:0001250",
    ),
    (
        ErrorMessage::CellLineDrugResponseRemoved,
        "get cell-line CVCL_2119 chembl",
    ),
    (
        ErrorMessage::CellLineExpressionRemoved,
        "get gene BRAF expression",
    ),
    (
        ErrorMessage::VariantCgiRemoved,
        "get variant rs113488022 civic",
    ),
    (
        ErrorMessage::VariantCspecRemoved,
        "get variant rs113488022 erepo",
    ),
    (
        ErrorMessage::VariantStructureRemoved,
        "get gene BRAF protein",
    ),
];

/// Messages that name an option to use or leave out, not a whole command.
const OPTIONS_ONLY: &[ErrorMessage] = &[
    ErrorMessage::PgxSelectorRemoved,
    ErrorMessage::ProteinUnreviewedRemoved,
    ErrorMessage::AdverseVersionRemoved,
];

pub(super) fn trials() -> Vec<Trial> {
    let mut trials = vec![
        trial("cli-errors/wording-names-no-reply-field", reply_fields),
        trial("cli-errors/wording-says-what-is-gone", gone),
        trial("cli-errors/wording-names-its-commands", named),
    ];
    let commands: BTreeSet<String> = plain::NEEDS
        .iter()
        .map(|(command, _, example)| format!("{command} {example}"))
        .chain(
            REPLACEMENTS
                .iter()
                .map(|(_, command)| (*command).to_owned()),
        )
        .collect();
    trials.extend(commands.into_iter().map(|command| {
        trial(
            format!("cli-errors/suggests-{}", command.replace(' ', "-")),
            move || {
                let args: Vec<_> = command.split(' ').chain(["--offline"]).collect();
                let output = super::plain::run(&args)?;
                // Offline, a call that parses stops at its source instead.
                if output.status.code() == Some(2) {
                    let stderr = String::from_utf8(output.stderr)?;
                    return Err(format!("biomcp {command} is refused: {stderr}").into());
                }
                Ok(())
            },
        )
    }));
    trials
}

/// The message a person sees for this error, as the terminal line and the Markdown view print it.
fn shown(code: &str, message: ErrorMessage, detail: &Value, next: &Value) -> String {
    let mut error = detail.clone();
    if let Some(fields) = error.as_object_mut() {
        fields.insert("code".into(), code.into());
        fields.insert("message".into(), message.as_str().into());
    }
    let mut note = String::new();
    let filled = plain::view(
        &json!({"status":"usage","error":error,"next":next}),
        &mut note,
    );
    let text = filled
        .as_ref()
        .and_then(|reply| reply.pointer("/error/message")?.as_str())
        .unwrap_or(message.as_str());
    note + &plain::sentence(text)
}

fn failed(failures: &[String]) -> Check {
    if failures.is_empty() {
        return Ok(());
    }
    Err(failures.join("\n").into())
}

fn reply_fields() -> Check {
    let mut failures = Vec::new();
    for &message in ErrorMessage::ALL {
        for detail in [
            json!({}),
            json!({"option":"--limit"}),
            json!({"option":"input","valid_values":["One exact ID."]}),
            json!({"option":"--source","valid_values":["cpic","clinpgx"],"unplaced":["year"],"count":9}),
        ] {
            for next in [
                json!([]),
                json!([{"kind":"configure","args":["help","get","gene"]}]),
            ] {
                let text = shown("usage.arguments", message, &detail, &next);
                if ["error.", "valid_values"]
                    .iter()
                    .any(|word| text.contains(word))
                    || text.contains(".. ") && !message.as_str().contains(".. ")
                    || text.contains('\n')
                    || !text.ends_with(['.', '!', '?'])
                {
                    failures.push(format!("{message:?}: {text}"));
                }
            }
        }
    }
    failed(&failures)
}

fn gone() -> Check {
    let named: BTreeSet<&str> = TABLES
        .iter()
        .flat_map(|table| table.split("ErrorMessage::").skip(1))
        .filter_map(|text| text.split(|c: char| !c.is_ascii_alphanumeric()).next())
        .collect();
    let mut checked = 0;
    let mut failures = Vec::new();
    for &message in ErrorMessage::ALL {
        if !named.contains(format!("{message:?}").as_str()) {
            continue;
        }
        checked += 1;
        let text = shown("usage.retired", message, &json!({}), &json!([]));
        let gone = [
            "removed",
            "renamed",
            "retired",
            "dropped",
            "moved",
            "no longer accepts",
        ];
        if !gone.iter().any(|word| text.contains(word))
            || ["not yet supported", "deferred", "unproven"]
                .iter()
                .any(|word| text.contains(word))
        {
            failures.push(format!("{message:?}: {text}"));
        }
    }
    if checked < 100 {
        failures.push(format!("only {checked} retired messages were found"));
    }
    failed(&failures)
}

fn named() -> Check {
    let mut failures = Vec::new();
    for (message, command) in REPLACEMENTS {
        let start: Vec<_> = command.split(' ').take(2).collect();
        if !OPTIONS_ONLY.contains(message) && !message.as_str().contains(&start.join(" ")) {
            failures.push(format!("{command} is not in {message:?}"));
        }
    }
    failed(&failures)
}
