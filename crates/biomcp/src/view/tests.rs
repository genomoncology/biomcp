//! One hostile text in every place a value can stand, read by a real Markdown parser.
use biomcp_types::ResponseBody as _;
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
    "[twelve](https://example.org)",
    "![fourteen](https://example.org)",
    "[fifteen][nine]",
    "[nine]",
    "[nine][]",
    "[^nine]: sixteen",
    "[^nine]",
    "^[seventeen]",
    "[x] eighteen",
    "[[nineteen]]",
    "[twenty [nested](https://example.org)](https://example.org)",
];

fn page(text: &str) -> Value {
    json!({"paragraph": text, "list": [text, "end"], "rows": [{"cell": text}]})
}
fn html(text: &str) -> String {
    let markdown = String::from_utf8(super::markdown(&page(text)).unwrap()).unwrap();
    comrak::markdown_to_html(&markdown, &options())
}
fn options() -> comrak::Options<'static> {
    let mut options = comrak::Options::default();
    options.extension.autolink = true;
    options.extension.table = true;
    options.extension.strikethrough = true;
    options.extension.tasklist = true;
    options.extension.footnotes = true;
    options.extension.inline_footnotes = true;
    options.extension.wikilinks_title_after_pipe = true;
    options.render.r#unsafe = true;
    options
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
        ("[<sup>18</sup>F]FDG", "[18F]FDG"),
        (
            "hazard ratio 0.6 [95% CI, 0.4-0.9] [1,2]",
            "hazard ratio 0.6 [95% CI, 0.4-0.9] [1,2]",
        ),
        ("[a](b) [a][b] [a]: b", "[a\\](b) [a\\][b] [a\\]: b"),
        ("[a]<b>(b)</b>", "[a\\](b)"),
        (
            "![a](b) [^1] ^[x] [[a]]",
            "\\![a\\](b) \\[^1] ^\\[x] \\[\\[a]]",
        ),
        ("[ ] a [x] b", "\\[ ] a \\[x] b"),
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

// The article reader's text for hostile words forms nothing once its marks are gone.
#[test]
fn reader_text_loses_its_marks_and_adds_no_element() {
    let card = |text: &str| {
        json!({"schema": biomcp_types::ArticleCards::SCHEMA,
            "result": {"items": [{"answer": {"card": {"abstract_parts": [{"text": text}]}}}]}})
    };
    let page = |text: &str| String::from_utf8(super::markdown(&card(text)).unwrap()).unwrap();
    for (reader, shown) in [
        ("*TP53* and **bold**", "TP53 and bold"),
        ("\\[95% CI\\]", "[95% CI]"),
        ("CYP2D6\\*4 \\*\\*x\\*\\*", "CYP2D6\\*4 \\*\\*x\\*\\*"),
        ("*I*<sup>2</sup>", "I^2"),
        ("a\\\\b", "a\\\\b"),
        ("cut\\", "cut"),
        ("*# x*\n**- y**", "\\# x\n\\- y"),
        ("&lt;b&gt;*x*&lt;/b&gt;", "\\<b>x\\</b>"),
    ] {
        let text = page(reader);
        assert!(
            text.contains(&format!("**text:** {shown}\n\n")),
            "{reader}: {text}"
        );
    }
    let html = |text: &str| comrak::markdown_to_html(&page(text), &options());
    for line in HOSTILE
        .iter()
        .chain(&["[a](https://example.org)", "![a](b)", "`a`", "**a** _b_"])
    {
        // The reader escapes the source's own characters, and can put its marks anywhere.
        let mut written = String::new();
        for ch in line.chars() {
            match ch {
                '\\' | '*' | '_' | '[' | ']' | '`' => written.extend(['\\', ch]),
                '<' => written.push_str("&lt;"),
                '>' => written.push_str("&gt;"),
                _ => written.push(ch),
            }
        }
        for text in [
            written.clone(),
            format!("**{written}**"),
            format!("one\n*{written}*\n\n{written}"),
        ] {
            let word = html(&text.replace(&written, "word"));
            assert_eq!(tags(&html(&text)), tags(&word), "{text}");
        }
    }
}

#[test]
fn a_table_names_each_column_and_holds_plain_values() {
    let page = json!({"rows": [
        {"id": "a", "start": {"date": "2028-08-01", "kind": "ESTIMATED"},
            "end": {"date": "2029", "kind": "ACTUAL"},
            "conditions": {"items": ["x", "y"], "total": 3},
            "drugs": {"items": ["z"], "total": 1}, "sites": {"total": 0},
            "header": {"id": "b", "types": ["t", "u"]},
            "first": {"kind": "source_text", "value": "spring"}},
        {"id": "c", "start": {"date": {"kind": "source_text", "value": "soon"},
            "unlisted_kind": "PLANNED"}},
    ]});
    let text = String::from_utf8(super::markdown(&page).unwrap()).unwrap();
    assert_eq!(
        text,
        concat!(
            "## Rows\n\n",
            "| Conditions | Drugs | End date | First | Header ID | Types | ID | Start date |\n",
            "| --- | --- | --- | --- | --- | --- | --- | --- |\n",
            "| x, y (3 in all) | z | 2029 | spring | b | t, u | a | 2028-08-01 (estimated) |\n",
            "|  |  |  |  |  |  | c | soon (PLANNED) |\n\n",
        )
    );
}

// The fetch tool decodes this form for its JSON reply, so it stays as it was.
#[test]
fn the_coded_form_keeps_every_source_character() {
    let text = super::coded(&json!({"note": " A & <b>x</b>\r\n- y"})).unwrap();
    assert_eq!(
        String::from_utf8(text).unwrap(),
        "**note:** &#32;A &amp; &lt;b&gt;x&lt;/b&gt;&#13;&#10;- y\n\n"
    );
    let text = super::coded(&json!({"query": {"a": 1}, "result": {"rows": [
        {"b": {"items": ["x", "y"], "total": 3}, "c": {"total": 4}}]}}))
    .unwrap();
    assert_eq!(
        String::from_utf8(text).unwrap(),
        concat!(
            "## Query\n\n**a:** 1\n\n## Result\n\n### Rows\n\n",
            "| Items | Total | Total |\n| --- | --- | --- |\n",
            "| \\[\"x\",\"y\"\\] | 3 | 4 |\n\n",
        )
    );
}
