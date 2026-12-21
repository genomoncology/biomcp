//! Find the type declarations, fields and imports in tokenized Rust source.

/// Macros that declare an enum of spellings, or the text form of a declared type.
const NAMING_MACROS: &[&str] = &["wire_enum", "native_enum", "canonical_enum", "text_value"];
const NOT_NAMES: &[&str] = &["_", "as", "const", "dyn", "fn", "for", "impl", "mut"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    Struct,
    Enum,
    Alias,
    MacroEnum,
}

#[derive(Debug)]
pub(super) struct Declared {
    /// The type's name; `NAME!` for the fields a local macro gives each type it declares.
    pub(super) name: String,
    pub(super) form: Form,
    /// Plain `pub`; `pub(crate)` and the like are not public.
    pub(super) public: bool,
    pub(super) generics: Vec<String>,
    /// Each field with the tokens of its type. A field is named `field`, or by position for a
    /// tuple struct or alias, or `Variant.field` in an enum, or `argN` for a type a macro call passes.
    pub(super) fields: Vec<(String, Vec<String>)>,
}

/// A local macro that declares a type named by one of its arguments.
#[derive(Debug)]
pub(super) struct Declaring {
    pub(super) crate_name: &'static str,
    /// The file under `src` that defines the macro; a call there prefers this definition.
    pub(super) file: &'static str,
    pub(super) name: &'static str,
    /// Positions of the arguments that name a declared type.
    pub(super) names: &'static [usize],
    /// Positions of the arguments that pass types or fields into the last declared type.
    pub(super) held: &'static [usize],
    /// Whether every argument after the last held one is held too.
    pub(super) rest: bool,
}

/// Every type declared at module level, in a `macro_rules!` body, inside any other macro call,
/// or by a call of a `known` declaring macro. Items under `#[cfg(test)]` and items inside
/// function bodies are not product types.
pub(super) fn declarations(
    tokens: &[String],
    file: &str,
    known: &[&'static Declaring],
) -> Vec<Declared> {
    let mut scan = Scan {
        tokens,
        file,
        known,
        found: Vec::new(),
    };
    scan.items(0, tokens.len());
    scan.found
}

/// Type names a file imports from one of `crates`.
pub(super) fn imported<'a>(
    tokens: &'a [String],
    crates: &'a [&str],
) -> impl Iterator<Item = String> + 'a {
    tokens
        .iter()
        .enumerate()
        .filter(move |(index, token)| *token == "use" && crates.contains(&at(tokens, index + 1)))
        .flat_map(move |(index, _)| {
            tokens
                .iter()
                .skip(index)
                .take_while(|token| *token != ";")
                .filter(|token| token.starts_with(|first: char| first.is_ascii_uppercase()))
                .cloned()
        })
}

/// Each path a type names, as its first and last segment: `Option<biodata::Gene>` names
/// `Option` and `biodata::Gene`. Lifetimes and macro variables name nothing.
pub(super) fn leaves(kind: &[String]) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut index = 0;
    while index < kind.len() {
        let first = at(kind, index);
        let unnamed = index > 0 && matches!(at(kind, index - 1), "'" | "$");
        if !word(first) || NOT_NAMES.contains(&first) || unnamed {
            index += 1;
            continue;
        }
        let mut last = index;
        while at(kind, last + 1) == ":" && at(kind, last + 2) == ":" && word(at(kind, last + 3)) {
            last += 3;
        }
        found.push((first.to_owned(), at(kind, last).to_owned()));
        index = last + 1;
    }
    found
}

fn at(tokens: &[String], index: usize) -> &str {
    tokens.get(index).map_or("", String::as_str)
}

fn word(token: &str) -> bool {
    token.starts_with(|first: char| first.is_alphabetic() || first == '_')
}

/// The index after the group that opens at `open`.
fn close(tokens: &[String], open: usize) -> usize {
    let closer = match at(tokens, open) {
        "(" => ")",
        "[" => "]",
        "{" => "}",
        _ => return open + 1,
    };
    let mut depth = 0_usize;
    for (index, token) in tokens.iter().enumerate().skip(open) {
        if token == at(tokens, open) {
            depth += 1;
        } else if token == closer {
            depth -= 1;
            if depth == 0 {
                return index + 1;
            }
        }
    }
    tokens.len()
}

