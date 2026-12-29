//! What a caller sent is never lost: a changed call keeps its meaning or is refused (1682).
use super::{Command, Fields, Placed, unset};
use crate::mcp::typed::{self, Understood};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;

/// Names that callers give an option besides its own.
const OTHER_NAMES: [&str; 13] = [
    "query", "text", "name", "keyword", "keywords", "id", "input", "pmid", "section", "sections",
    "drug", "symbol", "gene",
];

struct World {
    root: crate::grammar::Root,
    globals: crate::grammar::Globals,
    settings: crate::config::Settings,
    fetch: Result<std::sync::Arc<biomcp_fetch::Fetch>, crate::config::StartupError>,
}

/// What became of one call.
enum Became {
    /// Taken as sent.
    Taken,
    Read(Value, Vec<OsString>),
    Offered(super::Several, Vec<Vec<OsString>>),
    Refused,
}

impl World {
    fn new() -> Self {
        Self {
            root: crate::grammar::root().unwrap(),
            globals: crate::grammar::Globals {
                mcp_tool_mode: Some(crate::config::ToolMode::Typed),
                ..Default::default()
            },
            settings: Ok(None),
            fetch: Err(crate::config::StartupError::Local),
        }
    }

    fn context(&self) -> crate::command::Context<'_> {
        crate::command::Context::new(&self.globals, &self.fetch, &self.root, &self.settings)
    }

    fn became(&self, placed: &Placed, sent: &Fields) -> Became {
        let context = self.context();
        match typed::understood(context, placed, &[], sent, (false, false)) {
            Some(Understood::Call(Some(read), args)) => {
                Became::Read(Value::Object(read.fields), args)
            }
            Some(Understood::Call(None, args)) if crate::command::admits(&args, context, false) => {
                Became::Taken
            }
            Some(Understood::Several(several, next)) => Became::Offered(
                several,
                next.iter()
                    .map(|step| {
                        step.args
                            .iter()
                            .map(|word| OsString::from(&**word))
                            .collect()
                    })
                    .collect(),
            ),
            _ => Became::Refused,
        }
    }

    /// The command line of a call that is taken as sent.
    fn taken(&self, placed: &Placed, sent: &Fields) -> Option<Vec<OsString>> {
        let args = typed::spelled(&self.root, placed, sent, false)?.ok()?;
        crate::command::admits(&args, self.context(), false).then_some(args)
    }

    /// What a command line asks for, in the program's own spelling.
    fn meaning(&self, args: &[OsString]) -> Meaning {
        let parsed = crate::grammar::parse(&self.root, args).unwrap();
        let words = crate::spell::action_args(parsed.action.as_ref().unwrap()).unwrap();
        (parsed.globals.fields, words)
    }
}

impl Became {
    fn shown(&self) -> String {
        match self {
            Self::Taken => "taken as sent".into(),
            Self::Read(read, _) => format!("read as {read}"),
            Self::Offered(_, steps) => format!("offered {steps:?}"),
            Self::Refused => "refused".into(),
        }
    }
}

/// The chosen fields, and the call in the program's own spelling.
type Meaning = (Vec<String>, Vec<String>);

fn placed(tool: &str) -> Option<&'static Placed> {
    typed::catalog::front_map::ENTITY_TOOLS
        .iter()
        .find(|(name, ..)| *name == tool)
        .map(|(_, _, placed, ..)| *placed)
}

/// Every typed call in this value.
fn typed_calls(value: &Value, calls: &mut Vec<(String, Fields)>) {
    if let (Some(name), Some(arguments)) = (
        value.get("name").and_then(Value::as_str),
        value.get("arguments").and_then(Value::as_object),
    ) {
        calls.push((name.into(), arguments.clone()));
    }
    match value {
        Value::Object(values) => values.values().for_each(|value| typed_calls(value, calls)),
        Value::Array(values) => values.iter().for_each(|value| typed_calls(value, calls)),
        _ => {}
    }
}

