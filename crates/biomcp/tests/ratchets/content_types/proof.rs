//! Plant content in isolated trees and show the content-type guard refuses it.
use super::super::{Check, proof_support::put};
use super::{MOVE, check};

const FILE: &str = "crates/biomcp-types/src/response/planted.rs";
const WRAPPERS: &str = "crates/biomcp/tests/ratchets/content_types/wrappers.txt";
const STRAY: &str = "crates/biomcp/tests/ratchets/content_types/pending/a_adverse_events.txt";
const CONTENT: &str = "pub struct Planted { pub classification: Text }";

/// The failures of a tree that holds these files.
fn failures(files: &[(&str, &str)]) -> Result<String, Box<dyn std::error::Error>> {
    let tree = tempfile::tempdir()?;
    for (path, text) in files {
        put(tree.path(), path, text)?;
    }
    let failures = check(tree.path()).err();
    Ok(failures.map(|error| error.to_string()).unwrap_or_default())
}

fn listed(file: &str, kind: &str) -> String {
    format!("{file}::Planted | {kind} | a planted type\n")
}

/// A new struct holding `classification: Text` fails, listed or not, until the field is
/// excused; so does an enum variant, a publisher's vocabulary, and a claimed `request`.
pub(crate) fn plain_content_fails() -> Check {
    let unlisted = failures(&[(FILE, CONTENT)])?;
    let expected = format!("{FILE}::Planted: this type is on no content-type list: {MOVE}");
    assert!(unlisted.contains(&expected), "{unlisted}");
    // The pending lists are gone, so a file in their old place excuses nothing.
    let pending = format!("max: 1\n{FILE}::Planted\n");
    let stray = failures(&[(FILE, CONTENT), (STRAY, pending.as_str())])?;
    assert!(stray.contains(&expected), "{stray}");
    let holder = listed(FILE, "section-holder");
    let hidden = failures(&[(FILE, CONTENT), (WRAPPERS, holder.as_str())])?;
    let expected =
        format!("{FILE}::Planted.classification: a `section-holder` wrapper holds a plain `Text`");
    assert!(hidden.contains(&expected), "{hidden}");
    let excused = format!("{holder}{FILE}::Planted.classification | BioMCP's own class of match\n");
    assert_eq!(
        failures(&[(FILE, CONTENT), (WRAPPERS, excused.as_str())])?,
        "",
        "a reasoned exception passes"
    );
    let unreasoned = format!("{holder}{FILE}::Planted.classification | seeded\n");
    let refused = failures(&[(FILE, CONTENT), (WRAPPERS, unreasoned.as_str())])?;
    assert!(refused.contains("never `seeded`"), "{refused}");
    let variants = "pub enum Planted { Recall { classification: Text }, Plain(String), Other }";
    let variant = failures(&[(FILE, variants), (WRAPPERS, holder.as_str())])?;
    assert!(
        variant.contains("Planted.Recall.classification: a `section-holder` wrapper holds"),
        "{variant}"
    );
    assert!(
        variant.contains("Planted.Plain.0: a `section-holder` wrapper holds"),
        "{variant}"
    );
    let vocabulary = "biodata::wire_enum! { Planted { One => \"one\" } }";
    let publisher = failures(&[(FILE, vocabulary), (WRAPPERS, holder.as_str())])?;
    assert!(
        publisher.contains("a publisher's vocabulary is content"),
        "{publisher}"
    );
    let claimed = failures(&[
        (FILE, CONTENT),
        (WRAPPERS, listed(FILE, "request").as_str()),
    ])?;
    assert!(
        claimed.contains("the kind `request` is honored only for types under"),
        "{claimed}"
    );
    assert!(
        claimed.contains("Planted.classification: a `request` wrapper holds"),
        "{claimed}"
    );
    let query = "crates/biomcp-types/src/query/planted.rs";
    let asked = failures(&[
        (query, CONTENT),
        (WRAPPERS, listed(query, "request").as_str()),
    ])?;
    assert_eq!(asked, "", "a request module's type owns its plain fields");
    let reply = "crates/biomcp-types/src/response/query/planted.rs";
    let parked = failures(&[
        (reply, CONTENT),
        (WRAPPERS, listed(reply, "request").as_str()),
    ])?;
    assert!(
        parked.contains("the kind `request` is honored only for types under"),
        "{parked}"
    );
    let raw = "pub struct Planted { pub r#type: Text }";
    let named = failures(&[(FILE, raw), (WRAPPERS, holder.as_str())])?;
    assert!(
        named.contains("Planted.type: a `section-holder` wrapper holds a plain `Text`"),
        "{named}"
    );
    Ok(())
}

/// A wrapper holding only BioData items and a total passes, and its lists cannot rot.
pub(crate) fn biodata_wrapper_passes() -> Check {
    let wrapper = "pub struct Planted { pub items: Box<[biodata::Gene]>, pub total: u64 }";
    let holder = listed(FILE, "section-holder");
    assert_eq!(
        failures(&[(FILE, wrapper), (WRAPPERS, holder.as_str())])?,
        "",
        "BioData items and a total pass"
    );
    let excused = format!("{holder}{FILE}::Planted.total | not needed\n");
    let stale = failures(&[(FILE, wrapper), (WRAPPERS, excused.as_str())])?;
    assert!(
        stale.contains("Planted.total: this field exception"),
        "{stale}"
    );
    let generic = "pub struct Planted<T: Body> { pub echo: T::Echo, pub body: T }";
    assert_eq!(
        failures(&[(FILE, generic), (WRAPPERS, holder.as_str())])?,
        "",
        "a generic's associated type is checked where it is declared"
    );
    let foreign = "pub struct Planted<T> { pub echo: other::Echo, pub body: T }";
    let hidden = failures(&[(FILE, foreign), (WRAPPERS, holder.as_str())])?;
    assert!(
        hidden.contains("Planted.echo: a `section-holder` wrapper holds `Echo`"),
        "{hidden}"
    );
    let gone = failures(&[(FILE, ""), (WRAPPERS, holder.as_str())])?;
    assert!(
        gone.contains("no longer declared: delete its line"),
        "{gone}"
    );
    let repeated = failures(&[
        (FILE, wrapper),
        (WRAPPERS, format!("{holder}{holder}").as_str()),
    ])?;
    assert!(repeated.contains("out of order or repeated"), "{repeated}");
    Ok(())
}

