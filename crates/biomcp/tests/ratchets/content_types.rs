//! Keep publisher content out of core: every type is a listed wrapper or content waiting to move.
//!
//! Content states what a publisher says about a biomedical thing, and belongs in BioData.
//! A wrapper holds BioData values plus what BioMCP adds: the request, status, paging and so on.
#[path = "content_types/proof.rs"]
pub(super) mod proof;
#[path = "content_types/scan.rs"]
mod scan;
use super::{Check, rust_files, source::tokens};
use scan::{Declared, Declaring, Form};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const LISTS: &str = "crates/biomcp/tests/ratchets/content_types";
const TYPES: &str = "crates/biomcp-types/src/";
const ADAPTERS: &str = "crates/biomcp-adapters/src/";
/// Every scanned crate, and whether its non-`pub` types are scanned too. A non-`pub` adapter
/// type is a row of the source's own wire format, which is not listed.
const CRATES: &[(&str, bool)] = &[("biomcp-types", true), ("biomcp-adapters", false)];

const KINDS: &str = "request envelope status paging aggregate source-identity local name-resolution \
                     text-window match section-holder adapter-result";
/// The kinds an enum of spellings may have. A publisher's vocabulary is content.
const VOCABULARY_KINDS: &str = "request status match paging";
/// The only places whose types may be `request`: what the caller typed. Every plain field of
/// such a type is BioMCP's own, so the kind is refused anywhere else, and anywhere under a
/// `response` module whatever the file is called. Each entry is part of a path under the
/// types crate's `src/`.
const REQUEST_PLACES: &str = "/query/ /query.rs /command.rs /selectors.rs /search.rs /get.rs /get/ /input.rs /research.rs \
                              /drug/name_selector.rs /drug/resolved_search.rs /drug/search_name.rs /drug/section_name.rs \
                              /drug/source.rs";
/// The only places whose types may be `local`: this machine's store, keys, health and help.
const LOCAL_PLACES: &str = "/saved/ /response/catalog.rs /response/health.rs /response/help.rs /response/key.rs \
                            /response/pdf.rs /response/store.rs /response/usage.rs";

/// Each pending list and its size: field exceptions that hold a publisher's value, each list
/// emptied by one closing ticket (C2 to C5 in sdlc/records/2026-12-12-closing-classification.md).
/// A list only shrinks. Never raise a number or add a list, and lower a list's number to 0 in
/// the change that empties it. A family's list may go once its number is 0.
const PENDING: &[(&str, usize)] = &[
    // Empty; kept because scripts/test_check_paths.py names its file.
    ("a_adverse_events", 0),
    // C2: drug replies hold BioData for their last publisher fields.
    ("z2_drug", 0),
    // C3: publisher release dates, versions, timestamps and record IDs.
    ("z3_release", 0),
    // C4: count keys and trial documents.
    ("z4_count_trial", 0),
    // C5: variant normalization, author lists, paragraph text, supplement sheets and helpers.
    ("z5_variant_author", 0),
];

/// Wrappers that are looked through to the types they hold.
const CONTAINERS: &str = "Option Box Vec Section Capped Mapped BTreeMap BTreeSet PhantomData";
/// Values that say nothing about who owns them; the field's name decides.
const PLAIN: &str = "bool char u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64 String str Text Markdown \
                     SourceText FiniteNumber";
/// Names of plain fields that are a consumer's concern in any wrapper. Keep this list short.
const CONSUMER_WORDS: &str = "offset total returned index count fetched acquired page next hint notice note source_query \
                              path bytes sha256 text url limit next_offset truncated complete snapshot pool cursor query input";
/// Crates whose types a wrapper may hold: BioData, and the transport that carries no content.
const OUTSIDE: &[&str] = &["biodata", "biomcp_fetch", "biomcp_decode"];