fn case_files(folder: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            case_files(&path, files);
        } else if path.extension().is_some_and(|kind| kind == "yaml") {
            files.push(path);
        }
    }
}

/// The typed calls of the recorded cases and of every example the help shows.
fn recorded(world: &World) -> Vec<(String, Fields)> {
    let mut calls = Vec::new();
    let mut files = Vec::new();
    let cases = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/cases");
    case_files(&cases, &mut files);
    files.sort();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        if text.contains("mcp_call") {
            let case: Value = serde_saphyr::from_str(&text).unwrap();
            typed_calls(&case, &mut calls);
        }
    }
    let read: Value =
        serde_json::from_str(include_str!("../../../tests/runner/one_meaning.json")).unwrap();
    for row in read["read"].as_array().unwrap() {
        calls.push((
            row["tool"].as_str().unwrap().into(),
            row["read_as"].as_object().unwrap().clone(),
        ));
    }
    let catalog = typed::catalog(world.context(), false).unwrap();
    for command in crate::help::commands(&world.root).unwrap() {
        for example in &command.examples {
            let words: Vec<Value> = example.iter().map(|word| json!(word)).collect();
            if let Some(call) = typed::followups::call(&world.root, &words, &catalog) {
                typed_calls(&call, &mut calls);
            }
        }
    }
    calls
}

/// What clients send for an option they leave open.
fn placeholders() -> [Value; 3] {
    [Value::Null, json!(""), json!([])]
}

/// One call with placeholders, and the same call without them.
struct Padded {
    how: &'static str,
    sent: Fields,
    bare: Fields,
}

