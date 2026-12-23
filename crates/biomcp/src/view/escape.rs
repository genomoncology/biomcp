//! Encode data characters without granting them Markdown or link authority.

/// Who reads a value. A page for a person holds plain characters, with a backslash only
/// where one would act as Markdown or HTML. The `fetch` tool decodes its copy back into
/// text for a JSON reply, so that copy keeps every source character as a reversible code.
#[derive(Clone, Copy)]
pub(crate) enum Form {
    Page,
    Coded,
}
impl Form {
    /// Source text that opens a paragraph or a list item; its line breaks are real.
    pub(crate) fn block(self, text: &str) -> String {
        self.lines(text, Place::Block)
    }
    /// Source text after a label on the same line; its line breaks are real.
    pub(crate) fn labelled(self, text: &str) -> String {
        self.lines(text, Place::Line)
    }
    /// Source text in a table cell, heading or label, which holds one line.
    pub(crate) fn line(self, text: &str) -> String {
        match self {
            Self::Coded => source(text, Place::Coded),
            Self::Page => source(&one_line(&readable(text)), Place::Line),
        }
    }
    fn lines(self, text: &str, first: Place) -> String {
        if matches!(self, Self::Coded) {
            return source(text, Place::Coded);
        }
        let text = readable(text).replace("\r\n", "\n").replace('\r', "\n");
        let mut out = String::with_capacity(text.len());
        for (at, line) in text.trim_matches([' ', '\n']).split('\n').enumerate() {
            if at > 0 {
                out.push('\n');
            }
            // Markdown reads four leading spaces as a code block, and a renderer drops fewer.
            let words = line.trim_start_matches(' ');
            if !words.is_empty() {
                out.push_str(&" ".repeat((line.len() - words.len()).min(3)));
            }
            out.push_str(&source(words, if at > 0 { Place::Block } else { first }));
        }
        out
    }
}
/// BioMCP's own help text on one line: Markdown and HTML stay literal; its addresses may link.
pub(crate) fn product(text: &str) -> String {
    let joined = text.contains(['\r', '\n']).then(|| one_line(text));
    let text = joined.as_deref().unwrap_or(text);
    let words = text.trim_start_matches(' ');
    let mut out = " ".repeat(text.len() - words.len());
    if words.starts_with('>') {
        out.push('\\');
    }
    write(words, 0, Place::Help, &mut out);
    out
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// The text opens a line, where Markdown looks for a block.
    Block,
    /// The text follows other characters on its line.
    Line,
    Help,
    Coded,
}
// Abstracts and article text hold a literal `<` or `>` as `&lt;` or `&gt;`. Reading them
// after the tags are dropped keeps a tag the source wrote as text.
fn readable(text: &str) -> String {
    drop_tags(text).replace("&lt;", "<").replace("&gt;", ">")
}
fn one_line(text: &str) -> String {
    text.split(['\r', '\n'])
        .map(|line| line.trim_matches(' '))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
fn source(text: &str, place: Place) -> String {
    let mut out = String::with_capacity(text.len());
    let start = block_start(text, place, &mut out);
    write(text, start, place, &mut out);
    out
}
// GFM extended autolinks start at `www.` or `://` while inline parsing, so a
// backslash escape stops them. Renderers find email autolinks after joining
// adjacent text, so an escape cannot split one; the `@` after a character that
// may end an email local part or a `mailto:`/`xmpp:` scheme becomes a code span.
// Any Unicode letter or digit counts, since some GFM renderers accept them.
fn write(text: &str, start: usize, place: Place, out: &mut String) {
    let source = place != Place::Help;
    let coded = place == Place::Coded;
    let page = source && !coded;
    for (at, ch) in text.char_indices().skip_while(|(at, _)| *at < start) {
        let after = || text.get(at + ch.len_utf8()..).unwrap_or_default();
        match ch {
            '&' if coded => out.push_str("&amp;"),
            '<' if coded => out.push_str("&lt;"),
            '>' if coded => out.push_str("&gt;"),
            '\n' if coded => out.push_str("&#10;"),
            '\r' if coded => out.push_str("&#13;"),
            '&' if names_entity(after()) => out.push_str("\\&"),
            '<' if opens_tag(after()) => out.push_str("\\<"),
            ':' if source && after().starts_with("//") => out.push_str("\\:"),
            '.' if source
                && text
                    .get(at.saturating_sub(3)..at)
                    .is_some_and(|w| w.eq_ignore_ascii_case("www")) =>
            {
                out.push_str("\\.");
            }
            '@' if source
                && text
                    .get(..at)
                    .and_then(|before| before.chars().next_back())
                    .is_some_and(|c| c.is_alphanumeric() || ".+-_:".contains(c)) =>
            {
                out.push_str("`@`");
            }
            '[' if page && !opens_bracket(text.get(..at).unwrap_or_default(), after()) => {
                out.push('[');
            }
            // A link, an image, a link definition and a footnote definition all need one of
            // these right after the bracket. Without a definition, `[words]` stays text.
            ']' if page && !after().starts_with(['(', '[', ':']) => out.push(']'),
            ch if control(ch) => out.push_str(&visible(ch)),
            '\\' | '*' | '_' | '`' | '|' | '[' | ']' | '#' | '!' | '~' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
}
// A task box, a footnote or a double bracket, which some renderers link.
fn opens_bracket(before: &str, after: &str) -> bool {
    let mut next = after.chars();
    let (first, second) = (next.next(), next.next());
    before.ends_with(['^', '['])
        || first.is_some_and(|ch| "^[".contains(ch))
        || (second == Some(']') && first.is_some_and(|ch| ch.is_whitespace() || "xX".contains(ch)))
}
// `&name;` would read as another character. The `#` of a numeric code is escaped anyway.
fn names_entity(after: &str) -> bool {
    let name = after.trim_start_matches(|ch: char| ch.is_ascii_alphanumeric());
    name.len() < after.len() && name.starts_with(';')
}
// A tag, comment or declaration, or an address in angle brackets. `<5` and `< 5` are neither.
fn opens_tag(after: &str) -> bool {
    after.starts_with(|ch: char| ch.is_ascii_alphabetic() || "/!?".contains(ch))
        || after
            .split(|ch: char| ch.is_whitespace() || "<>".contains(ch))
            .next()
            .is_some_and(|word| word.contains('@'))
}
// A value may open a line, as a list item or a paragraph. A leading space,
// bullet, ordered-list number or dash rule there would start a code block, a
// nested list or a rule, so it is escaped; returns the bytes read. A later line
// can also start a quote, underline the line above it as a heading (`=`, `-`)
// or make it a table header (`:-`).
fn block_start(text: &str, place: Place, out: &mut String) -> usize {
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let after = |at: usize| matches!(text.as_bytes().get(at), None | Some(b' '));
    let only = |marks: &str| text.chars().all(|ch| marks.contains(ch));
    let opens_block = place == Place::Block
        && (text.starts_with('>')
            || (text.starts_with('=') && only("= "))
            || (text.starts_with(['-', ':']) && text.contains('-') && only("-: ")));
    if text.starts_with(' ') {
        out.push_str("&#32;");
        1
    } else if opens_block
        || (text.starts_with(['-', '+']) && after(1))
        || (text.len() >= 3 && only("- "))
    {
        out.push('\\');
        out.push_str(&text[..1]);
        1
    } else if (1..=9).contains(&digits)
        && text[digits..].starts_with(['.', ')'])
        && after(digits + 1)
    {
        out.push_str(&text[..digits]);
        out.push('\\');
        out.push_str(&text[digits..=digits]);
        digits + 1
    } else {
        0
    }
}

const TAGS: [&str; 4] = ["sup", "sub", "i", "b"];
struct Opened {
    piece: usize,
    before: Option<char>,
    /// A raised or lowered part inside this one.
    nested: bool,
}
// Drop paired `sup`, `sub`, `i` and `b` tags without attributes. Any other tag stays as text.
fn drop_tags(text: &str) -> String {
    let mut pieces: Vec<&str> = Vec::new();
    let mut opened: [Vec<Opened>; TAGS.len()] = Default::default();
    let mut last = None;
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        let (before, tail) = rest.split_at(at);
        pieces.push(before);
        // Spaces do not part a raised number from its base.
        last = before.trim_end().chars().next_back().or(last);
        let Some((slot, closes, len)) = simple_tag(tail) else {
            pieces.push("<");
            last = Some('<');
            rest = &tail[1..];
            continue;
        };
        let (tag, after) = tail.split_at(len);
        rest = after;
        let open = opened.get_mut(slot).and_then(|open| {
            if closes {
                return open.pop();
            }
            open.push(Opened {
                piece: pieces.len(),
                before: last,
                nested: false,
            });
            None
        });
        let Some(open) = open else {
            pieces.push(tag);
            continue;
        };
        let raised = TAGS.get(slot) == Some(&"sup");
        let (start, end) = if raised || TAGS.get(slot) == Some(&"sub") {
            for outer in opened.iter_mut().take(2).filter_map(|open| open.last_mut()) {
                outer.nested = true;
            }
            let inside =
                (!open.nested).then(|| pieces.get(open.piece + 1..).unwrap_or_default().concat());
            marks(raised, open.before, inside.as_deref(), after.chars().next())
        } else {
            ("", "")
        };
        if let Some(piece) = pieces.get_mut(open.piece) {
            *piece = start;
        }
        pieces.push(end);
        last = end.chars().next_back().or(last);
    }
    pieces.push(rest);
    pieces.concat()
}
fn simple_tag(text: &str) -> Option<(usize, bool, usize)> {
    let closing = text.strip_prefix("</");
    let name = closing.or_else(|| text.strip_prefix('<'))?;
    TAGS.iter().enumerate().find_map(|(slot, tag)| {
        let end = name.strip_prefix(tag)?.strip_prefix('>')?;
        Some((slot, closing.is_some(), text.len() - end.len()))
    })
}
// What replaces a raised or lowered part's tags. CO2, IC50, CD8+ and 177Lu read the same
// without them. 10^6 and AKT1^(low)QCC do not: brackets show where a part ends. A raised
// part is marked after anything but an opening bracket, since a lost exponent is worse
// than a spare mark. `before` is the last character that is not a space.
fn marks(
    raised: bool,
    before: Option<char>,
    inside: Option<&str>,
    after: Option<char>,
) -> (&'static str, &'static str) {
    let digit = |ch: Option<char>| ch.is_some_and(|ch| ch.is_ascii_digit());
    let word = |ch: Option<char>| ch.is_some_and(char::is_alphanumeric);
    let (needed, brackets) = inside.map_or((true, true), |inside| {
        let (first, end) = (inside.chars().next(), inside.chars().next_back());
        let sign = inside.trim_start_matches(|ch: char| ch.is_ascii_digit());
        let charge = !sign.is_empty()
            && sign.chars().all(|ch| "+-\u{2212}\u{2013}".contains(ch))
            && (sign.len() == inside.len() || !digit(before));
        let joined = if raised {
            before.is_some_and(|ch| !"([{".contains(ch)) && !charge
        } else {
            digit(before) && digit(first)
        };
        (
            first.is_some() && (joined || (digit(end) && digit(after))),
            (word(end) && word(after)) || inside.contains(char::is_whitespace),
        )
    });
    match (needed, raised, brackets) {
        (false, _, _) => ("", ""),
        (true, true, true) => ("^(", ")"),
        (true, true, false) => ("^", ""),
        (true, false, true) => ("_(", ")"),
        (true, false, false) => ("_", ""),
    }
}
/// Only the product registry's source terms URL may use this route.
pub(crate) fn source_link(text: &str) -> String {
    format!("<{text}>")
}

pub(super) fn control(ch: char) -> bool {
    ch.is_control()
        || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}
pub(super) fn visible(ch: char) -> String {
    format!("\\u{{{:04x}}}", u32::from(ch))
}