/// The tokens inside the group that opens at `open`.
fn inside(tokens: &[String], open: usize) -> &[String] {
    let after = close(tokens, open);
    tokens
        .get(open + 1..after.saturating_sub(1))
        .unwrap_or_default()
}

/// Split a list at its top-level commas.
fn parts(tokens: &[String]) -> Vec<&[String]> {
    let mut depth = 0_usize;
    let mut start = 0;
    let mut found = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        match token.as_str() {
            "(" | "[" | "{" | "<" => depth += 1,
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            ">" if index == 0 || at(tokens, index - 1) != "-" => depth = depth.saturating_sub(1),
            "," if depth == 0 => {
                found.extend(tokens.get(start..index));
                start = index + 1;
            }
            _ => {}
        }
    }
    found.extend(tokens.get(start..).filter(|rest| !rest.is_empty()));
    found
}

/// A field, variant or argument without its attributes and visibility.
fn bare(field: &[String]) -> &[String] {
    let mut index = 0;
    while at(field, index) == "#" {
        index = close(field, index + 1);
    }
    if at(field, index) == "pub" {
        index += 1;
        if at(field, index) == "(" {
            index = close(field, index);
        }
    }
    // A raw name such as `r#type` is the name without its marker.
    if at(field, index) == "r" && at(field, index + 1) == "#" && word(at(field, index + 2)) {
        index += 2;
    }
    field.get(index..).unwrap_or_default()
}

type Fields = Vec<(String, Vec<String>)>;

/// The `name: Type` fields of a list.
fn named(list: &[String], prefix: &str, fields: &mut Fields) {
    for part in parts(list) {
        if let [name, colon, kind @ ..] = bare(part)
            && colon == ":"
            && word(name)
            && at(kind, 0) != ":"
        {
            fields.push((format!("{prefix}{name}"), kind.to_vec()));
        }
    }
}

/// The fields of a list of types, named by position.
fn positional(list: &[String], prefix: &str, fields: &mut Fields) {
    for (position, part) in parts(list).into_iter().enumerate() {
        fields.push((format!("{prefix}{position}"), bare(part).to_vec()));
    }
}

/// The fields of the struct or enum whose body opens at `body`.
fn body_fields(tokens: &[String], body: usize, form: Form) -> Fields {
    let mut fields = Vec::new();
    let list = inside(tokens, body);
    match (form, at(tokens, body)) {
        (Form::Struct, "{") => named(list, "", &mut fields),
        (Form::Struct, "(") => positional(list, "", &mut fields),
        (Form::Enum, "{") => {
            for part in parts(list) {
                let variant = bare(part);
                let prefix = format!("{}.", at(variant, 0));
                match at(variant, 1) {
                    _ if !word(at(variant, 0)) => {}
                    "{" => named(inside(variant, 1), &prefix, &mut fields),
                    "(" => positional(inside(variant, 1), &prefix, &mut fields),
                    _ => {}
                }
            }
        }
        _ => {}
    }
    fields
}

/// The type parameters declared at `open`, and the index after them.
fn generics(tokens: &[String], open: usize) -> (Vec<String>, usize) {
    let mut names = Vec::new();
    if at(tokens, open) != "<" {
        return (names, open);
    }
    let mut depth = 0_usize;
    for (index, token) in tokens.iter().enumerate().skip(open) {
        match token.as_str() {
            "<" => depth += 1,
            ">" if at(tokens, index - 1) != "-" => {
                depth -= 1;
                if depth == 0 {
                    return (names, index + 1);
                }
            }
            name if depth == 1 && word(name) && matches!(at(tokens, index - 1), "<" | ",") => {
                names.push(name.to_owned());
            }
            _ => {}
        }
    }
    (names, tokens.len())
}

/// What one argument of a declaring macro passes into the type: a group of fields, one
/// field, or a type. A lone lower-case word selects a rule of the macro and holds nothing.
fn held(argument: &[String], position: usize, fields: &mut Fields) {
    let argument = bare(argument);
    let grouped = matches!(at(argument, 0), "[" | "{") && close(argument, 0) == argument.len();
    let mode = argument.len() == 1 && at(argument, 0).starts_with(char::is_lowercase);
    if grouped {
        named(inside(argument, 0), "", fields);
    } else if at(argument, 1) == ":" && at(argument, 2) != ":" && word(at(argument, 0)) {
        named(argument, "", fields);
    } else if !leaves(argument).is_empty() && !mode {
        fields.push((format!("arg{position}"), argument.to_vec()));
    }
}

