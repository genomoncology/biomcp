//! Fixed refusal prose and the checked messages that name an unknown option or label section.
use super::ErrorMessage;
use serde::{Deserialize, Serialize};

const PREFIX: &str = "Unknown option ";
const SUFFIX: &str = ". Use an option listed in valid_values or follow the suggested call.";
const EMPTY: &str = "\"\"";
const SECTION_PREFIX: &str = "Unknown label section: ";
/// A European label is refused in these words, since BioMCP may know the name from US labels.
const EUROPEAN_PREFIX: &str = "Not a section name European labels use: ";
const SECTION_SUFFIX: &str = ". The call in next lists the sections this label has.";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub(super) enum WireMessage {
    Fixed(ErrorMessage),
    NamedOption(NamedOption),
    LabelSection(LabelSection),
}

impl From<ErrorMessage> for WireMessage {
    fn from(message: ErrorMessage) -> Self {
        Self::Fixed(message)
    }
}

impl WireMessage {
    pub(super) fn for_argument(message: ErrorMessage, option: Option<&str>) -> Self {
        let Some(option) = option.filter(|_| message == ErrorMessage::ArgumentUnknown) else {
            return message.into();
        };
        let mut text = String::from(PREFIX);
        escape(&mut text, option, option_char);
        if option.is_empty() {
            text.push_str(EMPTY);
        }
        text.push_str(SUFFIX);
        Self::NamedOption(NamedOption(text))
    }

    /// Name the label sections no label of the source uses.
    pub(super) fn label_section(source: crate::Source, names: &str) -> Self {
        let mut text = String::from(if source == crate::Source::Ema {
            EUROPEAN_PREFIX
        } else {
            SECTION_PREFIX
        });
        escape(&mut text, names, section_char);
        text.push_str(SECTION_SUFFIX);
        Self::LabelSection(LabelSection(text))
    }
}

/// Add a rejected word, escaping any character that is not plain in it.
fn escape(text: &mut String, word: &str, plain: fn(char) -> bool) {
    for character in word.chars() {
        if plain(character) {
            text.push(character);
        } else {
            text.extend(character.escape_unicode());
        }
    }
}

fn option_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
}

/// A section name may hold spaces and punctuation, as in `8.1 Pregnancy (women)`.
fn section_char(character: char) -> bool {
    option_char(character) || matches!(character, ' ' | ',' | ':' | '/' | '(' | ')')
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct NamedOption(String);

impl<'de> Deserialize<'de> for NamedOption {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let valid = text
            .strip_prefix(PREFIX)
            .and_then(|text| text.strip_suffix(SUFFIX))
            .is_some_and(|name| name == EMPTY || escaped(name, option_char));
        valid
            .then_some(Self(text))
            .ok_or_else(|| serde::de::Error::custom("invalid unknown-option message"))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(super) struct LabelSection(String);

impl<'de> Deserialize<'de> for LabelSection {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let valid = text
            .strip_prefix(SECTION_PREFIX)
            .or_else(|| text.strip_prefix(EUROPEAN_PREFIX))
            .and_then(|text| text.strip_suffix(SECTION_SUFFIX))
            .is_some_and(|names| escaped(names, section_char));
        valid
            .then_some(Self(text))
            .ok_or_else(|| serde::de::Error::custom("invalid unknown-label-section message"))
    }
}

/// Whether a named word holds only plain characters and escapes.
fn escaped(name: &str, plain: fn(char) -> bool) -> bool {
    let mut parts = name.split(r"\u{");
    !name.is_empty()
        && parts.next().is_some_and(|text| text.chars().all(plain))
        && parts.all(|part| {
            part.split_once('}').is_some_and(|(hex, text)| {
                (1..=6).contains(&hex.len())
                    && hex
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
                    && text.chars().all(plain)
            })
        })
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for WireMessage {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        <ErrorMessage as schemars::JsonSchema>::schema_name()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let mut schema = <ErrorMessage as schemars::JsonSchema>::json_schema(generator);
        let mut pattern = String::from("^(?:");
        if let Some(values) = schema.ensure_object().remove("enum")
            && let Some(values) = values.as_array()
        {
            for literal in values.iter().filter_map(|value| value.as_str()) {
                escape_pattern(&mut pattern, literal);
                pattern.push('|');
            }
        }
        escape_pattern(&mut pattern, PREFIX);
        pattern.push_str(r"(?:(?:[A-Za-z0-9_.-]|\\u\{[0-9a-f]{1,6}\})+|");
        escape_pattern(&mut pattern, EMPTY);
        pattern.push(')');
        escape_pattern(&mut pattern, SUFFIX);
        pattern.push_str("|(?:");
        escape_pattern(&mut pattern, SECTION_PREFIX);
        pattern.push('|');
        escape_pattern(&mut pattern, EUROPEAN_PREFIX);
        pattern.push_str(r")(?:[A-Za-z0-9_.,:/() -]|\\u\{[0-9a-f]{1,6}\})+");
        escape_pattern(&mut pattern, SECTION_SUFFIX);
        pattern.push_str(")$");
        schema.insert("pattern".into(), pattern.into());
        schema.insert(
            "description".into(),
            "Error guidance. An unknown-option message can include the rejected option name, and an unknown-label-section message the rejected section names."
                .into(),
        );
        schema
    }
}

#[cfg(feature = "schema")]
fn escape_pattern(pattern: &mut String, literal: &str) {
    for character in literal.chars() {
        if r"\^$.*+?()[]{}|".contains(character) {
            pattern.push('\\');
        }
        pattern.push(character);
    }
}
