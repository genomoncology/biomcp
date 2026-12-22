//! One hostile text in every place a value can stand, read by a real Markdown parser.
use serde_json::{Value, json};

const HOSTILE: &[&str] = &[
    "# one",
    "- two",
    "1. three",
    "> four",
    "|five|",
    "---",
    "    six",
    "<b>",
    "&lt;b&gt;",
    "```sh",
    "===",
    "--",
    ":-",
    "   + seven",
    "- [ ] eight",
    "[nine]: https://example.org",
    "<div>",
    "<!-- ten",
    "2) eleven",
];

fn page(text: &str) -> Value {
    json!({"paragraph": text, "list": [text, "end"], "rows": [{"cell": text}]})
}
fn html(text: &str) -> String {
    let markdown = String::from_utf8(super::markdown(&page(text)).unwrap()).unwrap();
    let mut options = comrak::Options::default();
    options.extension.autolink = true;
    options.extension.table = true;
    options.extension.strikethrough = true;
    options.extension.tasklist = true;
    options.render.r#unsafe = true;
    comrak::markdown_to_html(&markdown, &options)
}
fn tags(html: &str) -> Vec<&str> {
    html.split('<')
        .skip(1)
        .filter_map(|rest| rest.split('>').next())
        .collect()
}

#[test]
fn hostile_text_adds_no_element_in_a_paragraph_list_or_cell() {
    for separator in ["\n", "\n\n", "\r\n", "\nplain\n"] {
        let hostile = html(&HOSTILE.join(separator));
        let words = html(&["word"; HOSTILE.len()].join(separator));
        assert_eq!(tags(&hostile), tags(&words), "{separator:?}: {hostile}");
        let lines: Vec<_> = HOSTILE.iter().map(|line| shown(line)).collect();
        for line in &lines {
            // Another hostile line can hold this one, as `---` holds `--`.
            let once: usize = lines.iter().map(|other| other.matches(line).count()).sum();
            assert_eq!(
                hostile.matches(line).count(),
                3 * once,
                "{separator:?} {line}: {hostile}"
            );
        }
    }
    for line in HOSTILE {
        let hostile = html(line);
        assert_eq!(tags(&hostile), tags(&html("word")), "{line}: {hostile}");
    }
}
// The words as HTML text; a coded `<` reads as the character.
fn shown(line: &str) -> String {
    line.trim()
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[test]
fn a_page_keeps_plain_characters_and_lines() {
    for (source, shown) in [
        ("A>T, <5, p < 0.05 and AT&T", "A>T, <5, p < 0.05 and AT&T"),
        (">2 mg", ">2 mg"),
        ("one\n\n- two\n> three", "one\n\n\\- two\n\\> three"),
        ("10<sup>6</sup>/L", "10^6/L"),
        ("10<sup>-6</sup>", "10^-6"),
        ("10<sup>6</sup>2", "10^(6)2"),
        ("AKT1<sup>low</sup>QCC", "AKT1^(low)QCC"),
        ("a<sup>b<sub>1</sub></sup>", "a^(b1)"),
        ("CD8<sup>+</sup> T", "CD8+ T"),
        ("SO<sub>4</sub><sup>2-</sup>", "SO4^2-"),
        ("<sup>177</sup>Lu", "177Lu"),
        ("10<sub>2</sub>", "10\\_2"),
        // FDA dosing tables put a space, a full stop or a tag before the raised part.
        ("1 x 10 <sup>9</sup>/L", "1 x 10 ^9/L"),
        ("10\n<sup>9</sup>/L", "10\n^9/L"),
        ("340 mg/m <sup>2</sup>)", "340 mg/m ^2)"),
        ("1 <sup>2</sup> (25)", "1 ^2 (25)"),
        ("Grade 3/4 <sup>13</sup>", "Grade 3/4 ^13"),
        ("up to 5.<sup>3</sup>", "up to 5.^3"),
        ("25%<sup>2</sup>", "25%^2"),
        ("al., 2014. <sup>b</sup>Santom", "al., 2014. ^(b)Santom"),
        ("10</td><sup>9</sup>/L", "10\\</td>^9/L"),
        ("10 <sub>2</sub>", "10 \\_2"),
        ("<i>I</i> <sup>2</sup>", "I ^2"),
        ("Ca <sup>2+</sup>", "Ca 2+"),
        ("[<sup>18</sup>F]FDG", "\\[18F\\]FDG"),
        ("<i>TP53</i> and <b>x</b>", "TP53 and x"),
        ("A<b>C", "A\\<b>C"),
        ("<b class=x>y</b>", "\\<b class=x>y\\</b>"),
        ("P&lt;.05 and &gt;3", "P<.05 and >3"),
        ("&lt;b&gt;x&lt;/b&gt;", "\\<b>x\\</b>"),
        ("a&copy;b", "a\\&copy;b"),
    ] {
        let text = String::from_utf8(super::markdown(&json!({"note": source})).unwrap()).unwrap();
        assert_eq!(text, format!("**note:** {shown}\n\n"));
    }
    let text = String::from_utf8(super::markdown(&page("one\ntwo")).unwrap()).unwrap();
    assert!(text.contains("- one\n  two\n- end\n"), "{text}");
    assert!(text.contains("| one two |\n"), "{text}");
}

// The fetch tool decodes this form for its JSON reply, so it stays as it was.
#[test]
fn the_coded_form_keeps_every_source_character() {
    let text = super::coded(&json!({"note": " A & <b>x</b>\r\n- y"})).unwrap();
    assert_eq!(
        String::from_utf8(text).unwrap(),
        "**note:** &#32;A &amp; &lt;b&gt;x&lt;/b&gt;&#13;&#10;- y\n\n"
    );
}
