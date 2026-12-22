//! Required publisher provenance is measured separately from unchanged payload caps.
// Test-owned Markdown contract for data cells. Product rendering is checked by callers.
pub(super) mod text {
    pub(crate) fn escape(value: &str) -> String {
        let mut before = None;
        value.char_indices().map(|(at, ch)| {
            let rest = value.get(at..).unwrap_or_default();
            let www = value.get(at.saturating_sub(3)..at).is_some_and(|w| w.eq_ignore_ascii_case("www"));
            let local = before.is_some_and(|c: char| c.is_alphanumeric() || ".+-_:".contains(c));
            before = Some(ch);
            match ch {
            '&' if rest.split_once(';').is_some_and(|(name, _)| {
                name.len() > 1 && name.chars().skip(1).all(|c| c.is_ascii_alphanumeric())
            }) => "\\&".into(),
            '<' if rest.chars().nth(1).is_some_and(|c| c.is_ascii_alphabetic() || "/!?".contains(c)) => "\\<".into(),
            '\n' => "\n".into(), '\r' => String::new(),
            ':' if rest.starts_with("://") => "\\:".into(),
            '.' if www => "\\.".into(),
            '@' if local => "`@`".into(),
            ch if ch.is_control()
                || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') => {
                format!("\\u{{{:04x}}}", u32::from(ch))
            },
            ch if "\\*_`|[]#!~".contains(ch) => format!("\\{ch}"),
            ch => ch.to_string(),
        }}).collect()
    }
}
use serde_json::{Value, json};

fn strip_row(row: &mut Value) -> Result<(), String> {
    let outcome: biomcp_types::SourceOutcome =
        serde_json::from_value(row.clone()).map_err(|e| e.to_string())?;
    let source = outcome.source;
    let terms = biomcp_query::sources::terms(source).ok_or("unregistered outcome source")?;
    let object = row
        .as_object_mut()
        .ok_or("source outcome is not an object")?;
    // Publisher terms and their link live in `help sources`; a reply carries only the use.
    for field in ["terms", "terms_url"] {
        if object.contains_key(field) {
            return Err(format!("{source}: reply repeats registry {field}"));
        }
    }
    if object.remove("use") != Some(json!(terms.usage)) {
        return Err(format!("{source}: missing or changed registry use"));
    }
    Ok(())
}

/// Validate every source outcome and remove exactly its registry use.
pub(super) fn comparable(value: &Value, pointer: &str) -> Result<Value, String> {
    let mut result = value.clone();
    if pointer.is_empty() {
        if let Some(rows) = result.get_mut("sources").and_then(Value::as_array_mut) {
            for row in rows {
                strip_row(row)?;
            }
        }
    } else if pointer == "/sources" {
        for row in result.as_array_mut().ok_or("sources is not an array")? {
            strip_row(row)?;
        }
    } else if pointer
        .strip_prefix("/sources/")
        .is_some_and(|p| p.parse::<usize>().is_ok())
    {
        strip_row(&mut result)?;
    }
    Ok(result)
}

pub(super) fn size(value: &Value, pointer: &str) -> Result<usize, String> {
    serde_json::to_vec(&comparable(value, pointer)?)
        .map(|b| b.len())
        .map_err(|e| e.to_string())
}

/// Measure only new publisher columns in the source table of the paired JSON view.
pub(super) fn markdown_bytes(text: &str, value: &Value) -> Result<usize, String> {
    comparable(value, "")?;
    let Some(rows) = value
        .get("sources")
        .and_then(Value::as_array)
        .filter(|r| !r.is_empty())
    else {
        return Ok(0);
    };
    let table = text
        .split_once("## Sources\n\n")
        .ok_or("missing source table")?
        .1;
    if !table.starts_with('|') {
        return markdown_object_bytes(table, rows);
    }
    let lines: Vec<_> = table
        .lines()
        .take_while(|line| line.starts_with('|'))
        .collect();
    if lines.len() != rows.len() + 2 {
        return Err("source table lost outcome rows".into());
    }
    let columns: Vec<_> = lines
        .first()
        .ok_or("missing source columns")?
        .split('|')
        .enumerate()
        .filter_map(|(i, cell)| match cell {
            " Terms " | " Terms url " => Some((i, "terms")),
            " Use " => Some((i, "use")),
            _ => None,
        })
        .collect();
    if columns.iter().map(|(_, field)| *field).collect::<Vec<_>>() != ["use"] {
        return Err("source table lost its use column or repeats publisher terms".into());
    }
    let mut bytes = 0;
    for (number, line) in lines.iter().enumerate() {
        let cells: Vec<_> = line.split('|').collect();
        for (column, field) in &columns {
            let cell = cells.get(*column).ok_or("missing publisher cell")?;
            if number == 1 && *cell != " --- " {
                return Err("changed source separator".into());
            }
            if number > 1 {
                let expected = rows
                    .get(number - 2)
                    .and_then(|r| r.get(*field))
                    .and_then(Value::as_str)
                    .ok_or("missing publisher value")?;
                if *cell != format!(" {} ", text::escape(expected)) {
                    return Err("changed Markdown publisher terms".into());
                }
            }
            bytes += cell.len() + 1;
        }
    }
    Ok(bytes)
}

