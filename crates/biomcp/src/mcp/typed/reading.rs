//! Read a refused call that can mean only one other call (1682).
//!
//! The ordinary way has refused the call before it comes here. A reading keeps every value the
//! caller sent: one that would drop, overwrite or choose between two of them is no reading. An
//! option without a value was not sent, so it decides nothing. What comes out is still only a
//! proposal, which `super::settled` checks like a call that was sent.
//! Every row and rule here comes from a call an agent sent.
use super::{arguments::unset, forms};
use crate::grammar::paging;
use biomcp_types::ErrorMessage;
use serde_json::{Map, Value, json};

#[cfg(test)]
#[path = "reading_tests.rs"]
mod tests;

pub(super) type Fields = Map<String, Value>;
pub(super) type Placed = [(&'static str, &'static str, &'static str)];

/// Another name callers give one command's option.
const SECOND_NAMES: [(&str, &str, &str); 9] = [
    ("search_trial", "drug", "intervention"),
    ("get_gene", "symbol", "id"),
    ("get_protein", "gene", "id"),
    ("protein_features", "id", "accession"),
    ("protein_isoforms", "id", "accession"),
    ("protein_domains", "id", "accession"),
    ("protein_complexes", "id", "accession"),
    ("protein_structures", "id", "accession"),
    ("protein_sequence", "id", "isoform"),
];

/// Commands that read one protein, and the option that names it. A gene names it too when it
/// leads to one reviewed human accession, which only the sources can tell.
const ONE_PROTEIN: [(&str, &str); 7] = [
    ("protein_features", "accession"),
    ("protein_isoforms", "accession"),
    ("protein_domains", "accession"),
    ("protein_complexes", "accession"),
    ("protein_complex_members", "accession"),
    ("protein_structures", "accession"),
    ("protein_sequence", "isoform"),
];

/// The states of the United States, and DC. Only these are read as a trial site's `state`: any
/// other word, such as `open`, could as well be the state a trial is in. The registry lists
/// Puerto Rico as a country, so it has no sites there as a state.
const STATES: [(&str, &str); 51] = [
    ("AL", "Alabama"),
    ("AK", "Alaska"),
    ("AZ", "Arizona"),
    ("AR", "Arkansas"),
    ("CA", "California"),
    ("CO", "Colorado"),
    ("CT", "Connecticut"),
    ("DE", "Delaware"),
    ("DC", "District of Columbia"),
    ("FL", "Florida"),
    ("GA", "Georgia"),
    ("HI", "Hawaii"),
    ("ID", "Idaho"),
    ("IL", "Illinois"),
    ("IN", "Indiana"),
    ("IA", "Iowa"),
    ("KS", "Kansas"),
    ("KY", "Kentucky"),
    ("LA", "Louisiana"),
    ("ME", "Maine"),
    ("MD", "Maryland"),
    ("MA", "Massachusetts"),
    ("MI", "Michigan"),
    ("MN", "Minnesota"),
    ("MS", "Mississippi"),
    ("MO", "Missouri"),
    ("MT", "Montana"),
    ("NE", "Nebraska"),
    ("NV", "Nevada"),
    ("NH", "New Hampshire"),
    ("NJ", "New Jersey"),
    ("NM", "New Mexico"),
    ("NY", "New York"),
    ("NC", "North Carolina"),
    ("ND", "North Dakota"),
    ("OH", "Ohio"),
    ("OK", "Oklahoma"),
    ("OR", "Oregon"),
    ("PA", "Pennsylvania"),
    ("RI", "Rhode Island"),
    ("SC", "South Carolina"),
    ("SD", "South Dakota"),
    ("TN", "Tennessee"),
    ("TX", "Texas"),
    ("UT", "Utah"),
    ("VT", "Vermont"),
    ("VA", "Virginia"),
    ("WA", "Washington"),
    ("WV", "West Virginia"),
    ("WI", "Wisconsin"),
    ("WY", "Wyoming"),
];

/// The registry's name for the country of `STATES`.
const UNITED_STATES: &str = "United States";

/// A call in the form that would have been right.
#[derive(Clone)]
pub(super) struct Reading {
    pub(super) action: &'static str,
    pub(super) fields: Fields,
    /// A gene standing where this option takes an accession, until the sources name it.
    pub(super) gene: Option<(String, &'static str)>,
}

/// Why a call was not read: it could mean each of these calls.
pub(super) struct Several {
    pub(super) argument: String,
    pub(super) valid: Vec<String>,
    pub(super) cause: ErrorMessage,
    pub(super) calls: Vec<Fields>,
    /// Whether the caller sent something that only one of the calls holds, so that the calls
    /// are offered together or not at all.
    pub(super) together: bool,
}

/// One option as the call gives it, under its advertised name.
struct Given {
    name: String,
    /// The last name the caller used for it.
    sent: String,
    /// Each different value.
    values: Vec<Value>,
}

/// The call as read; none when it has no single reading.
pub(super) fn read(placed: &Placed, sent: &Fields) -> Result<Option<Reading>, Several> {
    let Some((action, given)) = shape(placed, sent)? else {
        return Ok(None);
    };
    let Some(command) = Command::of(placed, action) else {
        return Ok(None);
    };
    let Some(options) = gathered(&command, &given) else {
        return Ok(None);
    };
    let mut twice = options.iter().filter(|option| option.values.len() > 1);
    if let Some(option) = twice.next() {
        // Two texts to search for may both be meant, and two field lists are refused as ever.
        if twice.next().is_some() || matches!(option.name.as_str(), "query" | "fields") {
            return Ok(None);
        }
        return Err(Several {
            argument: option.sent.clone(),
            valid: vec![option.name.clone()],
            cause: ErrorMessage::ArgumentRepeated,
            calls: option
                .values
                .iter()
                .map(|value| {
                    let mut values = single(&options);
                    values.insert(option.name.clone(), value.clone());
                    call(action, values)
                })
                .collect(),
            together: true,
        });
    }
    let mut values = single(&options);
    let gene = gene(&command, &mut values);
    if command.name == "search_trial" {
        trial(&mut values);
    }
    source(&command, &mut values);
    Ok(Some(Reading {
        action,
        fields: call(action, values),
        gene,
    }))
}

impl Reading {
    /// The call the reply shows.
    pub(super) fn call(&self, tool: &str) -> Value {
        json!({"name": tool, "arguments": self.fields})
    }

    /// The call for a reply that says it was not read: its gene is back under its own name.
    pub(super) fn unread(&self, tool: &str, why: &str) -> Value {
        let mut fields = self.fields.clone();
        let mut options = Vec::new();
        if let (Some((symbol, option)), Some(Value::Object(values))) =
            (&self.gene, fields.get_mut(self.action))
        {
            *values = std::mem::take(values)
                .into_iter()
                .map(|(name, value)| {
                    if name == *option {
                        return ("gene".to_owned(), json!(symbol));
                    }
                    options.push(match &value {
                        Value::String(text) => format!("{name} {text}"),
                        value => format!("{name} {value}"),
                    });
                    (name, value)
                })
                .collect();
        }
        let with = if options.is_empty() {
            String::new()
        } else {
            format!(" with {}", options.join(", "))
        };
        let reason = format!("{why}, so {tool} {}{with} was not read.", self.action);
        json!({"name": tool, "arguments": fields, "reason": reason})
    }

    /// The same call for a protein the sources named.
    pub(super) fn with_accession(&self, accession: &str) -> Self {
        let mut read = self.clone();
        if let Some((_, option)) = read.gene.take()
            && let Some(values) = read
                .fields
                .get_mut(read.action)
                .and_then(Value::as_object_mut)
        {
            values.insert(option.into(), json!(accession));
        }
        read
    }
}

/// Every option the call gives, or none when one is no option of this command.
fn gathered(command: &Command, given: &[(&String, &Value)]) -> Option<Vec<Given>> {
    let mut options: Vec<Given> = Vec::new();
    for (key, value) in given {
        if empty(value) {
            continue;
        }
        let name = command.option(key)?;
        match options.iter_mut().find(|option| option.name == name) {
            Some(option) => {
                if !option.values.contains(value) {
                    option.values.push((*value).clone());
                    option.sent = (*key).clone();
                } else if option.sent != **key && command.takes(&option.sent) && command.takes(key)
                {
                    // One value under two names the command knows is refused by that command.
                    return None;
                }
            }
            None => options.push(Given {
                name,
                sent: (*key).clone(),
                values: vec![(*value).clone()],
            }),
        }
    }
    Some(options)
}

/// The options by name, each with its first value.
fn single(options: &[Given]) -> Fields {
    options
        .iter()
        .filter_map(|option| Some((option.name.clone(), option.values.first()?.clone())))
        .collect()
}

/// A whole call: `fields` belongs beside the action, every other option inside it.
fn call(action: &str, mut values: Fields) -> Fields {
    let chosen = values.shift_remove("fields");
    let mut fields = Map::from_iter([
        ("action".into(), json!(action)),
        (action.into(), Value::Object(values)),
    ]);
    if let Some(chosen) = chosen {
        fields.insert("fields".into(), chosen);
    }
    fields
}

/// One command's options, by every name it already takes.
struct Command {
    name: &'static str,
    schema: Value,
    input: Value,
    forms: Vec<forms::Form>,
}

impl Command {
    fn of(placed: &Placed, action: &str) -> Option<Self> {
        let (_, command, _) = placed.iter().find(|(name, ..)| *name == action)?;
        Self::new(command)
    }

    fn new(name: &'static str) -> Option<Self> {
        let (verb, _, id) = crate::grammar::command_paths()
            .into_iter()
            .find(|&(verb, entity, _)| super::name(verb, entity) == name)?;
        let schema = super::schema(id).ok()?;
        Some(Self {
            name,
            input: super::arguments::input(&schema),
            forms: forms::forms(verb, &schema),
            schema,
        })
    }

    fn property(&self, key: &str) -> Option<&Value> {
        self.input
            .get("properties")?
            .get(forms::field(&self.forms, key))
    }

    fn takes(&self, key: &str) -> bool {
        self.property(key).is_some()
            || key == "fields"
            || paging::other_name(&self.schema, key).is_some()
            || paging::both(&self.schema) && paging::CANDIDATES.iter().any(|(name, _)| *name == key)
    }

    fn takes_list(&self, key: &str) -> bool {
        self.property(key)
            .and_then(|property| property.get("type"))
            .is_some_and(|kind| {
                kind == "array"
                    || kind
                        .as_array()
                        .is_some_and(|kinds| kinds.contains(&json!("array")))
            })
    }

    fn advertised<'a>(&'a self, key: &'a str) -> &'a str {
        forms::advertised(&self.forms, forms::field(&self.forms, key))
    }

    /// The option another name stands for: a second name, or the plural of a list's name.
    fn second(&self, key: &str) -> Option<String> {
        if self.takes(key) {
            return None;
        }
        let named = |key: &str| {
            SECOND_NAMES
                .iter()
                .find(|(command, second, _)| *command == self.name && *second == key)
                .map(|(.., option)| (*option).to_owned())
        };
        named(key).or_else(|| {
            let one = match key.strip_suffix("ies") {
                Some(stem) => format!("{stem}y"),
                None => key.strip_suffix('s')?.to_owned(),
            };
            let option = named(&one).or_else(|| self.takes(&one).then_some(one))?;
            self.takes_list(&option).then_some(option)
        })
    }

    /// The advertised option a name stands for.
    fn option(&self, key: &str) -> Option<String> {
        if self.takes(key) {
            return Some(self.advertised(key).to_owned());
        }
        if let Some(option) = self.second(key) {
            return Some(self.advertised(&option).to_owned());
        }
        let read = self.name == "search_trial" && matches!(key, "state" | "city")
            || key == "gene" && ONE_PROTEIN.iter().any(|(name, _)| *name == self.name);
        read.then(|| key.to_owned())
    }
}

/// Whether a value says nothing, as clients that fill in every option or action send.
fn empty(value: &Value) -> bool {
    match value {
        Value::Array(items) => items.iter().all(empty),
        Value::Object(values) => values.values().all(empty),
        value => unset(value),
    }
}

type Held<'a> = (&'static str, &'a Value);

/// The one object that says something, or the one empty object where nothing does.
fn one_object<'a>(held: &[Held<'a>]) -> Option<(&'static str, &'a Fields)> {
    let full: Vec<_> = held.iter().filter(|(_, value)| !empty(value)).collect();
    let (action, value) = match full.as_slice() {
        [one] => **one,
        [] => {
            let mut objects = held.iter().filter(|(_, value)| value.is_object());
            let one = objects.next()?;
            objects.next().is_none().then_some(*one)?
        }
        _ => return None,
    };
    Some((action, value.as_object()?))
}

type Shape<'a> = (&'static str, Vec<(&'a String, &'a Value)>);

