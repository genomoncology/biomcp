//! Convert the source abstract fragment to checked JATS input.
use biomcp_decode::BadReply;

// Europe PMC abstractText is an HTML fragment. A comparison such as p<0.001 is
// text, not a tag; escape that literal before the checked XML boundary. Broken
// tags still fail that boundary, and no markup or decoded text is discarded.
pub(super) fn fragment(mut html: &str) -> Result<String, BadReply> {
    let mut xml = String::from("<abstract>");
    while let Some(start) = html.find('<') {
        xml.push_str(&html[..start]);
        html = &html[start..];
        if !html
            .as_bytes()
            .get(1)
            .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, b'/' | b'!' | b'?'))
        {
            xml.push_str("&lt;");
            html = &html[1..];
            continue;
        }
        // Consume a whole markup event, so comparisons in CDATA stay literal
        // and malformed attributes cannot be repaired into accepted markup.
        let mut reader = quick_xml::Reader::from_str(html);
        reader.config_mut().check_end_names = false;
        reader.config_mut().allow_unmatched_ends = true;
        match reader.read_event().map_err(|_| BadReply)? {
            quick_xml::events::Event::Start(tag) | quick_xml::events::Event::Empty(tag) => {
                for attribute in tag.attributes() {
                    if attribute.map_err(|_| BadReply)?.value.contains('<') {
                        return Err(BadReply);
                    }
                }
            }
            _ => {}
        }
        let end = reader.buffer_position() as usize;
        xml.push_str(&html[..end]);
        html = &html[end..];
    }
    xml.push_str(html);
    xml.push_str("</abstract>");
    Ok(xml)
}
