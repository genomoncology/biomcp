//! Classify adapter and query value drops beside the existing source ratchet.
#[path = "private_refusal.rs"]
mod private_refusal;
use super::super::{Check, rust_files};
use super::tokens;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
#[derive(Deserialize)]
pub(crate) struct Audit {
    sites: Vec<Site>,
}
#[derive(Deserialize)]
struct Site {
    path: String,
    site: String,
    maximum: usize,
    class: String,
    owner: String,
    reason: String,
}
pub(super) fn check(root: &Path) -> Check {
    let path = root.join("crates/biomcp/tests/ratchets/adapter_value_audit.json");
    let measured = sites(root)?;
    match fs::read_to_string(path) {
        Ok(text) => {
            let audit = validate(&text)?;
            super::super::diagnostics(vec![check_ceilings(&audit), compare(audit, measured)])
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            compare(Audit { sites: Vec::new() }, measured)
        }
        Err(error) => Err(error.into()),
    }
}

pub(crate) fn compare(audit: Audit, measured: Vec<DropSite>) -> Check {
    let mut active: BTreeMap<_, _> = audit
        .sites
        .into_iter()
        .map(|entry| ((entry.path, entry.site), entry.maximum))
        .collect();
    let mut violations = Vec::new();
    for (relative, site, count) in measured {
        let maximum = active.remove(&(relative.clone(), site.clone()));
        if maximum != Some(count) {
            let rule = if site.starts_with("adapter serde refusal:") {
                "raw serde default or deny_unknown_fields forbidden"
            } else {
                "classify new optional-value drop or file rule"
            };
            violations.push(format!(
                "{relative}: {rule}: {site}: measured {count}, allowance {}",
                maximum.map_or_else(|| "missing".into(), |value| value.to_string())
            ));
        }
    }
    for ((path, site), maximum) in active {
        violations.push(format!("{path}: stale audit allowance {maximum}: {site}"));
    }
    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations.join("\n").into())
    }
}
pub(crate) fn validate(text: &str) -> Result<Audit, Box<dyn std::error::Error>> {
    let audit: Audit = serde_json::from_str(text)?;
    let mut seen = BTreeSet::new();
    for entry in &audit.sites {
        let adapter = entry
            .path
            .strip_prefix("crates/biomcp-adapters/src/")
            .or_else(|| entry.path.strip_prefix("crates/biomcp-query/src/"))
            .and_then(|path| path.split('/').next())
            .unwrap_or("");
        if !seen.insert((&entry.path, &entry.site))
            || entry.maximum == 0
            || entry.owner != adapter
            || !RULES.iter().any(|rule| entry.reason.starts_with(rule))
            || !matches!(
                entry.class.as_str(),
                "migrated" | "identity_refusal" | "legitimate_absence"
            )
            || !(initial_entry(entry) || reviewed_absence(entry))
        {
            return Err(format!(
                "{}: new or invalid pending entry: {}",
                entry.path, entry.site
            )
            .into());
        }
    }
    Ok(audit)
}
// Each reason opens with the vocabulary rule its site follows
// (decision 2026-12-13-unknown-publisher-vocabulary-values-are-kept-as-text).
const RULES: &[&str] = &[
    "Rule 1, vocabulary: ",
    "Rule 2, calculated: ",
    "Rule 2, identity: ",
    "Neither rule, not a publisher value: ",
];
// These reviewed absences are not additions to the frozen migration debt. Each one's
// audit entry states why the dropped error cannot make a partial answer read as complete.
fn reviewed_absence(entry: &Site) -> bool {
    entry.class == "legitimate_absence"
        && entry.maximum == 1
        && REVIEWED_ABSENCES
            .iter()
            .any(|(path, site)| *path == entry.path && *site == entry.site)
}
const REVIEWED_ABSENCES: &[(&str, &str)] = &[
    // 1672: an ID that is not an HP ID gets the ordinary refusal that names the accepted sources.
    (
        "crates/biomcp-query/src/prepare.rs",
        "disease_sources: GetDisease ( q ) , . . } = action & & let Ok ( id ) = q . id ( ) . as_str ( ) .",
    ),
    // 1676: the registry failure is the source error and the failed status before this branch.
    (
        "crates/biomcp-query/src/trial.rs",
        "search: ( ) , result . is_err ( ) , missing ) ; if let Ok ( matches ) = result { match matches { Matches : : Rows",
    ),
    // 1493: a workbook sheet whose name is empty keeps its rows without a BioData sheet record;
    // the supplement overview reports it as a problem. Before, the overview left it out.
    (
        "crates/biomcp-adapters/src/sheet/mod.rs",
        "stated: : SupplementSheet : : new ( name , last ) ) , Err ( _ ) = > None ,",
    ),
    // 1450: a salt form whose molecule part is not valid text adds no molecule name; every name
    // the source stated is still searched.
    (
        "crates/biomcp-query/src/drug/name_fit.rs",
        "ranked_terms: ( base ) = > Text : : new ( base ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/name_gather.rs",
        "with_molecule_names: . then ( | | Text : : new ( base ) . ok ( )",
    ),
    // 1428: a synonym-field name or spaced application number that cannot form a request
    // keeps the reply the typed name already gave.
    (
        "crates/biomcp-query/src/drug/aliases/named_get.rs",
        "synonym_of: ( cx , typed ) ; let page = read . result . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/aliases/named_get.rs",
        "synonym_of: Text : : new ( own ? . as_str ( ) ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/aliases/named_get.rs",
        "synonym_of: q | q . with_name ( own . clone ( ) ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug.rs",
        "spaced_application: id : biodata : : DrugId = compact . parse ( ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug.rs",
        "spaced_application: part | part . with_native_id ( id . clone ( ) ) . ok ( )",
    ),
    // 1427: a typed gene that is not a gene symbol is read as typed, as before the rule.
    (
        "crates/biomcp-query/src/cell_line/mod.rs",
        "search_gene: . parse : : < biodata : : GeneSymbol > ( ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/pathway/search.rs",
        "search: . parse : : < biodata : : GeneSymbol > ( ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/study/get.rs",
        "get: . parse : : < biodata : : GeneSymbol > ( ) . ok ( )",
    ),
    // 1421: a name that is not a gene symbol is never a UniProt gene-name synonym, and an
    // accession that is not shaped like a symbol is never read as a gene.
    (
        "crates/biomcp-query/src/gene/name_rule.rs",
        "uniprot_synonyms: Vec < ( Gene , GeneMatch ) > , RequestError > { let Ok ( symbol ) = text . parse : : < GeneSymbol > ( )",
    ),
    (
        "crates/biomcp-query/src/protein/get.rs",
        "read_input: . 0 , found . 1 , false ) ; } ; let Ok ( symbol ) = id . to_string ( ) . parse : : <",
    ),
    (
        "crates/biomcp-query/src/drug/resolve/products.rs",
        "as_code: Text : : new ( & hyphenated ( typed ) ? ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/resolve/products.rs",
        "as_code: q | q . with_name ( code . clone ( ) ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/resolve/products.rs",
        "renamed_parts: > { let name = Text : : new ( name ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/resolve/products.rs",
        "renamed_parts: q | q . with_name ( name . clone ( ) ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/aliases/chembl_key.rs",
        "richer: . command_remaining ( ) ) ; let [ other ] = found . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/aliases/chembl_key.rs",
        "richer: Result < Vec < _ > , _ > > ( ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/aliases/chembl_key.rs",
        "richer: ] = found . ok ( ) ? . try_into ( ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/aliases/chembl_key.rs",
        "richer: other : biodata : : DrugId = other . parse ( ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/resolve/combination.rs",
        "brand: ) , error ) ; command . finish ( remaining ) ; let Ok ( page ) = result else { return ( None , evidence ) ;",
    ),
    (
        "crates/biomcp-query/src/drug/resolve/named.rs",
        "resolve_named: , query ) ; let deadline = lookup_deadline ( cx ) ; let Ok ( search ) = DrugSearch : : named ( query . input ( )",
    ),
    (
        "crates/biomcp-query/src/drug/resolver.rs",
        "of_record: mut self , key : & str ) - > Self { if let Ok ( page ) = & mut self . result { page . value",
    ),
    (
        "crates/biomcp-query/src/drug/resolver.rs",
        "bracketed_brands: | Text : : new ( brand . trim ( ) ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/resolver.rs",
        "molecule: and_then ( | base | Text : : new ( base ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/resolver.rs",
        "structure: fn structure ( read : & PhraseRead ) - > Stated { let Ok ( page ) = & read . result else { return Stated : :",
    ),
    (
        "crates/biomcp-query/src/pgx/names.rs",
        "clinpgx: ( & name . as_str ( ) . to_lowercase ( ) ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/pgx/names.rs",
        "cpic_name: row | Text : : new ( & row . name ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/pgx/names.rs",
        "widen: filter_map ( | base | Text : : new ( base ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/drug/name_gather.rs",
        "molecule_form: and_then ( | base | Text : : new ( base ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/phenotype/ancestors.rs",
        "get: and_then ( | value | u64 : : try_from ( value ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/phenotype/ancestors.rs",
        "get: . id ( ) . as_str ( ) . parse ( ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/trial/portable_continuation.rs",
        "restore: ? ) else { return Ok ( None ) ; } ; let Ok ( cursor ) = serde_json : : from_slice : : < Cursor > (",
    ),
    (
        "crates/biomcp-adapters/src/civic/variant_protein.rs",
        "alleles: . hgvs_p . as_ref ( ) ? . as_str ( ) ) . ok ( )",
    ),
    (
        "crates/biomcp-adapters/src/article_rights/policy.rs",
        "parse_pmid: - > Option < Pmid > { value . parse ( ) . ok ( )",
    ),
    (
        "crates/biomcp-adapters/src/article_rights/policy.rs",
        "read_url: > { biodata : : Text : : new ( value ) . ok ( )",
    ),
    (
        "crates/biomcp-query/src/article/semantic_edges.rs",
        "resolve_input: . is_some ( ) = > return Err ( error ) , Err ( _ ) = > None ,",
    ),
    (
        "crates/biomcp-query/src/pathway/get.rs",
        "get: out . problems = mapped . problems ; mapped . value } Err ( _ ) = > None ,",
    ),
    (
        "crates/biomcp-query/src/trial/condition.rs",
        "resolve: ( ) , mapped . value , & mut resolution ) } Err ( _ ) = > None ,",
    ),
    (
        "crates/biomcp-query/src/variant/gwas.rs",
        "continuation: ( ) ) { Ok ( input ) = > input , Err ( _ ) = > return None",
    ),
    (
        "crates/biomcp-query/src/variant/gwas.rs",
        "continuation: ( input ) { Ok ( candidate ) = > candidate , Err ( _ ) = > return None",
    ),
    (
        "crates/biomcp-query/src/variant/mod.rs",
        "join_for_build: , build ) { Ok ( chromosome ) = > chromosome , Err ( _ ) = > return None",
    ),
    (
        "crates/biomcp-adapters/src/oncokb/variant.rs",
        "release_date: ) = > Some ( date . to_string ( ) ) , Err ( _ ) = > None ,",
    ),
    (
        "crates/biomcp-adapters/src/gnomad/map.rs",
        "constraint: ) > ( field , None ) ; return None ; } Err ( _ ) = > return None",
    ),
    (
        "crates/biomcp-adapters/src/fda_cdx/date.rs",
        "date: year , Some ( month ) , Some ( day ) ) . ok ( )",
    ),
    // 1416: a letter-case form of a checked condition that is not valid text is not searched;
    // the typed spelling always is.
    (
        "crates/biomcp-query/src/trial/condition.rs",
        "letter_cases: : : new ( & recased ( text , case ) ) . ok ( )",
    ),
    // 1449: the same absent Cellosaurus species and disease lists as before, now read once
    // into BioData's CellLineIdentity for both the search header and the card. The four
    // frozen identities they replace are retired from the ceilings.
    (
        "crates/biomcp-adapters/src/cellosaurus/map.rs",
        "identity: ; record . species = row . species_list . take ( ) . unwrap_or_default ( )",
    ),
    (
        "crates/biomcp-adapters/src/cellosaurus/map.rs",
        "identity: ; record . diseases = row . disease_list . take ( ) . unwrap_or_default ( )",
    ),
    // 1449: the same refused accession text as before, renamed when the header's accession
    // moved into its BioData identity.
    (
        "crates/biomcp-query/src/cell_line/get.rs",
        "get: new ( h . identity . accession . as_str ( ) ) . ok ( )",
    ),
];
fn initial_entry(entry: &Site) -> bool {
    let hash = debt_identity(entry);
    INITIAL_IDENTITIES
        .lines()
        .filter_map(|line| line.split_once(' '))
        .any(|(allowed, maximum)| {
            allowed == hash
                && maximum
                    .parse::<usize>()
                    .is_ok_and(|maximum| entry.maximum <= maximum)
        })
}