/// Local macros that declare a type named by an argument. The scan reads the names and the
/// passed fields from each call; a macro that declares such a type and is not here fails.
const DECLARING: &[Declaring] = &[
    declaring("biomcp-types", "response_page.rs", "page", &[1], &[2], true),
    declaring(
        "biomcp-types",
        "phenotype/mod.rs",
        "associations",
        &[0],
        &[],
        false,
    ),
    declaring(
        "biomcp-types",
        "response/error/literals.rs",
        "singleton",
        &[0],
        &[],
        false,
    ),
    declaring(
        "biomcp-types",
        "author/response.rs",
        "papers",
        &[0],
        &[1],
        false,
    ),
    declaring(
        "biomcp-types",
        "protein/query/relation.rs",
        "relation",
        &[0, 1],
        &[3],
        false,
    ),
    declaring(
        "biomcp-types",
        "query/disease/source.rs",
        "selector",
        &[0],
        &[],
        false,
    ),
    declaring(
        "biomcp-types",
        "query/pathway/relation.rs",
        "fields",
        &[0],
        &[3],
        true,
    ),
    declaring(
        "biomcp-types",
        "query/pathway/relation.rs",
        "relation",
        &[0],
        &[],
        false,
    ),
    declaring(
        "biomcp-types",
        "pgx/response.rs",
        "collection",
        &[0],
        &[1, 2, 3],
        false,
    ),
    declaring(
        "biomcp-types",
        "adverse_event/response.rs",
        "section",
        &[0],
        &[1],
        false,
    ),
    declaring(
        "biomcp-adapters",
        "pgx_sources.rs",
        "pgx_row",
        &[0],
        &[],
        false,
    ),
    declaring(
        "biomcp-adapters",
        "faers/detail_raw.rs",
        "strings",
        &[0],
        &[],
        false,
    ),
];

const fn declaring(
    crate_name: &'static str,
    file: &'static str,
    name: &'static str,
    names: &'static [usize],
    held: &'static [usize],
    rest: bool,
) -> Declaring {
    Declaring {
        crate_name,
        file,
        name,
        names,
        held,
        rest,
    }
}

const MOVE: &str =
    "declare this content in BioData, or list it as a wrapper with a kind and a reason";

fn among(list: &str, word: &str) -> bool {
    list.split_whitespace().any(|listed| listed == word)
}

/// Whether `kind` is one a type in this file may claim so that its plain fields are its own.
fn own(key: &str, kind: &str) -> bool {
    let places = match kind {
        "request" => REQUEST_PLACES,
        "local" => LOCAL_PLACES,
        _ => return false,
    };
    let file = key.split("::").next().unwrap_or_default();
    file.strip_prefix(TYPES).is_some_and(|file| {
        let file = format!("/{file}");
        let reply = kind == "request" && file.contains("/response");
        !reply && places.split_whitespace().any(|place| file.contains(place))
    })
}

pub(super) fn check(root: &Path) -> Check {
    check_with(root, PENDING)
}

fn check_with(root: &Path, pending: &[(&str, usize)]) -> Check {
    let mut scanned = Scanned::read(root)?;
    let mut lists = Lists::read(root, pending)?;
    let mut failures = std::mem::take(&mut scanned.failures);
    failures.append(&mut lists.failures);
    failures.extend(listing(&scanned, &lists));
    failures.extend(fields(&scanned, &lists));
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n").into())
    }
}

#[derive(Default)]
struct Scanned {
    /// `crates/NAME/src/FILE.rs::Type` with each declaration of that name in the file.
    types: BTreeMap<String, Vec<Declared>>,
    /// Type names imported from an `OUTSIDE` crate.
    outside: BTreeSet<String>,
    /// Adapter types that are not `pub`.
    rows: BTreeSet<String>,
    failures: Vec<String>,
}

impl Scanned {
    fn read(root: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut scanned = Self::default();
        for (name, every) in CRATES {
            let known: Vec<&'static Declaring> = DECLARING
                .iter()
                .filter(|known| known.crate_name == *name)
                .collect();
            let source = format!("crates/{name}/src/");
            for path in rust_files(&root.join(&source))? {
                let file = path
                    .strip_prefix(root)?
                    .to_string_lossy()
                    .replace('\\', "/");
                let inner = file.strip_prefix(&source).unwrap_or_default();
                let tokens = tokens(&fs::read_to_string(&path)?);
                scanned.outside.extend(scan::imported(&tokens, OUTSIDE));
                for declared in scan::declarations(&tokens, inner, &known) {
                    let key = format!("{file}::{}", declared.name);
                    let unknown = declared.name.strip_suffix('!').is_some_and(|name| {
                        !known
                            .iter()
                            .any(|known| known.name == name && known.file == inner)
                    });
                    if unknown {
                        scanned.failures.push(format!(
                            "{key}: this macro declares a type that one of its arguments names, so the scan cannot see \
                             its types: declare them outright, or add the macro to DECLARING in {LISTS}.rs with the \
                             positions of the arguments that name the type and pass its fields"
                        ));
                    }
                    if *every || declared.public && declared.form != Form::Alias {
                        scanned.types.entry(key).or_default().push(declared);
                    } else {
                        scanned.rows.insert(declared.name);
                    }
                }
            }
        }
        Ok(scanned)
    }
}

