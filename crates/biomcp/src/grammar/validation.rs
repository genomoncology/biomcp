//! Derive accepted values and forms from the command's owning schema.
use biomcp_types::{QueryInvalid, UsageArguments, UsageError};
use serde_json::Value;

pub(super) fn schema(verb: &str, entity: &str) -> Option<Value> {
    let id = super::command_paths()
        .iter()
        .find(|(v, e, _)| *v == verb && *e == entity)?
        .2;
    serde_json::from_str(crate::schema::find(id)?).ok()
}

pub(super) fn checked(
    verb: &str,
    entity: &str,
    value: &Value,
    cause: &QueryInvalid,
) -> Option<UsageArguments> {
    use biomcp_types::ErrorMessage;
    let schema = schema(verb, entity)?;
    let properties = schema.get("properties")?;
    let named: Vec<_> = cause
        .arguments()
        .iter()
        .filter_map(|name| Some((name.as_ref(), properties.get(name.as_ref())?)))
        .collect();
    let &(name, property) = named.first()?;
    let given = |name: &str| value.get(name).is_some_and(|value| !value.is_null());
    let options = || {
        named
            .iter()
            .map(|(name, property)| biodata::Text::new(&identity(name, property)).ok())
            .collect::<Option<Vec<_>>>()
            .map(Into::into)
    };
    // Several named options mean the refusal is about how they go together.
    let (message, valid_values) = if let Some(message) = cause.message() {
        (message, None)
    } else if !given(name) {
        (ErrorMessage::ArgumentMissing, None)
    } else if value.get(name).and_then(Value::as_str) == Some("") {
        (ErrorMessage::ArgumentNoValue, None)
    } else if named.len() > 1 {
        (ErrorMessage::ArgumentCombination, Some(options()?))
    } else {
        (ErrorMessage::ArgumentValue, near(verb, entity, name, value))
    };
    Some(UsageArguments {
        argument: Some(identity(name, property).into()),
        message: Some(message),
        // A refusal that says to drop the option lists nothing to choose for it (1057).
        valid_values: valid_values.or_else(|| {
            (!drops_option(message))
                .then(|| {
                    choices(name, message)
                        .or_else(|| drug_source_sections(verb, entity, name, value))
                        .or_else(|| diagnostic_supplement_values(verb, entity, name))
                        .or_else(|| accepted(&schema, property))
                })
                .flatten()
        }),
        next: vec![help([verb, entity])],
    })
}

/// A refused trial country names the listed labels it most likely means, such as South Korea
/// and North Korea for Korea, instead of all of them (1430).
fn near(verb: &str, entity: &str, name: &str, value: &Value) -> Option<Box<[biodata::Text]>> {
    if (verb, entity, name) != ("search", "trial", "country") {
        return None;
    }
    let mut labels: Vec<&str> = Vec::new();
    for given in value
        .get(name)?
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
    {
        for label in biomcp_types::country_near(given) {
            if !labels.contains(&label) {
                labels.push(label);
            }
        }
    }
    let labels: Option<Vec<_>> = labels.iter().map(|l| biodata::Text::new(l).ok()).collect();
    labels.filter(|labels| !labels.is_empty()).map(Into::into)
}

pub(super) fn unknown_option_message(path: &[&str], spelling: &str) -> biomcp_types::ErrorMessage {
    use biomcp_types::ErrorMessage;
    match (path, spelling) {
        (["search", "variant"], "--hgvs") => ErrorMessage::ArgumentHgvsSearch,
        _ => ErrorMessage::ArgumentUnknown,
    }
}

/// Fixed messages saying the command takes no such option here, or not without another, so
/// the fix is to drop it or add what it needs, and there is no value to choose.
fn drops_option(message: biomcp_types::ErrorMessage) -> bool {
    use biomcp_types::ErrorMessage::{
        DeviceRecallClassificationProductCode, DrugLabelFindPaging, DrugMarketsSource,
        LabelHistoryOffset, PhenotypeSetOffset,
    };
    matches!(
        message,
        DrugMarketsSource
            | PhenotypeSetOffset
            | DeviceRecallClassificationProductCode
            | LabelHistoryOffset
            | DrugLabelFindPaging
    )
}

/// How a caller writes an argument: a positional by its name, an option as its flag.
fn identity(name: &str, property: &Value) -> String {
    if property.get("x-positional").is_some() {
        name.into()
    } else {
        format!("--{}", name.replace('_', "-"))
    }
}