fn debt_identity(entry: &Site) -> String {
    let identity = format!("{}\n{}", entry.path, entry.site);
    Sha256::digest(identity.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn check_ceilings(audit: &Audit) -> Check {
    let active: BTreeSet<_> = audit
        .sites
        .iter()
        .filter(|entry| !reviewed_absence(entry))
        .map(|entry| format!("{} {}", debt_identity(entry), entry.maximum))
        .collect();
    let ceilings: BTreeSet<_> = INITIAL_IDENTITIES.lines().map(str::to_owned).collect();
    if active != ceilings {
        return Err(
            "adapter_value_ceilings.txt must match the active debt identities and counts".into(),
        );
    }
    Ok(())
}
type DropSite = (String, String, usize);
pub(crate) fn sites(root: &Path) -> Result<Vec<DropSite>, Box<dyn std::error::Error>> {
    let mut result = Vec::new();
    for directory in ["crates/biomcp-adapters/src", "crates/biomcp-query/src"] {
        let directory = root.join(directory);
        if !directory.exists() {
            continue;
        }
        for path in rust_files(&directory)? {
            let relative = path
                .strip_prefix(root)?
                .to_string_lossy()
                .replace('\\', "/");
            let text = fs::read_to_string(&path)?;
            let mut found = fingerprints(root, &tokens(&text), &relative);
            if relative.starts_with("crates/biomcp-adapters/src/")
                && text.lines().count() > super::ADAPTER_LIMIT
            {
                found.insert("file line limit".into(), text.lines().count());
            }
            for (site, count) in found {
                result.push((relative.clone(), site, count));
            }
        }
    }
    Ok(result)
}

fn fingerprints(root: &Path, tokens: &[String], path: &str) -> BTreeMap<String, usize> {
    let mut result = BTreeMap::new();
    let mut function = "module";
    for (index, token) in tokens.iter().enumerate() {
        if token == "fn"
            && let Some(name) = tokens.get(index + 1)
        {
            function = name;
        }
        if path.starts_with("crates/biomcp-adapters/src/")
            && let Some(site) = attribute_site(tokens, index)
            && !private_refusal::allowed(root, path, tokens, index)
        {
            *result.entry(site).or_default() += 1;
        }
        let tail = tokens.get(index..).unwrap_or_default();
        let ok = tail.starts_with(&[".".into(), "ok".into(), "(".into(), ")".into()]);
        let pattern = matches!(token.as_str(), "if" | "let")
            && (tail.starts_with(&["if".into(), "let".into(), "Ok".into()])
                || token == "let"
                    && index
                        .checked_sub(1)
                        .and_then(|i| tokens.get(i))
                        .is_none_or(|t| t != "if")
                    && tail.get(1).is_some_and(|t| t == "Ok"));
        // Treat defaults throughout raw/map files conservatively, and also catch
        // parse receivers (including a result assigned earlier in the function).
        let start = tokens
            .get(..index)
            .unwrap_or_default()
            .iter()
            .rposition(|t| t == "fn")
            .unwrap_or(0);
        let default = tail.starts_with(&[
            ".".into(),
            "unwrap_or_default".into(),
            "(".into(),
            ")".into(),
        ]) && (path.ends_with("/raw.rs")
            || path.ends_with("/map.rs")
            || tokens
                .get(start..index)
                .unwrap_or_default()
                .iter()
                .any(|t| {
                    matches!(
                        t.as_str(),
                        "parse" | "from_str" | "from_slice" | "from_value" | "from_reader"
                    )
                }));
        let dropped = dropped_error(tail);
        if ok || default || pattern || dropped {
            let end = if pattern {
                (index + 16).min(tokens.len())
            } else if dropped {
                (index + 8).min(tokens.len())
            } else {
                index + 4
            };
            let context = tokens
                .get(index.saturating_sub(12)..end)
                .unwrap_or_default()
                .join(" ");
            *result.entry(format!("{function}: {context}")).or_default() += 1;
        }
    }
    result
}
// An `Err` arm whose body is only `None` drops a failure the same way `.ok()` does:
// any pattern or guard, braced or not, and `return None` or `return Ok(None)`.
fn dropped_error(tail: &[String]) -> bool {
    let is = |at: usize, word: &str| tail.get(at).is_some_and(|token| token == word);
    if !is(0, "Err") || !is(1, "(") {
        return false;
    }
    let Some(mut at) = close(tail, 1) else {
        return false;
    };
    at += 1;
    if is(at, "if") {
        let Some(arrow) = (at..tail.len().min(at + 64)).find(|&i| is(i, "=") && is(i + 1, ">"))
        else {
            return false;
        };
        at = arrow;
    }
    if !(is(at, "=") && is(at + 1, ">")) {
        return false;
    }
    at += 2;
    let braced = is(at, "{");
    at += usize::from(braced);
    if is(at, "return") {
        at += 1;
        if is(at, "Ok") && is(at + 1, "(") && is(at + 2, "None") && is(at + 3, ")") {
            at += 4;
        } else if is(at, "None") {
            at += 1;
        } else {
            return false;
        }
    } else if is(at, "None") {
        at += 1;
    } else {
        return false;
    }
    if braced {
        at += usize::from(is(at, ";"));
        is(at, "}")
    } else {
        is(at, ",") || is(at, "}") || is(at, ";")
    }
}
fn close(tail: &[String], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (index, token) in tail.iter().enumerate().skip(open) {
        match token.as_str() {
            "(" => depth += 1,
            ")" => {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}
fn attribute_site(tokens: &[String], index: usize) -> Option<String> {
    if tokens.get(index)? != "#" {
        return None;
    }
    let tail = tokens.get(index + 1..)?;
    let end = tail.iter().position(|t| t == "]")?;
    let attribute = tail.get(..end)?;
    if !attribute.iter().any(|t| t == "serde")
        || !attribute
            .iter()
            .any(|t| t == "default" || t == "deny_unknown_fields")
    {
        return None;
    }
    Some(format!(
        "adapter serde refusal: {}",
        tail.get(..(end + 13).min(tail.len()))?.join(" ")
    ))
}

// Path/fingerprint/count identities freeze the accepted debt. Retire identities
// and lower counts with the active audit so removed debt cannot return.
const INITIAL_IDENTITIES: &str = include_str!("adapter_value_ceilings.txt");
