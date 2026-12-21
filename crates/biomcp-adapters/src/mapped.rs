#[cfg(feature = "fetch")]
pub(crate) use crate::bundle_mapping::{bundle_problems, bundle_sync};
use crate::{native_text::NativeText, raw::Field};
use biomcp_types::Problem;

mod declined;
mod fields;
pub(crate) use declined::declined;
#[cfg(feature = "fetch")]
pub(crate) use declined::page_problems;
pub(crate) use fields::{field_code_text, field_text};
pub(crate) use fields::{optional_pmids, optional_text, optional_texts};
pub(crate) mod refusal_serde;
mod refusals;
pub use refusals::Refusal;

/// A source value with rejected fields retained as problems.
#[derive(Debug)]
pub struct Mapped<T> {
    /// Accepted mapped value.
    pub value: T,
    /// Fields that could not be accepted.
    pub problems: Vec<Problem>,
    /// Actual record refusals, independent of optional-field problems.
    pub refusals: Refusal,
}

/// Construct a rejected-field disclosure in one place for every adapter.
pub(crate) fn problem(
    source: biomcp_types::Source,
    record: Option<biodata::Text>,
    field: &str,
) -> Problem {
    Problem {
        source,
        record,
        field: field.into(),
        code: biomcp_types::ProblemCode::ValueUnknown,
    }
}

/// Report each rejected field once per source record.
pub(crate) fn push_problem(
    problems: &mut Vec<Problem>,
    source: biomcp_types::Source,
    record: Option<biodata::Text>,
    field: &str,
) {
    let value = problem(source, record, field);
    if !problems.contains(&value) {
        problems.push(value);
    }
}

/// Strict construction for required text such as source identity.
pub(crate) fn text(value: &str) -> Result<biodata::Text, biomcp_decode::BadReply> {
    biodata::Text::new(value).map_err(|_| biomcp_decode::BadReply)
}

/// Pair an unchanged native scalar with its checked authority at the mapping boundary.
pub(crate) fn identifier<T>(
    namespace: &str,
    id: T,
) -> Result<biodata::SourceIdentifier<T>, biomcp_decode::BadReply> {
    Ok(biodata::SourceIdentifier::new(text(namespace)?, id))
}

/// Mapping context for optional fields; absent values produce no problem.
pub(crate) struct Problems {
    pub(crate) source: biomcp_types::Source,
    pub(crate) record: Option<biodata::Text>,
    pub(crate) list: Vec<Problem>,
}
impl Problems {
    pub(crate) fn required<T>(&mut self, field: &str, value: Option<T>) -> Option<T> {
        if value.is_none() {
            push_problem(&mut self.list, self.source, self.record.clone(), field);
        }
        value
    }
    pub(crate) fn optional<T, E>(&mut self, field: &str, value: Option<Result<T, E>>) -> Option<T> {
        self.required(field, value?.ok())
    }
    pub(crate) fn field<T>(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<T>>,
    ) -> Option<T> {
        self.optional(field, value.map(|v| v.value().ok_or(())))
    }
    pub(crate) fn source_field(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<NativeText>>,
    ) -> Option<biodata::Text> {
        self.field(field, value).map(Into::into)
    }
    pub(crate) fn required_source_field(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<NativeText>>,
    ) -> Option<biodata::Text> {
        let value = self.source_field(field, value);
        self.required(field, value)
    }
    pub(crate) fn required_field<T>(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<T>>,
    ) -> Option<T> {
        let value = self.field(field, value);
        self.required(field, value)
    }
    /// Preserve a supplied empty list while rejecting only malformed members.
    pub(crate) fn optional_fields<T>(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<Vec<crate::raw::Field<T>>>>,
    ) -> Option<Vec<T>> {
        Some(
            self.field(field, value)?
                .into_iter()
                .filter_map(|v| self.field(field, Some(v)))
                .collect(),
        )
    }
    pub(crate) fn fields<T>(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<Vec<crate::raw::Field<T>>>>,
    ) -> Box<[T]> {
        self.field(field, value)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|v| self.field(field, Some(v)))
            .collect()
    }
    /// Admit native text through the source boundary with visible control escapes.
    pub(crate) fn native_text(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<Box<str>>>,
    ) -> Option<Box<str>> {
        let value = self.field(field, value)?;
        self.text(field, Some(&value))
            .map(|text| text.as_str().into())
    }
    pub(crate) fn checked_native_text(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<Box<str>>>,
    ) -> Option<Box<str>> {
        let value = self.field(field, value)?;
        self.checked_text(field, Some(&value)).map(|_| value)
    }
    pub(crate) fn required_checked_native_text(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<Box<str>>>,
    ) -> Option<Box<str>> {
        let value = self.checked_native_text(field, value);
        self.required(field, value)
    }
    pub(crate) fn required_native_text(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<Box<str>>>,
    ) -> Option<Box<str>> {
        let value = self.native_text(field, value);
        self.required(field, value)
    }
    pub(crate) fn native_texts(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<Vec<crate::raw::Field<Box<str>>>>>,
    ) -> Box<[Box<str>]> {
        self.field(field, value)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|value| self.native_text(field, Some(value)))
            .collect()
    }
    /// Keep the native spelling of a checked annotation URL without download policy. With or
    /// without the fetch layer, the link passes the one check in `biomcp_decode::link`.
    pub(crate) fn url(
        &mut self,
        field: &str,
        value: Option<crate::raw::Field<biodata::Text>>,
    ) -> Option<biodata::Text> {
        let value = self.field(field, value)?;
        self.optional(field, Some(biomcp_decode::link::check(value.as_str())))?;
        Some(value)
    }
    pub(crate) fn checked_text(
        &mut self,
        field: &str,
        value: Option<&str>,
    ) -> Option<biodata::Text> {
        self.optional(field, value.map(biodata::Text::new))
    }
    pub(crate) fn text(&mut self, field: &str, value: Option<&str>) -> Option<biodata::Text> {
        self.optional(field, value.map(crate::native_text::admit))
    }
}

/// Split a published code into a listed value or, when the list lacks it, the unchanged text;
/// nothing the publisher wrote is dropped.
pub(crate) fn listed<T: std::str::FromStr>(
    code: Option<Box<str>>,
) -> (Option<T>, Option<Box<str>>) {
    match code.as_deref().map(str::parse::<T>) {
        Some(Ok(value)) => (Some(value), None),
        _ => (None, code),
    }
}

/// Preserve a typed source identity as neutral problem provenance.
pub(crate) fn record(value: impl std::fmt::Display) -> Option<biodata::Text> {
    text(&value.to_string()).ok()
}

/// Admit source prose while keeping the strict identity helper separate.
pub(crate) fn source_text(value: &str) -> Result<biodata::Text, biomcp_decode::BadReply> {
    crate::native_text::admit(value).map_err(|_| biomcp_decode::BadReply)
}