#[derive(Default)]
struct Lists {
    /// Wrapper type to its kind.
    wrappers: BTreeMap<String, String>,
    /// Each excused `Type.field`, with the file that excuses it.
    exceptions: BTreeMap<String, String>,
    /// Pending content type to its family.
    pending: BTreeMap<String, String>,
    failures: Vec<String>,
}

/// Whether a list line names a field of a type and not the type.
fn field(key: &str) -> bool {
    key.rsplit_once("::")
        .is_some_and(|(_, name)| name.contains('.'))
}

impl Lists {
    fn read(root: &Path, pending: &[(&str, usize)]) -> Result<Self, Box<dyn std::error::Error>> {
        let mut lists = Self::default();
        let folder = root.join(LISTS);
        let text = text(&folder.join("wrappers.txt"))?;
        lists.sorted("wrappers.txt", text.lines());
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            let parts: Vec<&str> = line.split(" | ").collect();
            match parts.as_slice() {
                [key, kind, reason] if among(KINDS, kind) && !field(key) && !reason.trim().is_empty() => {
                    if matches!(*kind, "request" | "local") && !own(key, kind) {
                        lists.failures.push(format!(
                            "{key}: the kind `{kind}` is honored only for types under these parts of the types crate, \
                             because it excuses every plain field: request: {REQUEST_PLACES}, never under \
                             `response`; local: {LOCAL_PLACES}. Give this type another kind, or {MOVE}"
                        ));
                    }
                    if lists.wrappers.insert((*key).to_owned(), (*kind).to_owned()).is_some() {
                        lists.failures.push(format!("{key}: listed twice in {LISTS}/wrappers.txt: keep one line"));
                    }
                }
                [key, reason] if field(key) && !reason.trim().is_empty() && !reason.starts_with("seeded") => {
                    lists.exceptions.insert((*key).to_owned(), "wrappers.txt".to_owned());
                }
                _ => lists.failures.push(format!(
                    "{LISTS}/wrappers.txt: cannot read `{line}`: write `crates/NAME/src/FILE.rs::Type | KIND | REASON` \
                     with a kind from ({KINDS}), or `crates/NAME/src/FILE.rs::Type.field | REASON` with a reason of \
                     its own, never `seeded`"
                )),
            }
        }
        lists.pending(&folder.join("pending"), pending)?;
        Ok(lists)
    }

    fn pending(&mut self, folder: &Path, families: &[(&str, usize)]) -> Check {
        if folder.exists() {
            for entry in fs::read_dir(folder)? {
                let name = entry?.file_name().to_string_lossy().into_owned();
                let family = name.strip_suffix(".txt").unwrap_or_default();
                if !families.iter().any(|(known, _)| *known == family) {
                    self.failures.push(format!(
                        "{LISTS}/pending/{name}: not a family's pending list: no new family of content starts in core; {MOVE}"
                    ));
                }
            }
        }
        for (family, start) in families {
            let file = format!("pending/{family}.txt");
            let text = text(&folder.join(format!("{family}.txt")))?;
            let mut lines = text.lines();
            let stated = lines.next().and_then(|line| line.strip_prefix("max: "));
            let maximum = stated.and_then(|number| number.parse::<usize>().ok());
            if maximum.is_none() && !text.is_empty() {
                self.failures
                    .push(format!("{LISTS}/{file}: the first line must be `max: N`"));
            }
            self.sorted(&file, lines.clone());
            let count = lines.clone().count();
            let maximum = maximum.unwrap_or(count);
            if count != maximum {
                self.failures.push(format!(
                    "{LISTS}/{file}: lists {count} lines but says `max: {maximum}`: set the first line to `max: {count}`"
                ));
            }
            if maximum > *start || count == 0 && *start != 0 {
                self.failures.push(format!(
                    "{LISTS}/{file}: lists {count} lines with `max: {maximum}`, and PENDING in {LISTS}.rs allows {start}: \
                     a pending list only shrinks, so never raise either number; {MOVE}. When the list is empty, set \
                     this family's number in PENDING to 0 in the same change"
                ));
            }
            for key in lines {
                let taken = if field(key) {
                    self.exceptions.insert(key.to_owned(), file.clone())
                } else {
                    self.pending.insert(key.to_owned(), (*family).to_owned())
                };
                if taken.is_some() {
                    self.failures.push(format!(
                        "{key}: listed twice; keep the line in {LISTS}/{file} only"
                    ));
                }
            }
        }
        Ok(())
    }

    /// Lists stay sorted with one item per line, so parallel edits merge line by line.
    fn sorted<'a>(&mut self, file: &str, lines: impl Iterator<Item = &'a str>) {
        let lines: Vec<&str> = lines.collect();
        for pair in lines.windows(2) {
            if let [before, after] = pair
                && before >= after
            {
                self.failures.push(format!(
                    "{LISTS}/{file}: `{after}` is out of order or repeated: keep the lines sorted, one item each"
                ));
            }
        }
    }
}