/// Name the real choices of an argument whose shared schema lists more, or only a type
/// description: the markets' sources, the sections label-history reads, or label headings.
fn choices(name: &str, message: biomcp_types::ErrorMessage) -> Option<Box<[biodata::Text]>> {
    use biomcp_types::ErrorMessage::{
        DrugHistoryNeedsSection, DrugHistoryNeedsSectionAndLimit, DrugMarketsSourceUnknown,
        DrugSectionLimitFifty, DrugsfdaSearchSelectors, LabelHistoryOffsetIncomplete,
        LabelHistoryOffsetSection, LabelHistorySectionUnknown, VariantReviewStatusSource,
    };
    let values: Vec<&str> = match (name, message) {
        ("offset", biomcp_types::ErrorMessage::ArticleTextPaging) => vec!["--find", "--variant"],
        ("source", VariantReviewStatusSource) => {
            vec![biomcp_types::VariantSearchSource::Clinvar.as_str()]
        }
        (_, DrugsfdaSearchSelectors) => {
            vec!["query", "--applicant", "--approved-from", "--approved-to"]
        }
        (_, DrugMarketsSourceUnknown) => biomcp_types::DrugMarketsGet::SOURCES
            .map(biomcp_types::DrugSource::as_str)
            .into(),
        ("section_limit", DrugSectionLimitFifty) => vec!["integer >= 1 <= 50"],
        (
            _,
            LabelHistorySectionUnknown
            | LabelHistoryOffsetSection
            | LabelHistoryOffsetIncomplete
            | DrugHistoryNeedsSection
            | DrugHistoryNeedsSectionAndLimit,
        ) => biomcp_types::LabelHistorySection::ALL
            .iter()
            .map(|&section| section.into())
            .collect(),
        ("label_section", _) => biomcp_types::OPENFDA_LABEL_HEADINGS.into(),
        _ => return None,
    };
    values
        .iter()
        .map(|value| biodata::Text::new(value).ok())
        .collect::<Option<Vec<_>>>()
        .map(Into::into)
}

/// Scope refused `get drug` section choices to `drugsfda`'s supported sections when
/// `--source drugsfda` is set (so unsupported sections such as `markets` are never listed).
pub(super) fn drug_source_sections(
    verb: &str,
    entity: &str,
    name: &str,
    value: &Value,
) -> Option<Box<[biodata::Text]>> {
    if (verb, entity, name) != ("get", "drug", "section") {
        return None;
    }
    let source = value.get("source").and_then(Value::as_str)?;
    drug_source_sections_for(source)
}

/// Explain the native PMA supplement form and the command that lists a PMA's supplements (1576).
pub(super) fn diagnostic_supplement_values(
    verb: &str,
    entity: &str,
    name: &str,
) -> Option<Box<[biodata::Text]>> {
    if (verb, entity, name) != ("get", "diagnostic", "supplement") {
        return None;
    }
    Some(
        vec![
            biodata::Text::new(
                "S001..S999; list supplements with: get diagnostic <ID> supplements --source fda-pma",
            )
            .ok()?,
        ]
        .into(),
    )
}

/// Supported sections for a named `get drug --source` when scoped (`drugsfda`).
pub(super) fn drug_source_sections_for(source: &str) -> Option<Box<[biodata::Text]>> {
    let source = source.parse::<biomcp_types::DrugSource>().ok()?;
    if source != biomcp_types::DrugSource::Drugsfda {
        return None;
    }
    let values = source
        .sections()
        .iter()
        .map(|section| biodata::Text::new(<&str>::from(*section)).ok())
        .collect::<Option<Vec<_>>>()?;
    (!values.is_empty()).then(|| values.into())
}

/// The help call for a command path; a path already under help is not prefixed twice.
pub(super) fn help<'a>(path: impl IntoIterator<Item = &'a str>) -> biomcp_types::Step {
    let mut path = path.into_iter().peekable();
    path.next_if_eq(&"help");
    biomcp_types::Step {
        kind: biomcp_types::StepKind::Configure,
        args: std::iter::once("help")
            .chain(path)
            .map(Box::from)
            .collect::<Vec<_>>()
            .into(),
        options: Default::default(),
    }
}

pub(super) fn resolve<'a>(schema: &'a Value, property: &'a Value) -> &'a Value {
    if let Some(reference) = property.get("$ref").and_then(Value::as_str) {
        return schema
            .pointer(reference.trim_start_matches('#'))
            .unwrap_or(property);
    }
    if let Some(choices) = property.get("anyOf").and_then(Value::as_array)
        && let Some(choice) = choices
            .iter()
            .find(|choice| choice.get("type").and_then(Value::as_str) != Some("null"))
    {
        return resolve(schema, choice);
    }
    if let Some(items) = property.get("items") {
        return resolve(schema, items);
    }
    property
}

