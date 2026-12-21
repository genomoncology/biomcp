//! Evidence that a command failed after its source reads succeeded.
use biomcp_types::{
    ArticlePdfResult, CellLineCard, DrugCard, Problem, ProblemCode, ProteinComplexMembers,
    ProteinFeatures, Reason, ResponseBody, Section, Source, SourceNotice, SourceOutcome,
    VariantAssertions, VariantCard, VariantInput, VariantPopulationResult,
};
use serde::Deserialize;
use serde_json::Value;

pub(super) fn explains_failure(reply: &Value) -> bool {
    let result = reply.get("result");
    let schema = reply.get("schema").and_then(Value::as_str);
    match (schema, result) {
        (Some(ArticlePdfResult::SCHEMA), Some(result)) => {
            // The metadata lookup may return a URL whose file could not be saved.
            matches!(
                ArticlePdfResult::deserialize(result),
                Ok(ArticlePdfResult {
                    file: Section::Unavailable {
                        source: Source::SemanticScholar,
                        reason: Reason::NotPdf | Reason::BadReply
                    },
                })
            )
        }
        (Some(VariantPopulationResult::SCHEMA), Some(result)) => {
            matches!(
                VariantPopulationResult::deserialize(result),
                Ok(VariantPopulationResult {
                    population: Section::Unavailable {
                        source: Source::Gnomad,
                        reason: Reason::NoJoinId
                    },
                    ..
                })
            )
        }
        (Some(DrugCard::SCHEMA), None) => {
            super::source(reply.pointer("/query/source")) == Some(Source::Mychem)
                && uncovered_window(reply, Source::Mychem)
        }
        (Some(CellLineCard::SCHEMA), None) => uncovered_window(reply, Source::Cellosaurus),
        (Some(VariantCard::SCHEMA), None) => unavailable_archive_version(reply),
        (Some(VariantAssertions::SCHEMA), None) => missing_assertion_identity(reply),
        (Some(ProteinFeatures::SCHEMA), None) => {
            reply
                .pointer("/query/position")
                .and_then(Value::as_u64)
                .is_some()
                && reply
                    .pointer("/query/accession")
                    .and_then(Value::as_str)
                    .is_some_and(|accession| {
                        value_problem(reply, Source::UniProt, "position", Some(accession))
                    })
        }
        (Some(ProteinComplexMembers::SCHEMA), None) => non_member(reply),
        _ => false,
    }
}

fn uncovered_window(reply: &Value, source: Source) -> bool {
    super::source_rows(reply).iter().any(|row| {
        super::source(row.get("source")) == Some(source)
            && row
                .get("retrieved_count")
                .and_then(Value::as_u64)
                .zip(row.get("count").and_then(Value::as_u64))
                .is_some_and(|(read, total)| read < total)
    })
}

fn unavailable_archive_version(reply: &Value) -> bool {
    let version = reply
        .pointer("/query/input")
        .and_then(Value::as_str)
        .and_then(|input| input.parse::<VariantInput>().ok())
        .and_then(|input| input.versioned_vcv());
    let Some(version) = version else { return false };
    let refusal = format!("ClinVar did not serve {version}.");
    super::source_rows(reply)
        .iter()
        .filter_map(|row| SourceOutcome::deserialize(row).ok())
        .any(|row| {
            row.source == Source::ClinVar
                && row.notices.iter().any(|notice| {
                    matches!(notice,
            SourceNotice::RequestGuidance { message, .. } if message.starts_with(&refusal))
                })
        })
}

fn missing_assertion_identity(reply: &Value) -> bool {
    // `variant::identity::missing` supplies the input-form problem. The conversion step
    // must target the same input, so unrelated identity diagnostics cannot cover the failure.
    super::source(reply.pointer("/query/source")) == Some(Source::Erepo)
        && value_problem(
            reply,
            Source::Erepo,
            "input: requires one CAid; convert with get variant <ID> and select an exact candidate",
            None,
        )
        && reply
            .pointer("/query/input")
            .and_then(Value::as_str)
            .is_some_and(|input| {
                reply
                    .get("next")
                    .and_then(Value::as_array)
                    .is_some_and(|steps| {
                        steps.iter().any(|step| {
                            step.get("kind").and_then(Value::as_str) == Some("configure")
                                && step
                                    .get("args")
                                    .and_then(Value::as_array)
                                    .is_some_and(|args| {
                                        args.iter().take(3).map(Value::as_str).eq([
                                            Some("get"),
                                            Some("variant"),
                                            Some(input),
                                        ])
                                    })
                        })
                    })
            })
}

fn non_member(reply: &Value) -> bool {
    let selected = reply
        .pointer("/query/accession")
        .and_then(Value::as_str)
        .zip(reply.pointer("/query/complex").and_then(Value::as_str));
    selected.is_some_and(|(accession, complex)| {
        value_problem(
            reply,
            Source::ComplexPortal,
            &format!("participants.anchor.{accession}"),
            Some(complex),
        )
    })
}

pub(super) fn value_problem(
    reply: &Value,
    source: Source,
    field: &str,
    record: Option<&str>,
) -> bool {
    reply
        .get("problems")
        .and_then(Value::as_array)
        .is_some_and(|problems| {
            problems
                .iter()
                .filter_map(|problem| Problem::deserialize(problem).ok())
                .any(|problem| {
                    problem.source == source
                        && problem.code == ProblemCode::ValueUnknown
                        && problem.field.as_ref() == field
                        && problem.record.as_ref().map(|text| text.as_str()) == record
                })
        })
}