/// The action, and every option in its object and beside it: from the one object given, from
/// an action that holds it, or from options that only one action takes.
fn shape<'a>(placed: &Placed, sent: &'a Fields) -> Result<Option<Shape<'a>>, Several> {
    let place = |word: &str| {
        placed
            .iter()
            .map(|(action, ..)| *action)
            .find(|action| *action == word)
    };
    // What stands under an action's name, and what stands beside.
    let mut under = Vec::new();
    let mut beside = Vec::new();
    for (key, value) in sent.iter().filter(|(key, _)| *key != "action") {
        match place(key) {
            Some(action) => under.push((action, value)),
            None if !empty(value) => beside.push((key, value)),
            None => {}
        }
    }
    let filled: Vec<_> = under
        .iter()
        .copied()
        .filter(|(_, value)| !empty(value))
        .collect();
    let (action, inside) = match sent.get("action") {
        Some(Value::Object(inner)) if inner.values().any(|value| !unset(value)) => {
            let held: Option<Vec<_>> = inner
                .iter()
                .filter(|(_, value)| value.is_object() || !empty(value))
                .map(|(word, value)| Some((place(word)?, value)))
                .collect();
            match held
                .as_deref()
                .and_then(one_object)
                .filter(|_| filled.is_empty())
            {
                Some((action, values)) => (Some(action), Some(values)),
                None => (None, None),
            }
        }
        // A list or a text in place of the action's object is a mistake, not an option left open.
        Some(Value::String(word))
            if under.iter().any(|(action, value)| {
                action == word && !value.is_object() && !value.is_null()
            }) =>
        {
            (None, None)
        }
        Some(Value::String(word)) if !word.is_empty() => match filled.as_slice() {
            [] => (place(word), None),
            [(action, Value::Object(values))] if action == word => (Some(*action), Some(values)),
            // Another action's object or text would be lost.
            _ => (None, None),
        },
        Some(value) if !empty(value) => (None, None),
        _ if filled.len() > 1 => {
            if filled.iter().any(|(_, value)| !value.is_object()) {
                return Ok(None);
            }
            return Err(which_action(placed, &filled, &beside));
        }
        _ => {
            let named = one_object(&under);
            let options = beside.iter().any(|(key, _)| *key != "fields");
            match named {
                // An empty object beside options is a placeholder, and chooses no action.
                Some((action, values)) if values.values().all(empty) && options => {
                    let only = only_action(placed, &beside)?;
                    (only.filter(|only| *only == action), None)
                }
                Some((action, values)) => (Some(action), Some(values)),
                None if filled.is_empty() => (only_action(placed, &beside)?, None),
                None => (None, None),
            }
        }
    };
    Ok(action.map(|action| {
        let given = inside.into_iter().flatten().chain(beside).collect();
        (action, given)
    }))
}