pub(super) fn accepted(schema: &Value, property: &Value) -> Option<Box<[biodata::Text]>> {
    let value = resolve(schema, property);
    let forms = if let Some(values) = value.get("enum").and_then(Value::as_array) {
        values
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    } else if super::property_type(value) == Some("integer") {
        let mut form = String::from("integer");
        for (key, operator) in [("minimum", ">="), ("maximum", "<=")] {
            if let Some(bound) = value.get(key) {
                form.push_str(&format!(" {operator} {bound}"));
            }
        }
        vec![form]
    } else if plain_text(property) {
        // The shared text type's description says nothing about this option; its own does.
        let own = property.get("description").and_then(Value::as_str);
        let mut form = own
            .and_then(|text| text.lines().next())
            .unwrap_or("text")
            .trim()
            .to_owned();
        if property.get("x-comma-separated").is_some() {
            form.push_str(" Separate several with commas.");
        }
        vec![form]
    } else {
        let description = described(property, value)?;
        let mut form = description.split_whitespace().collect::<Vec<_>>().join(" ");
        for (key, label) in [
            ("minimum", "Minimum"),
            ("maximum", "Maximum"),
            ("minLength", "Minimum length"),
            ("maxLength", "Maximum length"),
        ] {
            if let Some(bound) = value.get(key) {
                form.push_str(&format!(" {label}: {bound}."));
            }
        }
        vec![form]
    };
    forms
        .into_iter()
        .map(|form| biodata::Text::new(&form).ok())
        .collect::<Option<Vec<_>>>()
        .map(Into::into)
}

/// Shared types whose own description names the forms a caller may write, used by options whose
/// text names only their role, such as "Exact source protein sequence identity." (1501).
const TYPE_TEXT_WINS: [&str; 12] = [
    "AuthorId",
    "CodingChange",
    "ComplexPortalId",
    "Curie",
    "HpId",
    "PartialDate",
    "Pmid",
    "ProteinQuery",
    "RecurrenceInput",
    "SheetRows",
    "UniProtIsoform",
    "VariantLookupInput",
];

/// The text a refused value names: the option's own first line when it has one, since a command
/// can take fewer forms than its shared type (article text takes no DOI), else the type's (1501).
fn described<'a>(property: &'a Value, value: &'a Value) -> Option<&'a str> {
    let typed = value.get("description").and_then(Value::as_str);
    let full = property.get("description").and_then(Value::as_str);
    if std::ptr::eq(property, value) || typed.is_none() {
        return typed.or(full).or_else(|| super::property_type(value));
    }
    let own = full
        .and_then(|text| text.lines().next())
        .map(str::trim)
        .filter(|text| !text.is_empty());
    let type_wins = reference(property)
        .and_then(|name| name.strip_prefix("#/$defs/"))
        .is_some_and(|name| TYPE_TEXT_WINS.contains(&name));
    let text = if type_wins {
        typed.or(own)
    } else {
        own.or(typed)
    };
    text.or_else(|| super::property_type(value))
}

/// The shared type a property names, directly, nullable or as list items.
fn reference(property: &Value) -> Option<&str> {
    property
        .get("$ref")
        .and_then(Value::as_str)
        .or_else(|| {
            property
                .get("anyOf")?
                .as_array()?
                .iter()
                .find_map(reference)
        })
        .or_else(|| property.get("items").and_then(reference))
}

/// Whether a property is the shared bounded text type, directly, nullable or as list items.
fn plain_text(property: &Value) -> bool {
    property.get("$ref").and_then(Value::as_str) == Some("#/$defs/Text")
        || property
            .get("anyOf")
            .and_then(Value::as_array)
            .is_some_and(|choices| choices.iter().any(plain_text))
        || property.get("items").is_some_and(plain_text)
}

/// Carry checked constructor guidance without reading caller arguments again.
pub(super) fn checked_invalid(
    via: biomcp_types::Rewrite,
    verb: &str,
    entity: &str,
    value: &Value,
    cause: &QueryInvalid,
) -> super::ParseInvalid {
    let usage = checked(verb, entity, value, cause)
        .map(|mut arguments| {
            let names: Vec<_> = cause.arguments().iter().map(AsRef::as_ref).collect();
            let corrected =
                super::recovery::fixed(via, (verb, entity), value, cause).or_else(|| {
                    schema(verb, entity).and_then(|schema| {
                        super::recovery::corrected(
                            via,
                            (verb, entity),
                            &schema,
                            value,
                            &names,
                            false,
                        )
                        .map(|(step, _)| step)
                    })
                });
            super::recovery::next(&mut arguments, corrected);
            if let Some(needs) = super::recovery::needs((verb, entity), &arguments.next) {
                arguments.message = Some(needs);
            }
            arguments
        })
        .map(UsageError::Arguments)
        .or_else(|| cause.message().map(UsageError::message));
    super::ParseInvalid {
        argument: None,
        usage,
        // A rejected value may still be an explicitly retired spelling.
        prefer_argument_error: false,
        dropped: false,
    }
}