fn markdown_object_bytes(table: &str, rows: &[Value]) -> Result<usize, String> {
    let mut rest = table;
    let mut bytes = 0;
    for row in rows {
        let value = row
            .get("use")
            .and_then(Value::as_str)
            .ok_or("missing publisher value")?;
        let line = format!("**use:** {}\n\n", text::escape(value));
        let (before, after) = rest
            .split_once(&line)
            .ok_or("changed Markdown publisher use")?;
        if before.contains("**terms") {
            return Err("source objects repeat publisher terms".into());
        }
        bytes += line.len();
        rest = after;
    }
    Ok(bytes)
}

tool_only! {
fn subtraction() -> Result<(), String> {
    let outcome = biomcp_query::sources::outcome(
        biomcp_types::Source::Hgnc,
        biomcp_types::SourceStatus::Ok,
    );
    let mut envelope = json!({"sources":[outcome], "result":{"value":1}});
    let cap = size(&envelope, "")?;
    let stdout = serde_json::to_vec(&envelope).map_err(|e| e.to_string())?;
    for (limit, amount) in [("max_bytes", cap), ("max_tokens", cap.div_ceil(4))] {
        for full in [false, true] {
            let step: super::Step = serde_json::from_value(json!({
                "run": [], "full_output_bytes": full, limit: amount,
            }))
            .map_err(|e| e.to_string())?;
            let result = super::assertions::check(&stdout, &step, &Vec::new());
            if result.is_err() != full {
                return Err(format!(
                    "{limit}: complete-output basis did not count policy fields"
                ));
            }
        }
    }
    envelope
        .get_mut("result")
        .and_then(Value::as_object_mut)
        .ok_or("missing result")?
        .insert("added".into(), json!("ordinary payload"));
    if size(&envelope, "")? <= cap {
        return Err("ordinary payload earned a terms deduction".into());
    }
    envelope
        .pointer_mut("/sources/0")
        .and_then(Value::as_object_mut)
        .ok_or("missing source")?
        .insert("terms".into(), json!("CC0 1.0"));
    if size(&envelope, "").is_ok() {
        return Err("repeated terms earned a deduction".into());
    }
    let row = envelope
        .pointer_mut("/sources/0")
        .and_then(Value::as_object_mut)
        .ok_or("missing row")?;
    row.remove("terms");
    row.insert("use".into(), json!("licensed"));
    if size(&envelope, "").is_ok() {
        return Err("changed use earned a deduction".into());
    }
    envelope
        .pointer_mut("/sources/0")
        .and_then(Value::as_object_mut)
        .ok_or("missing row")?
        .remove("use");
    if size(&envelope, "").is_ok() {
        return Err("missing use earned a deduction".into());
    }
    Ok(())
}
}

tool_only! {
fn markdown_subtraction() -> Result<(), String> {
    let outcome = biomcp_query::sources::outcome(
        biomcp_types::Source::Hgnc,
        biomcp_types::SourceStatus::Ok,
    );
    let text = "## Sources\n\n| Source | State | Use |\n| --- | --- | --- |\n| hgnc | ok | open |\n\n".to_owned();
    let value = json!({"sources":[outcome]});
    let expected = "## Sources\n\n| Source | State |\n| --- | --- |\n| hgnc | ok |\n\n";
    if text.len() - markdown_bytes(&text, &value)? != expected.len() {
        return Err("Markdown changed prior table bytes".into());
    }
    let added = format!("{text}ordinary added content");
    if added.len() - markdown_bytes(&added, &value)? <= expected.len() {
        return Err("ordinary Markdown earned a deduction".into());
    }
    for changed in [
        text.replace("| open |", "| licensed |"),
        text.replace(" Use ", " Missing "),
        text.replace(" Use |", " Terms | Use |")
            .replace("| --- | --- | --- |", "| --- | --- | --- | --- |")
            .replace("| ok |", "| ok | CC0 1.0 |"),
    ] {
        if markdown_bytes(&changed, &value).is_ok() {
            return Err("invalid Markdown terms earned a deduction".into());
        }
    }
    Ok(())
}
}

tool_only! {
pub(super) fn trials() -> Vec<libtest_mimic::Trial> {
    // These call the runner's accounting directly; product output cannot prove the checker rejects bad budgets.
    vec![
        super::transcript::trial("schema-discovery/terms-subtraction-keeps-payload-ceilings", || subtraction().map_err(Into::into)),
        super::transcript::trial("schema-discovery/markdown-terms-subtraction-keeps-payload-ceilings", || markdown_subtraction().map_err(Into::into)),
    ]
}
}