/// The one action whose options hold every name given.
fn only_action(
    placed: &Placed,
    beside: &[(&String, &Value)],
) -> Result<Option<&'static str>, Several> {
    if !beside.iter().any(|(key, _)| *key != "fields") {
        return Ok(None);
    }
    let fit: Vec<_> = placed
        .iter()
        .map(|(action, ..)| *action)
        .filter(|action| {
            Command::of(placed, action)
                .is_some_and(|command| beside.iter().all(|(key, _)| command.option(key).is_some()))
        })
        .collect();
    let none = json!({});
    match fit.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(*one)),
        many => {
            let many: Vec<_> = many.iter().map(|action| (*action, &none)).collect();
            Err(Several {
                together: false,
                ..which_action(placed, &many, beside)
            })
        }
    }
}

/// The call with each of these actions, every option beside them kept.
fn which_action(
    placed: &Placed,
    actions: &[(&'static str, &Value)],
    beside: &[(&String, &Value)],
) -> Several {
    Several {
        argument: "action".into(),
        valid: placed.iter().map(|(action, ..)| (*action).into()).collect(),
        cause: ErrorMessage::ArgumentMissing,
        calls: actions
            .iter()
            .map(|(action, values)| {
                [
                    ("action".to_owned(), json!(action)),
                    ((*action).to_owned(), (*values).clone()),
                ]
                .into_iter()
                .chain(
                    beside
                        .iter()
                        .map(|(key, value)| ((*key).clone(), (*value).clone())),
                )
                .collect()
            })
            .collect(),
        together: true,
    }
}

/// A gene in place of the accession. It stands in the accession's option until the call runs.
/// Beside an accession it stays where it is, and the call is refused.
fn gene(command: &Command, values: &mut Fields) -> Option<(String, &'static str)> {
    let (_, option) = ONE_PROTEIN.iter().find(|(name, _)| *name == command.name)?;
    let symbol = values
        .get("gene")
        .and_then(one_text)
        .filter(|symbol| symbol.parse::<biodata::GeneSymbol>().is_ok())
        .filter(|_| !values.contains_key(*option))?
        .to_owned();
    values.shift_remove("gene");
    values.insert((*option).into(), json!(symbol));
    Some((symbol, *option))
}

/// One text, alone or in a list of one.
fn one_text(value: &Value) -> Option<&str> {
    match value {
        Value::Array(items) => match items.as_slice() {
            [one] => one.as_str(),
            _ => None,
        },
        value => value.as_str(),
    }
}

/// ClinicalTrials.gov values: a phase in words, either of several statuses, a site's place.
fn trial(values: &mut Fields) {
    if values
        .get("source")
        .is_some_and(|source| one_text(source) != Some("ctgov"))
    {
        return;
    }
    if let Some(phase) = values.get("phase").and_then(one_text).and_then(phase) {
        values.insert("phase".into(), json!(phase));
    }
    // The filter is search text, so it needs that option for itself.
    if values.contains_key("query") {
        return;
    }
    let statuses = values.get("status").and_then(statuses).unwrap_or_default();
    let place = place(values).unwrap_or_default();
    if statuses.is_empty() && place.is_empty() {
        return;
    }
    if !statuses.is_empty() {
        values.shift_remove("status");
    }
    if !place.is_empty() {
        values.shift_remove("state");
        values.shift_remove("city");
    }
    let filter = biomcp_types::registry_filter(&statuses, &place);
    values.insert("query".into(), json!(filter));
}

/// `Phase 3` and `Phase III` as `3`, and `Phase 2/3` as `2/3`.
fn phase(text: &str) -> Option<String> {
    let text = text.trim();
    let number = text
        .get(..5)
        .filter(|word| word.eq_ignore_ascii_case("phase"))
        .and_then(|_| text.get(5..))?
        .trim_start();
    let digits = number
        .split('/')
        .map(|part| match part.trim().to_ascii_uppercase().as_str() {
            "1" | "I" => Some("1"),
            "2" | "II" => Some("2"),
            "3" | "III" => Some("3"),
            "4" | "IV" => Some("4"),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?
        .join("/");
    digits
        .parse::<biomcp_types::PhaseFilter>()
        .ok()
        .map(|_| digits)
}

/// Several statuses, each one the registry's own. A trial has one status, so a list of them
/// can only mean any of them.
fn statuses(value: &Value) -> Option<Vec<biodata::CtgovTrialStatus>> {
    let words: Vec<&str> = match value {
        Value::Array(items) => items.iter().map(Value::as_str).collect::<Option<_>>()?,
        value => value.as_str()?.split(',').collect(),
    };
    let statuses = words
        .iter()
        .map(|word| word.trim().to_ascii_uppercase().parse().ok())
        .collect::<Option<Vec<_>>>()?;
    (statuses.len() > 1).then_some(statuses)
}

/// The city, state and country of one site. A radius or a facility can be another site's, so a
/// place beside one is not read. A state is one of the United States only with that country, for
/// the registry also has a site in Australia whose state is Washington.
fn place(values: &Fields) -> Option<Vec<(&'static str, Vec<String>)>> {
    if ["lat", "lon", "distance", "facility"]
        .iter()
        .any(|option| values.contains_key(*option))
    {
        return None;
    }
    let mut place = Vec::new();
    if let Some(city) = values.get("city") {
        let city = one_text(city)?.trim();
        // `Boston, MA` is no city's name.
        if city.is_empty() || city.contains(',') {
            return None;
        }
        place.push(("LocationCity", vec![city.to_owned()]));
    }
    let state = match values.get("state") {
        Some(state) => {
            let state = one_text(state)?.trim();
            let (_, name) = STATES
                .iter()
                .find(|(code, name)| *code == state || name.eq_ignore_ascii_case(state))?;
            place.push(("LocationState", vec![(*name).to_owned()]));
            true
        }
        None => false,
    };
    if place.is_empty() {
        return None;
    }
    if let Some(country) = values.get("country") {
        // The registry's own label, which the country option reads codes and other names as.
        let country = match country {
            Value::String(_) => json!([country]),
            country => country.clone(),
        };
        let query: biomcp_types::TrialSearch =
            serde_json::from_value(json!({"country": country})).ok()?;
        let countries: Vec<_> = query.country().iter().map(ToString::to_string).collect();
        if state && countries != [UNITED_STATES] {
            return None;
        }
        place.push(("LocationCountry", countries));
    } else if state {
        place.push(("LocationCountry", vec![UNITED_STATES.to_owned()]));
    }
    Some(place)
}

/// A source only one choice fits: Monarch for a disease's genes, and GTR for its own test IDs.
/// A source the caller named, even one of several, is left alone.
fn source(command: &Command, values: &mut Fields) {
    if values.contains_key("source") {
        return;
    }
    let text = |option: &str| values.get(option).and_then(one_text);
    match command.name {
        "get_diagnostic" => {
            let test = text("id").and_then(|id| id.strip_prefix("GTR"));
            if test.is_some_and(|number| {
                number.starts_with(|digit: char| digit.is_ascii_digit())
                    && number.bytes().all(|b| b.is_ascii_digit() || b == b'.')
            }) {
                values.insert("source".into(), json!("gtr"));
            }
        }
        // `ontology` picks where OLS looks, and OLS has no genes. It says nothing more when it
        // only repeats the ID's own ontology.
        "get_disease" if text("section") == Some("genes") => {
            let own = text("id").and_then(|id| Some(id.split_once(':')?.0));
            if own.is_some_and(|own| {
                text("ontology").is_some_and(|ontology| ontology.eq_ignore_ascii_case(own))
            }) {
                values.shift_remove("ontology");
                values.insert("source".into(), json!("monarch"));
            }
        }
        _ => {}
    }
}
