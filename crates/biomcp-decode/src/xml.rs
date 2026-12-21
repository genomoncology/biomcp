//! Bounded UTF-8 XML documents and ordered inline text.
use crate::BadReply;
use quick_xml::{Reader, events::Event};

/// One bound protects ignored XML subtrees as well as serde's recursive visitors.
pub const NESTING: usize = 64;

/// Decode one checked XML document without exposing parser messages to the caller.
pub fn decode<T: serde::de::DeserializeOwned>(xml: &str) -> Result<T, BadReply> {
    let mut de = quick_xml::de::Deserializer::from_str(xml);
    de.recursion_limit(NESTING);
    T::deserialize(&mut de).map_err(|_| BadReply)
}

/// Admit a whole XML reply body: UTF-8 text, a leading byte-order mark dropped, and one
/// checked document. Live reads and saved-reply conversions share this step.
pub fn document(body: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(body).ok()?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    validate(text)?;
    Some(text)
}

/// Check that text is one well-formed, bounded UTF-8 XML document whose references never
/// resolve a DTD entity.
pub fn validate(text: &str) -> Option<()> {
    let mut reader = Reader::from_str(text);
    reader.config_mut().enable_all_checks(true);
    let mut depth = 0;
    let mut roots = 0;
    let mut declaration = false;
    let mut doctype = false;
    loop {
        let event = reader.read_event().ok()?;
        let empty = matches!(event, Event::Empty(_));
        match event {
            Event::Start(tag) | Event::Empty(tag) => {
                // Empty events consume one level too, but do not retain it.
                if depth == 0 {
                    roots += 1;
                }
                if roots > 1 || depth >= NESTING {
                    return None;
                }
                for attribute in tag.attributes() {
                    attribute
                        .ok()?
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .ok()?;
                }
                if !empty {
                    depth += 1;
                }
            }
            Event::End(_) => {
                depth = depth.checked_sub(1)?;
            }
            Event::Eof => return (roots == 1 && depth == 0).then_some(()),
            Event::Decl(decl) => {
                if declaration
                    || roots != 0
                    || doctype
                    || reader.buffer_position() as usize != decl.len() + 4
                {
                    return None;
                }
                declaration = true;
                validate_declaration(&decl)?;
            }
            Event::DocType(_) => {
                if roots != 0 || doctype {
                    return None;
                }
                doctype = true;
            }
            Event::Text(value)
                if depth == 0
                    && !value
                        .as_ref()
                        .chars()
                        .all(|c| matches!(c, ' ' | '\n' | '\r' | '\t')) =>
            {
                return None;
            }
            Event::GeneralRef(value) => {
                if depth == 0 {
                    return None;
                }
                if value.resolve_char_ref().ok()?.is_none()
                    && !matches!(value.as_ref(), "lt" | "gt" | "amp" | "apos" | "quot")
                {
                    return None;
                }
            }
            Event::CData(_) if depth == 0 => return None,
            _ => {}
        }
    }
}

fn validate_declaration(decl: &quick_xml::events::BytesDecl<'_>) -> Option<()> {
    decl.xml_version().ok()?;
    let attributes = quick_xml::events::BytesStart::from_content(decl.as_ref(), 3);
    let mut previous = 0;
    for attribute in attributes.attributes() {
        let attribute = attribute.ok()?;
        let order = match attribute.key.as_ref() {
            "version" => 1,
            "encoding" if attribute.value.eq_ignore_ascii_case("utf-8") => 2,
            "standalone" if matches!(attribute.value.as_ref(), "yes" | "no") => 3,
            _ => return None,
        };
        if order <= previous {
            return None;
        }
        previous = order;
    }
    Some(())
}

/// All text within an XML element, with inline markup removed in document order.
#[derive(Debug, Default, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(transparent)]
pub struct MixedText(String);
impl MixedText {
    /// Borrow text without changing whitespace or inserting separators.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Read one complete element, including arbitrary nested inline text.
    /// Attributes and comments contribute no text. DTDs are never resolved.
    pub fn from_xml(element: &str) -> Result<Self, BadReply> {
        let element = element.strip_prefix('\u{feff}').unwrap_or(element);
        validate(element).ok_or(BadReply)?;
        let mut reader = Reader::from_str(element);
        let mut text = String::new();
        let mut depth = 0;
        loop {
            match reader.read_event().map_err(|_| BadReply)? {
                Event::Start(_) => depth += 1,
                Event::End(_) => depth -= 1,
                Event::Text(value) if depth != 0 => text.push_str(value.as_ref()),
                Event::CData(value) => text.push_str(value.as_ref()),
                Event::GeneralRef(value) => {
                    if let Some(ch) = value.resolve_char_ref().map_err(|_| BadReply)? {
                        text.push(ch);
                    } else {
                        text.push_str(
                            quick_xml::escape::resolve_predefined_entity(value.as_ref())
                                .ok_or(BadReply)?,
                        );
                    }
                }
                Event::Eof => return Ok(Self(text)),
                _ => {}
            }
        }
    }
}
