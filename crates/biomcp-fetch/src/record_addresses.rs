//! Match the original byte spans so recording never reformats a provider's reply.
use crate::destination;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::ops::Range;

/// Byte offset of the first public caller address, including in binary sidecars.
pub fn caller_address_offset(bytes: &[u8]) -> Option<usize> {
    if let Ok(text) = std::str::from_utf8(bytes) {
        return addresses(text).next().map(|(span, _)| span.start);
    }
    let mut offset = 0;
    for chunk in bytes.utf8_chunks() {
        if chunk.valid().len() >= 6
            && let Some((span, _)) = addresses(chunk.valid()).next()
        {
            return Some(offset + span.start);
        }
        offset += chunk.valid().len() + chunk.invalid().len();
    }
    None
}

pub(super) fn redact(bytes: Vec<u8>) -> Vec<u8> {
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return bytes;
    };
    let mut output = Vec::new();
    let mut remaining = bytes.as_slice();
    for (span, replacement) in addresses(text) {
        let copied = bytes.len() - remaining.len();
        if span.start >= copied {
            let (prefix, rest) = remaining.split_at(span.start - copied);
            output.extend_from_slice(prefix);
            output.extend_from_slice(replacement.as_bytes());
            remaining = rest.split_at(span.len()).1;
        }
    }
    if output.is_empty() {
        return bytes;
    }
    output.extend_from_slice(remaining);
    output
}

fn addresses(text: &str) -> impl Iterator<Item = (Range<usize>, &'static str)> {
    // Anchor on the first colon of IPv6 or the separator of a caller field.
    text.match_indices(':').filter_map(move |(at, _)| {
        let bytes = text.as_bytes().get(..at)?;
        // Quoted caller names end in Y, P or R, possibly followed by separators or escapes.
        if let [.., last, b'"'] = bytes
            && !matches!(
                last.to_ascii_lowercase(),
                b'y' | b'p' | b'r' | b'-' | b'_' | b'\\'
            )
        {
            return None;
        }
        let (before, rest) = text.split_at(at);
        // Public native IPv6 always starts with a full four-digit group.
        if let Some(start) = at.checked_sub(4)
            && matches!(bytes.get(start), Some(b'2' | b'3'))
            && bytes.get(start..)?.iter().all(u8::is_ascii_hexdigit)
            && boundary(text.get(..start)?)
        {
            let end = rest
                .find(|c: char| !c.is_ascii_hexdigit() && c != ':' && c != '.')
                .unwrap_or(rest.len());
            let token = text.get(start..at + end)?.trim_end_matches('.');
            // Keep a compressed final group, but leave a following prose colon in place.
            let (token, ip) = match token.parse::<Ipv6Addr>() {
                Ok(ip) => (token, ip),
                Err(_) => {
                    let address = token.strip_suffix(':')?;
                    (address, address.parse::<Ipv6Addr>().ok()?)
                }
            };
            if destination::public(ip.into()) {
                return Some((start..start + token.len(), "2001:db8::1"));
            }
        }
        ipv4_field(before, rest.get(1..)?).map(|span| (span, "192.0.2.1"))
    })
}

// Text bodies are JSON strings on disk, including their escaped line breaks.
fn boundary(prefix: &str) -> bool {
    if let Some(name) = prefix.strip_suffix(':') {
        return caller_field(name);
    }
    matches!(prefix.as_bytes(), [.., b'\\', b'n' | b'r' | b't'])
        || !prefix
            .as_bytes()
            .last()
            .is_some_and(u8::is_ascii_alphanumeric)
}

fn caller_field(before: &str) -> bool {
    let name = before.trim_ascii_end().trim_end_matches(['"', '\'', '\\']);
    let field = name
        .rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
        .next()
        .unwrap_or_default();
    let field = if name.strip_suffix(field).is_some_and(|s| s.ends_with('\\')) {
        field.strip_prefix(['n', 'r', 't']).unwrap_or(field)
    } else {
        field
    };
    matches!(
        field.replace(['-', '_'], "").to_ascii_lowercase().as_str(),
        "apikey"
            | "ip"
            | "clientip"
            | "remoteaddr"
            | "xforwardedfor"
            | "xrealip"
            | "cfconnectingip"
    )
}

fn ipv4_field(before: &str, after: &str) -> Option<Range<usize>> {
    let mut value = after.trim_ascii_start();
    // Skip ordinary JSON values before normalizing field names.
    if !value.starts_with('\\')
        && !value
            .as_bytes()
            .first_chunk::<7>()
            .is_some_and(|prefix| prefix.contains(&b'.'))
    {
        return None;
    }
    while let Some(rest) = value.strip_prefix("\\t") {
        value = rest.trim_ascii_start();
    }
    // Each enclosing JSON string adds another layer of backslashes to both quotes.
    let unescaped = value.trim_start_matches('\\');
    let (quote, digits) = if let Some(digits) = unescaped.strip_prefix(['"', '\'']) {
        (Some(value.get(..value.len() - digits.len())?), digits)
    } else {
        (None, value)
    };
    if !digits.as_bytes().first()?.is_ascii_digit() || !caller_field(before) {
        return None;
    }
    let end = digits
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(digits.len());
    let (address, tail) = digits.split_at(end);
    let whole = match quote {
        Some(q) => tail.starts_with(q),
        None => {
            let tail = tail.trim_start_matches([' ', '\t']);
            tail.is_empty()
                || tail.starts_with(['\r', '\n', '}', '"'])
                || tail.starts_with("\\n")
                || tail.starts_with("\\r")
        }
    };
    let ip = address.parse::<Ipv4Addr>().ok()?;
    let start = before.len() + 1 + after.len() - digits.len();
    (whole && destination::public(ip.into())).then_some(start..start + end)
}
