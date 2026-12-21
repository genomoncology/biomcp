//! Read the bounded VAERS XML tree without losing native attributes or text.
use biodata::VaersCell;
use biomcp_decode::BadReply;
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};

#[derive(Default)]
pub(super) struct Node {
    pub(super) name: String,
    pub(super) attrs: VaersCell,
    pub(super) text: String,
    pub(super) children: Vec<Node>,
}
impl Node {
    pub(super) fn child(&self, name: &str) -> Result<&Self, BadReply> {
        let mut found = self.children.iter().filter(|n| n.name == name);
        let result = found.next().ok_or(BadReply)?;
        if found.next().is_some() {
            return Err(BadReply);
        }
        Ok(result)
    }
}
fn element(tag: &BytesStart<'_>) -> Result<Node, BadReply> {
    let mut n = Node {
        name: tag.name().as_ref().to_owned(),
        ..Node::default()
    };
    for attr in tag.attributes() {
        let attr = attr.map_err(|_| BadReply)?;
        let key = attr.key.as_ref().to_owned().into_boxed_str();
        let value = attr
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_err(|_| BadReply)?;
        if n.attrs
            .insert(key, value.into_owned().into_boxed_str())
            .is_some()
        {
            return Err(BadReply);
        }
    }
    Ok(n)
}
pub(super) fn document(xml: &str) -> Result<Node, BadReply> {
    let mut reader = Reader::from_str(xml);
    let mut stack = vec![Node::default()];
    loop {
        match reader.read_event().map_err(|_| BadReply)? {
            Event::Start(tag) => stack.push(element(&tag)?),
            Event::Empty(tag) => stack
                .last_mut()
                .ok_or(BadReply)?
                .children
                .push(element(&tag)?),
            Event::End(_) => {
                let node = stack.pop().ok_or(BadReply)?;
                stack.last_mut().ok_or(BadReply)?.children.push(node);
            }
            Event::Text(text) => stack
                .last_mut()
                .ok_or(BadReply)?
                .text
                .push_str(text.as_ref()),
            Event::CData(text) => stack
                .last_mut()
                .ok_or(BadReply)?
                .text
                .push_str(text.as_ref()),
            Event::GeneralRef(value) => {
                let text = if let Some(ch) = value.resolve_char_ref().map_err(|_| BadReply)? {
                    ch.to_string()
                } else {
                    quick_xml::escape::resolve_predefined_entity(value.as_ref())
                        .ok_or(BadReply)?
                        .to_owned()
                };
                stack.last_mut().ok_or(BadReply)?.text.push_str(&text);
            }
            Event::Eof => break,
            _ => (),
        }
        if stack.len() > 64 {
            return Err(BadReply);
        }
    }
    if stack.len() != 1 {
        return Err(BadReply);
    }
    let mut root = stack.pop().ok_or(BadReply)?;
    if root.children.len() != 1 {
        return Err(BadReply);
    }
    let page = root.children.pop().ok_or(BadReply)?;
    if page.name != "page" {
        return Err(BadReply);
    }
    Ok(page)
}