fn text(path: &Path) -> Result<String, std::io::Error> {
    if path.exists() {
        fs::read_to_string(path)
    } else {
        Ok(String::new())
    }
}

/// Every scanned type is on exactly one list, and every listed type still exists.
fn listing(scanned: &Scanned, lists: &Lists) -> Vec<String> {
    let mut failures = Vec::new();
    for key in scanned.types.keys() {
        match (lists.wrappers.contains_key(key), lists.pending.get(key)) {
            (false, None) => failures.push(format!(
                "{key}: this type is on no content-type list: {MOVE}, as a line \
                 `{key} | KIND | REASON` in {LISTS}/wrappers.txt, where KIND is one of ({KINDS})"
            )),
            (true, Some(family)) => failures.push(format!(
                "{key}: listed in both wrappers.txt and pending/{family}.txt: keep one line"
            )),
            _ => {}
        }
    }
    for key in lists
        .wrappers
        .keys()
        .filter(|key| !scanned.types.contains_key(*key))
    {
        failures.push(format!(
            "{key}: listed in {LISTS}/wrappers.txt but no longer declared: delete its line"
        ));
    }
    for (key, family) in &lists.pending {
        if !scanned.types.contains_key(key) {
            failures.push(format!(
                "{key}: listed in {LISTS}/pending/{family}.txt but no longer declared: delete its line and lower `max`"
            ));
        }
    }
    failures
}

/// No listed wrapper hides content in a field, and no exception outlives its field.
fn fields(scanned: &Scanned, lists: &Lists) -> Vec<String> {
    let listed: BTreeSet<&str> = lists
        .wrappers
        .keys()
        .chain(lists.pending.keys())
        .filter_map(|key| key.rsplit_once("::"))
        .map(|(_, name)| name)
        .collect();
    let mut failures = Vec::new();
    let mut used = BTreeSet::new();
    for (key, kind) in &lists.wrappers {
        for declared in scanned.types.get(key).into_iter().flatten() {
            if declared.form == Form::MacroEnum && !among(VOCABULARY_KINDS, kind) {
                failures.push(format!(
                    "{key}: an enum of spellings is listed as `{kind}`: BioMCP's own vocabulary is one of \
                     ({VOCABULARY_KINDS}); a publisher's vocabulary is content, so declare it in BioData"
                ));
            }
            for (field, held) in &declared.fields {
                let name = field.rsplit('.').next().unwrap_or_default();
                let found = scan::leaves(held).into_iter().find_map(|(first, last)| {
                    // `T::Query` is whatever a type `T` declares, and that type is listed where
                    // it is declared, so a generic's associated type is the wrapper's own.
                    let own_type = declared.generics.contains(&first)
                        || declared.generics.contains(&last)
                        || among(CONTAINERS, &last);
                    let known = OUTSIDE.contains(&first.as_str())
                        || listed.contains(last.as_str())
                        || scanned.outside.contains(&last)
                        || key.starts_with(ADAPTERS) && scanned.rows.contains(&last);
                    if among(PLAIN, &last) || last.starts_with("NonZero") {
                        let named = own(key, kind) || among(CONSUMER_WORDS, name);
                        (!named).then(|| format!("holds a plain `{last}` under a name that is not a consumer's concern"))
                    } else {
                        let unplaced = !own_type && !known;
                        unplaced.then(|| format!("holds `{last}`, which is not BioData, a listed wrapper or pending content"))
                    }
                });
                let exception = format!("{key}.{field}");
                if lists.exceptions.contains_key(&exception) && found.is_some() {
                    used.insert(exception);
                } else if let Some(found) = found {
                    failures.push(format!(
                        "{exception}: a `{kind}` wrapper {found}: if a publisher states this value, declare it in BioData \
                         and hold the BioData type here; if BioMCP adds it, add the line `{exception} | REASON` to {LISTS}/wrappers.txt"
                    ));
                }
            }
        }
    }
    for (exception, file) in &lists.exceptions {
        if !used.contains(exception) {
            failures.push(format!(
                "{exception}: this field exception in {LISTS}/{file} is no longer needed: delete its line"
            ));
        }
    }
    failures
}