/// Placeholders where they could choose the action or be taken for a value: an option that only
/// this action has, one that only another has, an object for another action, and an option left
/// open in the right call.
fn padded(
    commands: &[(&'static str, Command)],
    (action, values, whole): (&str, &Fields, &Fields),
    placeholder: &Value,
) -> Vec<Padded> {
    let names = |own: bool| {
        commands
            .iter()
            .filter(move |(name, _)| (*name == action) == own)
            .flat_map(|(_, command)| command.input["properties"].as_object())
            .flat_map(|properties| properties.keys())
            .filter(|name| {
                !values.contains_key(*name) && !commands.iter().any(|(at, _)| *at == name.as_str())
            })
    };
    let taken = |own: bool, name: &str| {
        commands
            .iter()
            .any(|(at, command)| (*at == action) == own && command.option(name).is_some())
    };
    let ours = names(true).find(|name| !taken(false, name));
    let theirs = names(false).find(|name| !taken(true, name));
    let other = commands
        .iter()
        .map(|(name, _)| *name)
        .find(|name| *name != action && !values.contains_key(*name));
    let with = |fields: &Fields, name: &str, value: Value| {
        let mut fields = fields.clone();
        fields.insert(name.into(), value);
        fields
    };
    let mut alone = values.clone();
    let mut under = Fields::from_iter([(action.to_owned(), json!(values))]);
    if let Some(chosen) = whole.get("fields") {
        alone.insert("fields".into(), chosen.clone());
        under.insert("fields".into(), chosen.clone());
    }
    let mut padded = Vec::new();
    for (how, name) in [
        ("an option of this action", ours),
        ("an option of another", theirs),
    ] {
        padded.extend(name.map(|name| Padded {
            how,
            sent: with(&alone, name, placeholder.clone()),
            bare: alone.clone(),
        }));
    }
    if let Some(other) = other.filter(|_| !values.contains_key(action)) {
        padded.push(Padded {
            how: "an object for another action",
            sent: with(&under, other, json!({"id": placeholder})),
            bare: under.clone(),
        });
        padded.push(Padded {
            how: "an empty object beside the options",
            sent: with(&with(&alone, other, json!({})), action, json!({})),
            bare: alone.clone(),
        });
    }
    if let Some(name) = names(true).next() {
        padded.push(Padded {
            how: "an option left open",
            sent: with(
                whole,
                action,
                json!(with(values, name, placeholder.clone())),
            ),
            bare: whole.clone(),
        });
    }
    padded
}

/// One changed call.
struct Changed {
    how: &'static str,
    sent: Fields,
    /// The same call with the other value, when an option is given twice.
    other: Option<Fields>,
}

fn whole(action: &str, values: &Fields, chosen: Option<&Value>) -> Fields {
    let mut fields = Fields::from_iter([
        ("action".to_owned(), json!(action)),
        (action.to_owned(), json!(values)),
    ]);
    if let Some(chosen) = chosen {
        fields.insert("fields".into(), chosen.clone());
    }
    fields
}

/// The ways to misplace the action, or all options.
fn misplaced(action: &str, values: &Fields, chosen: Option<&Value>) -> Vec<Changed> {
    let with = |mut fields: Fields| {
        if let Some(chosen) = chosen {
            fields.insert("fields".into(), chosen.clone());
        }
        fields
    };
    let changed = |how, sent| Changed {
        how,
        sent,
        other: None,
    };
    let mut beside = values.clone();
    beside.insert("action".into(), json!(action));
    vec![
        changed(
            "action missing",
            with([(action.to_owned(), json!(values))].into_iter().collect()),
        ),
        changed(
            "action holds the object",
            with(
                [("action".to_owned(), json!({action: values}))]
                    .into_iter()
                    .collect(),
            ),
        ),
        changed("options beside the action", with(beside)),
        changed("options alone", with(values.clone())),
    ]
}

/// The ways to misplace, rename or double one option.
fn one_option(
    (action, values, chosen): (&str, &Fields, Option<&Value>),
    option: &str,
    names: &[String],
    other: &Value,
) -> Vec<Changed> {
    let value = &values[option];
    let mut without = values.clone();
    without.shift_remove(option);
    let mut different = values.clone();
    different.insert(option.into(), other.clone());
    let different = whole(action, &different, chosen);
    let mut changed = Vec::new();
    let mut sent = whole(action, &without, chosen);
    sent.insert(option.into(), value.clone());
    changed.push(Changed {
        how: "one option beside",
        sent,
        other: None,
    });
    let mut sent = whole(action, values, chosen);
    sent.insert(option.into(), other.clone());
    changed.push(Changed {
        how: "one option twice",
        sent,
        other: Some(different.clone()),
    });
    for name in names {
        let mut renamed = without.clone();
        renamed.insert(name.clone(), value.clone());
        changed.push(Changed {
            how: "one option renamed",
            sent: whole(action, &renamed, chosen),
            other: None,
        });
    }
    if let Some(name) = names.first() {
        let mut doubled = values.clone();
        doubled.insert(name.clone(), other.clone());
        changed.push(Changed {
            how: "one option under two names",
            sent: whole(action, &doubled, chosen),
            other: Some(different.clone()),
        });
    }
    changed
}

/// The other names one option of this command goes by.
fn other_names(command: &Command, option: &str) -> Vec<String> {
    let own = command.option(option);
    OTHER_NAMES
        .iter()
        .map(|name| (*name).to_owned())
        .chain([format!("{option}s"), option.replace("ry", "ries")])
        .filter(|name| name != option && command.option(name) == own)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn another(value: &Value) -> Value {
    match value {
        Value::Bool(yes) => json!(!yes),
        Value::Number(number) => json!(number.as_u64().unwrap_or_default() + 1),
        Value::Array(values) => json!([another(values.first().unwrap_or(&Value::Null))]),
        value => json!(format!("{} other", value.as_str().unwrap_or_default())),
    }
}

/// Every value in a call, but for the names around it.
fn values_in(value: &Value, found: &mut Vec<Value>) {
    match value {
        Value::Object(values) => values.values().for_each(|value| values_in(value, found)),
        Value::Array(values) => values.iter().for_each(|value| values_in(value, found)),
        value => found.push(value.clone()),
    }
}

/// What is wrong with what became of a changed call; the count says how many were read.
/// `others` keeps what a call with another value means, for the changes that share it.
fn judged(
    world: &World,
    placed: &Placed,
    (right, changed): (&Meaning, &Changed),
    others: &mut BTreeMap<String, Option<Meaning>>,
    read: &mut BTreeMap<&'static str, usize>,
) -> Option<String> {
    match world.became(placed, &changed.sent) {
        // What was taken before the readings came keeps its reply, whatever it is.
        Became::Taken | Became::Refused => None,
        Became::Read(shown, args) => {
            if changed.other.is_some() {
                return Some(format!("read as {shown}, one value lost"));
            }
            *read.entry(changed.how).or_default() += 1;
            (*right != world.meaning(&args)).then(|| format!("read as {shown}, {args:?}"))
        }
        Became::Offered(several, steps) => {
            let offered: Vec<_> = steps.iter().map(|args| world.meaning(args)).collect();
            if let Some(other) = &changed.other {
                let other = others
                    .entry(json!(other).to_string())
                    .or_insert_with(|| Some(world.meaning(&world.taken(placed, other)?)));
                return (offered.len() != 2
                    || offered
                        .iter()
                        .any(|call| call != right && Some(call) != other.as_ref()))
                .then(|| format!("offered {steps:?}"));
            }
            let mut sent = Vec::new();
            values_in(&json!(changed.sent), &mut sent);
            let lost = several.calls.iter().any(|call| {
                let mut kept = Vec::new();
                values_in(&json!(call), &mut kept);
                sent.iter().any(|value| !kept.contains(value))
            });
            (lost || !offered.contains(right)).then(|| format!("offered {steps:?}"))
        }
    }
}

/// What is wrong with a call that differs from another only in its placeholders.
fn judged_padded(world: &World, one: &Work, right: &Meaning, padded: &Padded) -> Option<String> {
    let bare = world.became(one.placed, &padded.bare);
    let sent = world.became(one.placed, &padded.sent);
    let same = match (&bare, &sent) {
        (Became::Taken, Became::Taken) => true,
        (Became::Taken, Became::Read(_, args)) => *right == world.meaning(args),
        _ => bare.shown() == sent.shown(),
    };
    (!same).then(|| format!("{}, but {} without it", sent.shown(), bare.shown()))
}

/// What is wrong with the reply to a call for one protein, named by a gene no source answers for.
fn judged_unanswered(world: &World, tool: &str, sent: &Fields) -> Option<String> {
    let params = json!({"name": tool, "arguments": sent});
    let mode = crate::config::ToolMode::Typed;
    let Some(Ok(call)) = typed::parse(world.context(), &params, mode, false, false) else {
        return Some("is refused".into());
    };
    let found = typed::protein(call.catalog.as_ref()?, world.context(), false).unwrap();
    let Some(typed::Protein::Unsettled(outcome, _, Some(said))) = found else {
        return Some("is answered".into());
    };
    let reply = outcome.value().unwrap();
    let kept = said["arguments"] == json!(sent) && said["reason"].as_str()?.contains(GENE);
    (!kept || reply.get("result").is_some()).then(|| format!("says {said} with {reply}"))
}

/// A gene that makes no protein.
const GENE: &str = "XIST";

/// One recorded call and the ways to change it.
struct Work {
    tool: String,
    placed: &'static Placed,
    /// Its command line as it was sent.
    right: Vec<OsString>,
    changes: Vec<Changed>,
    padded: Vec<Padded>,
    /// The same call with a gene where it names one protein.
    gene: Option<Fields>,
}

/// Each option of each action is changed in one call that has it, with another recorded value
/// where there is one; the action, once for each set of options.
fn work(world: &World) -> Vec<Work> {
    let calls: Vec<_> = recorded(world)
        .into_iter()
        .filter_map(|(tool, fields)| {
            let action = fields.get("action")?.as_str()?.to_owned();
            let given = fields.get(&action)?.as_object()?.clone();
            Some((tool, action, given, fields))
        })
        .collect();
    let mut values: BTreeMap<(&str, &str, &str), Vec<&Value>> = BTreeMap::new();
    for (tool, action, given, _) in &calls {
        for (option, value) in given {
            values
                .entry((tool, action, option))
                .or_default()
                .push(value);
        }
    }
    let mut commands: BTreeMap<&str, Vec<(&'static str, Command)>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut work = Vec::new();
    for (tool, action, given, fields) in &calls {
        let Some(placed) = placed(tool) else { continue };
        let Some(command) = Command::of(placed, action) else {
            continue;
        };
        let Some(right) = world.taken(placed, fields) else {
            continue;
        };
        let chosen = fields.get("fields");
        let commands = commands.entry(tool.as_str()).or_insert_with(|| {
            let commands = placed.iter().map(|(action, ..)| *action);
            commands
                .filter_map(|action| Some((action, Command::of(placed, action)?)))
                .collect()
        });
        let mut changes = Vec::new();
        let mut padding = Vec::new();
        let mut gene = None;
        let options = given.keys().cloned().collect::<BTreeSet<_>>();
        if seen.insert((tool, action, json!(options).to_string())) {
            changes.extend(misplaced(action, given, chosen));
            let placeholder = placeholders().into_iter().nth(seen.len() % 3).unwrap();
            padding = padded(commands, (action, given, fields), &placeholder);
            gene = super::ONE_PROTEIN
                .iter()
                .find(|(name, option)| *name == command.name && given.contains_key(*option))
                .map(|(_, option)| {
                    let mut values = given.clone();
                    values.shift_remove(*option);
                    values.insert("gene".into(), json!(GENE));
                    whole(action, &values, chosen)
                });
        }
        for (option, value) in given.iter().filter(|(_, value)| !unset(value)) {
            if seen.insert((tool, action, option.clone())) {
                let other = values[&(tool.as_str(), action.as_str(), option.as_str())]
                    .iter()
                    .find(|other| **other != value && !unset(other))
                    .map_or_else(|| another(value), |other| (*other).clone());
                let names = other_names(&command, option);
                changes.extend(one_option((action, given, chosen), option, &names, &other));
            }
        }
        if !changes.is_empty() {
            work.push(Work {
                tool: tool.clone(),
                placed,
                right,
                changes,
                padded: padding,
                gene,
            });
        }
    }
    work
}

/// Every recorded call and every example of the help, with its action or one option misplaced,
/// renamed or doubled, means the same or is refused. A placeholder changes nothing, and a gene
/// whose lookup fails leaves the call unread, by name.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "Thousands of calls are parsed, a quarter in each thread"
)]
fn a_changed_call_keeps_its_meaning_or_is_refused() {
    let work = work(&World::new());
    assert!(work.len() > 100, "only {} calls to change", work.len());
    let share = work.len().div_ceil(4);
    let mut wrong = Vec::new();
    let mut read: BTreeMap<&'static str, usize> = BTreeMap::new();
    std::thread::scope(|scope| {
        let parts: Vec<_> = work
            .chunks(share)
            .map(|work| {
                scope.spawn(move || {
                    let world = World::new();
                    let (mut wrong, mut read) = (Vec::new(), BTreeMap::new());
                    for one in work {
                        let right = world.meaning(&one.right);
                        let mut others = BTreeMap::new();
                        for changed in &one.changes {
                            let why = judged(
                                &world,
                                one.placed,
                                (&right, changed),
                                &mut others,
                                &mut read,
                            );
                            let (how, tool, sent) = (changed.how, &one.tool, json!(changed.sent));
                            wrong.extend(why.map(|why| format!("{how}: {tool} {sent} {why}")));
                        }
                        for padded in &one.padded {
                            let why = judged_padded(&world, one, &right, padded);
                            let (how, tool, sent) = (padded.how, &one.tool, json!(padded.sent));
                            wrong.extend(why.map(|why| format!("{how}: {tool} {sent} {why}")));
                            *read.entry(how).or_default() += 1;
                        }
                        if let Some(sent) = &one.gene {
                            let why = judged_unanswered(&world, &one.tool, sent);
                            let sent = json!(sent);
                            wrong.extend(why.map(|why| format!("no protein: {sent} {why}")));
                            *read.entry("no protein").or_default() += 1;
                        }
                    }
                    (wrong, read)
                })
            })
            .collect();
        for part in parts {
            let (more, counts) = part.join().unwrap();
            wrong.extend(more);
            for (how, count) in counts {
                *read.entry(how).or_default() += count;
            }
        }
    });
    assert!(
        wrong.is_empty(),
        "{} calls:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    for how in [
        "action missing",
        "action holds the object",
        "options beside the action",
        "options alone",
        "one option beside",
        "one option renamed",
        "an option of this action",
        "an option of another",
        "an object for another action",
        "an empty object beside the options",
        "an option left open",
        "no protein",
    ] {
        assert!(read.contains_key(how), "none read with {how}: {read:?}");
    }
}

fn row(world: &World, (tool, sent): &(&str, Value)) -> Became {
    world.became(placed(tool).unwrap(), sent.as_object().unwrap())
}

/// The shapes of the 20 real calls this change answers, with public values.
#[test]
fn the_calls_agents_made_are_read() {
    let world = World::new();
    let myeloma = |offset: u8| {
        json!({"condition":["multiple myeloma"],"exact_condition":true,
            "intervention":["bortezomib"],"exact_term":true,"limit":1,"offset":offset})
    };
    let calls = [
        (
            "trial",
            json!({"search":{"condition":"melanoma","intervention":"zanubrutinib acalabrutinib","limit":10}}),
        ),
        (
            "trial",
            json!({"search":{"condition":"melanoma","status":"RECRUITING","limit":1}}),
        ),
        (
            "trial",
            json!({"search":{"condition":["melanoma"],"status":"RECRUITING","limit":1}}),
        ),
        ("article", json!({"get":{"id":"25971938"}})),
        ("gene", json!({"get":{"symbol":"BRAF"}})),
        ("gene", json!({"action":"get","get":{"symbol":"BRAF"}})),
        (
            "gene",
            json!({"action":"get","get":{"symbols":["CT-BP","C-ISK","CTBP","c-MYC"]}}),
        ),
        (
            "drug",
            json!({"get":{"id":"minoxidil","section":["label"],"label_section":["boxed_warning"]}}),
        ),
        ("disease", json!({"get":{"id":"cystic fibrosis"}})),
        (
            "disease",
            json!({"get":{"id":"HP:0002047","sections":["gene-validity"]}}),
        ),
        (
            "disease",
            json!({"get":{"id":"ORPHA:586","sections":["prevalence"]}}),
        ),
        (
            "disease",
            json!({"action":"get","get":{"id":"MONDO:0005105","ontology":"mondo","section":"genes"}}),
        ),
        (
            "protein",
            json!({"get":{"id":"P00533","section":["domains"],"section_limit":3}}),
        ),
        (
            "diagnostic",
            json!({"action":"get","get":{"id":"GTR000527948.7"}}),
        ),
        ("trial", json!({"search":myeloma(0)})),
        ("trial", json!({"search":myeloma(1)})),
        ("trial", json!({"action":{"search":myeloma(0)}})),
        ("trial", json!({"action":{"search":myeloma(1)}})),
        // An agent's column names, 16 times in one evening.
        (
            "article",
            json!({"action":"search","search":{"query":"BRAF melanoma"},"fields":["pmid","title"]}),
        ),
    ];
    for call in &calls {
        assert!(
            matches!(row(&world, call), Became::Read(..)),
            "not read: {} {}",
            call.0,
            call.1
        );
    }
}

/// Calls that could lose something the caller sent, each found by review.
#[test]
fn a_call_that_would_lose_something_is_not_read() {
    let world = World::new();
    let refused = [
        ("gene", json!({"get":{"symbols":["BRAF","ALL"]}})),
        // Read, this one would search every trial.
        ("trial", json!({"action":"search","search":[]})),
        (
            "trial",
            json!({"search":{"condition":"melanoma","state":"open"}}),
        ),
        (
            "trial",
            json!({"search":{"condition":"melanoma","state":"Washington","country":"Australia"}}),
        ),
        (
            "trial",
            json!({"search":{"condition":"melanoma","state":"Ohio","country":["US","Canada"]}}),
        ),
        (
            "trial",
            json!({"search":{"condition":"melanoma","state":"Puerto Rico"}}),
        ),
        (
            "trial",
            json!({"search":{"condition":"melanoma","city":"Cleveland","facility":"University Hospitals"}}),
        ),
        (
            "article",
            json!({"search":{"disease":"melanoma","source":"pubmed"},"text":"BRAF"}),
        ),
        (
            "diagnostic",
            json!({"action":"get","get":{"id":"GTR000560508.11","source":["fda-pma","who-ivd"]}}),
        ),
        (
            "diagnostic",
            json!({"search":{"drug":"giredestrant","source":"fda-cdx"}}),
        ),
        (
            "disease",
            json!({"action":"get","get":{"id":"MONDO:0005105","ontology":"doid","section":"genes"}}),
        ),
        (
            "protein",
            json!({"action":"isoforms","isoforms":{"accession":"P00533","gene":"CDKN2A"}}),
        ),
        (
            "trial",
            json!({"action":"search","search":{"condition":"melanoma","phase":"Phase 3",
            "fields":["title"]},"fields":["nct_id"]}),
        ),
    ];
    for call in &refused {
        assert!(
            matches!(row(&world, call), Became::Refused),
            "not refused: {} {}",
            call.0,
            call.1
        );
    }
}

/// A state stands with its country, a call that worked is left alone, and a call with two
/// meanings offers both, each found by review.
#[test]
fn a_reading_shows_and_offers_all_it_was_sent() {
    let world = World::new();
    let washington = (
        "trial",
        json!({"search":{"id":"NCT03783377","state":"Washington"}}),
    );
    let Became::Read(read, _) = row(&world, &washington) else {
        panic!("a state is not read");
    };
    let query = read["search"]["query"].as_str().unwrap();
    assert!(
        query.contains(r#"[LocationState]"Washington" AND AREA[LocationCountry]"United States""#),
        "{query}"
    );
    // This one worked before the readings, with the columns it names.
    let taken = (
        "trial",
        json!({"action":"search","search":{"condition":"melanoma","phase":"PHASE3",
        "fields":["title"]},"fields":null}),
    );
    assert!(
        matches!(row(&world, &taken), Became::Taken),
        "a working call was touched"
    );
    let open = |section: Value| json!({"id":"NCT03783377","status":"RECRUITING","section":section,"limit":1});
    for (call, kept) in [
        (("trial", open(Value::Null)), "RECRUITING"),
        (("trial", open(json!(""))), "RECRUITING"),
        (("trial", open(json!([]))), "RECRUITING"),
        (("gene", json!({"get":{"id":"BRAF","input":"KRAS"}})), "get"),
        (
            (
                "trial",
                json!({"action":"search","search":{"condition":"melanoma","limit":1},
            "limit":2,"status":"RECRUITING"}),
            ),
            "RECRUITING",
        ),
    ] {
        let Became::Offered(_, steps) = row(&world, &call) else {
            panic!("no calls offered: {}", call.1);
        };
        assert_eq!(steps.len(), 2, "{}", call.1);
        assert!(
            steps.iter().all(|args| args
                .iter()
                .any(|word| word.as_encoded_bytes() == kept.as_bytes())),
            "{} lost {kept}: {steps:?}",
            call.1
        );
    }
}