/// A type that a macro argument names is read from the call, and an unknown such macro fails.
pub(crate) fn unseen_types_fail() -> Check {
    let unknown = "macro_rules! rows { ($name:ident) => { pub struct $name { pub classification: Text } }; }\nrows!(Planted);";
    let unseen = failures(&[(FILE, unknown)])?;
    assert!(
        unseen.contains(
            "planted.rs::rows!: this macro declares a type that one of its arguments names"
        ),
        "{unseen}"
    );
    let page = "crates/biomcp-types/src/response_page.rs";
    let known = "macro_rules! page { ($kind:ident, $name:ident, $row:ty $(, [$($extra:tt)*])?) => {\n\
                 pub struct $name { pub items: Box<[$row]>, pub grade: Text, $($($extra)*)? } }; }\n\
                 page!(gene, Planted, biodata::Gene, [pub classification: Text]);\npage!(gene, Other, Text);";
    let read = failures(&[(page, known)])?;
    for name in ["Planted", "Other", "page!"] {
        let expected = format!("{page}::{name}: this type is on no content-type list");
        assert!(read.contains(&expected), "{read}");
    }
    let wrappers = format!(
        "{page}::Other | section-holder | planted\n{page}::Planted | section-holder | planted\n\
         {page}::page! | section-holder | planted\n"
    );
    let held = failures(&[(page, known), (WRAPPERS, wrappers.as_str())])?;
    for field in ["Planted.classification", "Other.arg2", "page!.grade"] {
        let expected = format!("{page}::{field}: a `section-holder` wrapper holds a plain `Text`");
        assert!(held.contains(&expected), "{held}");
    }
    assert!(!held.contains("Planted.arg2"), "{held}");
    assert_eq!(held.lines().count(), 3, "{held}");
    // A macro that passes its argument on to a declaring macro, or pastes a name together,
    // declares a type the scan cannot name either.
    let passing = format!(
        "{known}\nmacro_rules! genes {{ ($name:ident) => {{ page!(gene, $name, Text); }}; }}\ngenes!(Hidden);"
    );
    let passed = failures(&[(page, passing.as_str())])?;
    assert!(
        passed.contains("response_page.rs::genes!: this macro declares a type"),
        "{passed}"
    );
    let pasting = "macro_rules! rows { ($name:ident) => { paste::paste! { pub struct [<$name Row>] { pub classification: Text } } }; }\nrows!(Planted);";
    let pasted = failures(&[(FILE, pasting)])?;
    assert!(
        pasted.contains("planted.rs::rows!: this macro declares a type"),
        "{pasted}"
    );
    // So does a macro that passes its argument on to a naming macro.
    let spelling = "macro_rules! words { ($name:ident) => { biodata::wire_enum! { $name { One => \"one\" } } }; }\nwords!(Planted);";
    let spelled = failures(&[(FILE, spelling)])?;
    assert!(
        spelled.contains("planted.rs::words!: this macro declares a type"),
        "{spelled}"
    );
    // A type declared inside any other macro call is read, whatever the call's brackets.
    let wrapped = failures(&[(
        FILE,
        "fetch!(pub struct Planted { pub classification: Text });",
    )])?;
    let expected = format!("{FILE}::Planted: this type is on no content-type list");
    assert!(wrapped.contains(&expected), "{wrapped}");
    Ok(())
}

/// A name excuses only a number or a flag: a new `text` or `markdown` string on a wrapper
/// fails until a reasoned line or a BioData type places it, and so does a count on an aggregate.
pub(crate) fn named_text_fails() -> Check {
    let holder = listed(FILE, "section-holder");
    for name in ["text", "markdown"] {
        let wrapper = format!("pub struct Planted {{ pub {name}: String, pub total: u64 }}");
        let failed = failures(&[(FILE, wrapper.as_str()), (WRAPPERS, holder.as_str())])?;
        let expected = format!(
            "{FILE}::Planted.{name}: a `section-holder` wrapper holds a plain `String`, and no field name excuses text"
        );
        assert!(failed.contains(&expected), "{failed}");
        assert_eq!(
            failed.lines().count(),
            1,
            "the total still passes: {failed}"
        );
        let reasoned = format!("{holder}{FILE}::Planted.{name} | a hint BioMCP writes\n");
        assert_eq!(
            failures(&[(FILE, wrapper.as_str()), (WRAPPERS, reasoned.as_str())])?,
            "",
            "a reasoned line passes"
        );
    }
    let typed = "pub struct Planted { pub text: biodata::CitationContext }";
    assert_eq!(
        failures(&[(FILE, typed), (WRAPPERS, holder.as_str())])?,
        "",
        "a BioData type passes whatever its name"
    );
    let tally = "pub struct Planted { pub key: biodata::Gene, pub count: u64 }";
    let aggregate = listed(FILE, "aggregate");
    let counted = failures(&[(FILE, tally), (WRAPPERS, aggregate.as_str())])?;
    assert!(
        counted.contains("Planted.count: a `aggregate` wrapper holds a plain `u64`, and no field name excuses a number"),
        "{counted}"
    );
    Ok(())
}