struct Scan<'a> {
    tokens: &'a [String],
    file: &'a str,
    known: &'a [&'static Declaring],
    found: Vec<Declared>,
}

impl<'a> Scan<'a> {
    fn at(&self, index: usize) -> &'a str {
        at(self.tokens, index)
    }

    fn push(
        &mut self,
        name: &str,
        form: Form,
        public: bool,
        generics: Vec<String>,
        fields: Fields,
    ) {
        self.found.push(Declared {
            name: name.to_owned(),
            form,
            public,
            generics,
            fields,
        });
    }

    /// The declaring macro a call names: the one this file defines, else the crate's.
    fn declaring(&self, name: &str) -> Option<&'static Declaring> {
        let mut named = self.known.iter().filter(|known| known.name == name);
        let own = named.clone().find(|known| known.file == self.file);
        own.or_else(|| named.next()).copied()
    }

    fn items(&mut self, mut index: usize, end: usize) {
        while index < end {
            let mut test = false;
            while self.at(index) == "#" {
                let open = index + if self.at(index + 1) == "!" { 2 } else { 1 };
                let after = close(self.tokens, open);
                let attribute = self.tokens.get(open..after);
                test |=
                    attribute.is_some_and(|tokens| tokens == ["[", "cfg", "(", "test", ")", "]"]);
                index = after;
            }
            let mut public = false;
            if self.at(index) == "pub" {
                index += 1;
                public = self.at(index) != "(";
                if !public {
                    index = close(self.tokens, index);
                }
            }
            let kept = self.found.len();
            index = self.item(index, end, public).max(index + 1);
            if test {
                self.found.truncate(kept);
            }
        }
    }

    /// Read one item that starts at `index`, and return the index after it.
    fn item(&mut self, index: usize, end: usize, public: bool) -> usize {
        let name = self.at(index + 1).to_owned();
        match self.at(index) {
            "struct" | "enum" | "union" if word(&name) => self.declared(index, end, public),
            "type" if word(&name) => {
                let semicolon = (index..end)
                    .find(|at_index| self.at(*at_index) == ";")
                    .unwrap_or(end);
                let equals = (index..semicolon).find(|at_index| self.at(*at_index) == "=");
                let kind = equals.and_then(|equals| self.tokens.get(equals + 1..semicolon));
                let fields = vec![("0".to_owned(), kind.unwrap_or_default().to_vec())];
                self.push(&name, Form::Alias, public, Vec::new(), fields);
                semicolon + 1
            }
            "mod" if self.at(index + 2) == "{" => {
                let after = close(self.tokens, index + 2);
                self.items(index + 3, after.saturating_sub(1));
                after
            }
            _ => self.invoked(index, end),
        }
    }

    /// Read a macro call or definition, or skip any other item.
    fn invoked(&mut self, index: usize, end: usize) -> usize {
        let mut name = index;
        while word(self.at(name)) && self.at(name + 1) == ":" && self.at(name + 2) == ":" {
            name += 3;
        }
        let rules = self.at(name) == "macro_rules";
        let open = name + if rules { 3 } else { 2 };
        if word(self.at(name))
            && self.at(name + 1) == "!"
            && matches!(self.at(open), "(" | "[" | "{")
        {
            let after = close(self.tokens, open);
            if rules {
                self.rules(name + 2, open + 1, after.saturating_sub(1));
            } else if NAMING_MACROS.contains(&self.at(name)) {
                self.named_by_macro(name);
            } else if let Some(declaring) = self.declaring(self.at(name)) {
                self.call(declaring, open, None);
            } else {
                // A call may wrap items whatever its brackets, as `fetch!( pub struct .. )` does.
                self.items(open + 1, after.saturating_sub(1));
            }
            return after + usize::from(self.at(after) == ";");
        }
        let mut index = index;
        while index < end {
            match self.at(index) {
                ";" => return index + 1,
                "{" => return close(self.tokens, index),
                "(" | "[" => index = close(self.tokens, index),
                _ => index += 1,
            }
        }
        end
    }

    /// Read a call of a declaring macro whose arguments open at `open`. A call inside a
    /// macro's definition adds to its `template`; any other call declares types. Returns
    /// whether the call names a type by a macro variable, so the calling macro declares it.
    fn call(&mut self, declaring: &Declaring, open: usize, template: Option<&mut Fields>) -> bool {
        let arguments = parts(inside(self.tokens, open));
        let last = declaring.held.iter().max().copied();
        let mut fields = Vec::new();
        for (position, argument) in arguments.iter().enumerate() {
            let rest = declaring.rest && last.is_some_and(|last| position > last);
            if declaring.held.contains(&position) || rest {
                held(argument, position, &mut fields);
            }
        }
        let mut named = declaring
            .names
            .iter()
            .filter_map(|position| arguments.get(*position))
            .map(|argument| at(bare(argument), 0));
        if let Some(template) = template {
            template.extend(fields);
            return named.any(|name| name == "$");
        }
        let names: Vec<&str> = named.filter(|name| word(name)).collect();
        for (index, name) in names.iter().enumerate() {
            let fields = if index + 1 == names.len() {
                std::mem::take(&mut fields)
            } else {
                Vec::new()
            };
            self.push(name, Form::Struct, false, Vec::new(), fields);
        }
        false
    }

    /// A `macro_rules!` body is not items: take each type it names outright, and gather as
    /// `NAME!` the fields it gives the types that its arguments name, whether it declares
    /// them itself or passes the name on to a declaring macro.
    fn rules(&mut self, name: usize, start: usize, end: usize) {
        let mut template = Vec::new();
        let (mut declares, mut public) = (false, false);
        for index in start..end {
            let keyword = self.at(index).to_owned();
            let next = self.at(index + 1).to_owned();
            let exported = index > 0 && self.at(index - 1) == "pub";
            // The name is written outright, or built from an argument: `$name`, or pasted
            // together as `[<$name Row>]`.
            if matches!(keyword.as_str(), "struct" | "enum")
                && (word(&next) || matches!(next.as_str(), "$" | "["))
            {
                let form = if keyword == "enum" {
                    Form::Enum
                } else {
                    Form::Struct
                };
                let by_argument = !word(&next);
                let named = match next.as_str() {
                    "$" => index + 3,
                    "[" => close(self.tokens, index + 1),
                    _ => index + 2,
                };
                let (generics, mut body) = generics(self.tokens, named);
                while body < end && !matches!(self.at(body), "{" | "(" | ";") {
                    body += 1;
                }
                let fields = body_fields(self.tokens, body, form);
                if by_argument {
                    declares = true;
                    public |= exported;
                    template.extend(fields);
                } else {
                    self.push(&next, form, exported, generics, fields);
                }
            } else if NAMING_MACROS.contains(&keyword.as_str()) && next == "!" {
                declares |= self.named_by_macro(index);
            } else if next == "!"
                && matches!(self.at(index + 2), "(" | "[" | "{")
                && let Some(declaring) = self.declaring(&keyword)
            {
                declares |= self.call(declaring, index + 2, Some(&mut template));
            }
        }
        if declares {
            let name = format!("{}!", self.at(name));
            self.push(&name, Form::Struct, public, Vec::new(), template);
        }
    }

    /// The type a naming macro declares: the first name after its attributes. Returns whether
    /// a macro variable names it, so the macro around the call declares an unseen type.
    fn named_by_macro(&mut self, name: usize) -> bool {
        let mut index = name + 3;
        loop {
            match self.at(index) {
                "#" => index = close(self.tokens, index + 1),
                "described" | "pub" | "enum" => index += 1,
                _ => break,
            }
        }
        let declared = self.at(index).to_owned();
        if declared.starts_with(|first: char| first.is_ascii_uppercase()) {
            let text = self.at(name) == "text_value";
            let form = if text { Form::Enum } else { Form::MacroEnum };
            self.push(&declared, form, true, Vec::new(), Vec::new());
        }
        matches!(declared.as_str(), "$" | "[")
    }

    fn declared(&mut self, index: usize, end: usize, public: bool) -> usize {
        let form = if self.at(index) == "enum" {
            Form::Enum
        } else {
            Form::Struct
        };
        let (generics, mut body) = generics(self.tokens, index + 2);
        while body < end && !matches!(self.at(body), "{" | "(" | ";") {
            body += 1;
        }
        let mut after = close(self.tokens, body);
        let fields = body_fields(self.tokens, body, form);
        if self.at(body) == "(" {
            while after < end && self.at(after) != ";" {
                after += 1;
            }
            after += 1;
        }
        let name = self.at(index + 1).to_owned();
        self.push(&name, form, public, generics, fields);
        after
    }
}
