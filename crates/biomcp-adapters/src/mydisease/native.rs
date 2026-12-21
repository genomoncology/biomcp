//! Native annotation facts before response-specific paging.
use biodata::{Curie, Text};

/// One exact received annotation with independently attributed component facts.
#[derive(Debug)]
pub(super) struct Record {
    /// Rejected top-level metadata, which only a live read reports.
    #[cfg(feature = "fetch")]
    pub problems: Vec<biomcp_types::Problem>,
    /// Native top-level identifier, checked against the request or its own alias.
    pub returned_id: Curie,
    /// Native record revision, independent of ontology release.
    pub version: Option<u64>,
    /// Present, admitted components; no component is fetched separately.
    pub components: Box<[Component]>,
}
/// A single component with its own native identity and complete annotation.
#[derive(Debug)]
pub(super) struct Component {
    /// Declared component name used by the shared terms registry.
    #[cfg(feature = "fetch")]
    pub name: &'static str,
    /// Native component identity, distinct from the aggregate identity.
    pub id: Curie,
    /// Native primary display label when present and valid.
    pub label: Option<Text>,
    /// Complete optional source definition, without borrowing another component's text.
    pub definition: Option<Text>,
    /// Native synonym scope and text, preserving component-local multiplicity.
    #[cfg(feature = "fetch")]
    pub synonyms: Box<[Value]>,
    /// Native namespace field and original code, without merging namespaces.
    #[cfg(feature = "fetch")]
    pub xrefs: Box<[Reference]>,
    /// Native direct parents; ancestors and consider are never added.
    #[cfg(feature = "fetch")]
    pub parents: Box<[Curie]>,
    /// Publisher obsolete state, absent when not supplied.
    pub obsolete: Option<bool>,
    /// Publisher alternatives, never parent relations.
    pub consider: Option<Box<[Curie]>>,
    /// Publisher replacements, never selected automatically.
    pub replaced_by: Option<Box<[Curie]>>,
    /// Rejected optional provider values, attributed to this component.
    #[cfg(feature = "fetch")]
    pub problems: Vec<biomcp_types::Problem>,
}
pub(super) fn component(name: &'static str, raw: super::raw::Component) -> Component {
    let root = if name == "doid" {
        "disease_ontology"
    } else {
        name
    };
    let mut problems = crate::mapped::Problems {
        source: biomcp_types::Source::MyDisease,
        record: crate::mapped::record(&raw.id),
        list: Vec::new(),
    };
    let definition = problems.optional(
        &format!(
            "{root}.{}",
            if name == "doid" { "def" } else { "definition" }
        ),
        raw.definition.map(|v| v.value().map(Into::into).ok_or(())),
    );
    #[cfg(feature = "fetch")]
    let synonyms = values(
        raw.synonym,
        &format!(
            "{root}.{}",
            if name == "doid" {
                "synonyms"
            } else {
                "synonym"
            }
        ),
        &mut problems,
    );
    #[cfg(feature = "fetch")]
    let xrefs = references(raw.xrefs, &format!("{root}.xrefs"), &mut problems);
    #[cfg(feature = "fetch")]
    let parents = ids(raw.parents, &format!("{root}.parents"), &mut problems).unwrap_or_default();
    let consider = ids(raw.consider, &format!("{root}.consider"), &mut problems);
    let replaced_by = ids(
        raw.replaced_by,
        &format!("{root}.replaced_by"),
        &mut problems,
    );
    Component {
        #[cfg(feature = "fetch")]
        name,
        id: raw.id,
        label: problems.optional(
            &format!("{root}.{}", if name == "doid" { "name" } else { "label" }),
            raw.label.map(|v| v.value().map(Into::into).ok_or(())),
        ),
        definition,
        #[cfg(feature = "fetch")]
        synonyms,
        #[cfg(feature = "fetch")]
        xrefs,
        #[cfg(feature = "fetch")]
        parents,
        obsolete: problems.field(&format!("{root}.is_obsolete"), raw.is_obsolete),
        consider,
        replaced_by,
        #[cfg(feature = "fetch")]
        problems: problems.list,
    }
}
fn ids(
    values: Option<crate::raw::Field<crate::raw::OneOrMany<crate::raw::Field<Curie>>>>,
    field: &str,
    problems: &mut crate::mapped::Problems,
) -> Option<Box<[Curie]>> {
    values
        .and_then(|values| problems.required(field, values.value()))
        .map(|values| {
            values
                .values()
                .into_iter()
                .filter_map(|v| problems.optional(field, Some(v.value().ok_or(()))))
                .collect()
        })
}
fetch! {
/// One original component synonym value.
#[derive(Debug)]
pub(super) struct Value {
    /// Native synonym scope spelling.
    pub field: String,
    /// Complete source synonym text.
    pub value: Text,
}
/// One native reference whose code bytes have not passed through display text.
#[derive(Debug)]
pub(super) struct Reference {
    /// Original namespace field.
    pub field: String,
    /// Exact source code, checked by the reference mapper.
    pub value: String,
}
fn values(
    fields: Option<
        crate::raw::Field<
            std::collections::BTreeMap<
                String,
                crate::raw::OneOrMany<crate::raw::Field<crate::native_text::NativeText>>,
            >,
        >,
    >,
    root: &str,
    problems: &mut crate::mapped::Problems,
) -> Box<[Value]> {
    let mut result = Vec::new();
    for (field, values) in fields
        .and_then(|fields| problems.required(root, fields.value()))
        .unwrap_or_default()
    {
        for value in values.values() {
            if let Some(value) =
                problems.optional(&format!("{root}.{field}"), Some(value.value().ok_or(())))
            {
                result.push(Value {
                    field: field.clone(),
                    value: value.into(),
                });
            }
        }
    }
    result.into()
}

fn references(
    fields: Option<
        crate::raw::Field<
            std::collections::BTreeMap<String, crate::raw::OneOrMany<crate::raw::Field<String>>>,
        >,
    >,
    root: &str,
    problems: &mut crate::mapped::Problems,
) -> Box<[Reference]> {
    let mut result = Vec::new();
    for (field, values) in fields
        .and_then(|fields| problems.required(root, fields.value()))
        .unwrap_or_default()
    {
        for value in values.values() {
            if let Some(value) =
                problems.optional(&format!("{root}.{field}"), Some(value.value().ok_or(())))
            {
                result.push(Reference {
                    field: field.clone(),
                    value,
                });
            }
        }
    }
    result.into()
}
}
