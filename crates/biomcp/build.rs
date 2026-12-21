//! Embed the checked-in schema artifacts by their canonical identities.
#![expect(
    clippy::disallowed_methods,
    reason = "Build scripts read Cargo environment and emit Cargo directives"
)]
use std::{collections::BTreeMap, env, error::Error, fs, path::PathBuf};

#[path = "build/argument_examples.rs"]
mod argument_examples;
#[path = "build/first_read.rs"]
mod first_read;
#[path = "build/front_map.rs"]
mod front_map;
#[path = "build/schema_metadata.rs"]
mod schema_metadata;

fn main() -> Result<(), Box<dyn Error>> {
    embed_build()?;
    let directory = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("../biomcp-types/schemas");
    println!("cargo:rerun-if-changed={}", directory.display());
    let mut schemas = BTreeMap::new();
    for entry in fs::read_dir(&directory)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());
        let text = fs::read_to_string(&path)?;
        let value: serde_json::Value = serde_json::from_str(&text)?;
        let id = value
            .get("$id")
            .and_then(serde_json::Value::as_str)
            .ok_or("schema artifact requires a string $id")?
            .to_owned();
        if schemas.insert(id, text).is_some() {
            return Err("duplicate schema artifact $id".into());
        }
    }
    schema_metadata::write(&schemas, &PathBuf::from(env::var("OUT_DIR")?))?;
    let entries = schemas
        .iter()
        .map(|(id, text)| format!("({id:?}, {text:?}),\n"))
        .collect::<String>();
    let output = PathBuf::from(env::var("OUT_DIR")?).join("schemas.rs");
    fs::write(output, format!("&[\n{entries}]\n"))?;
    let map = front_map::generate(&schemas)?;
    println!("cargo:rerun-if-env-changed=BIOMCP_FRONT_MAP_CHARACTER_LIMIT");
    let character_limit = env::var("BIOMCP_FRONT_MAP_CHARACTER_LIMIT")
        .ok()
        .map(|value| value.parse::<usize>())
        .transpose()?
        .unwrap_or(front_map::DEFAULT_CHARACTER_LIMIT);
    if map.chars().count() > character_limit {
        return Err(format!(
            "front map exceeds {} characters: {}",
            character_limit,
            map.chars().count()
        )
        .into());
    }
    fs::write(
        PathBuf::from(env::var("OUT_DIR")?).join("front-map.txt"),
        &map,
    )?;
    let typed_map = front_map::generate_typed(&schemas)?;
    if typed_map.chars().count() > 4096 {
        return Err(format!(
            "typed front map exceeds 4096 characters: {}",
            typed_map.chars().count()
        )
        .into());
    }
    fs::write(
        PathBuf::from(env::var("OUT_DIR")?).join("typed-front-map.txt"),
        typed_map,
    )?;
    embed_skills()?;
    embed_examples()
}

/// Sources whose examples need a setup step that a clean store lacks.
const EXAMPLE_SETUP: &[(&str, &[&str])] = &[("gtr", &["sync", "gtr"])];

const EXAMPLE_CASES: &[(&str, usize)] = &[
    ("biomarker/synonym.yaml", 0),
    ("biomarker/code.yaml", 0),
    ("organization/name.yaml", 0),
    ("organization/city-state.yaml", 0),
    ("grant/search.yaml", 1),
    ("gene/hgnc-sync.yaml", 0),
    ("gene/sections/clingen-sync.yaml", 0),
    ("gene/sections/gencc.yaml", 0),
    ("store/clean.yaml", 0),
    ("author/search.yaml", 0),
    ("author/source-alias.yaml", 0),
    ("cell-line/assay-examples.yaml", 0),
    ("cell-line/assay-examples.yaml", 1),
    ("cell-line/examples.yaml", 0),
    ("cell-line/examples.yaml", 1),
    ("cell-line/examples.yaml", 2),
    ("cell-line/examples.yaml", 3),
    ("study/examples.yaml", 0),
    ("study/examples.yaml", 1),
    ("study/examples.yaml", 2),
    ("study/examples.yaml", 3),
    ("study/copy-number.yaml", 1),
    ("study/card-section-totals.yaml", 1),
    ("gwas/examples.yaml", 0),
    ("gwas/examples.yaml", 1),
    ("gwas/get-examples.yaml", 0),
    ("gwas/get-examples.yaml", 1),
    ("protein/cards.yaml", 0),
    ("protein/gene-crossrefs.yaml", 0),
    ("protein/cards.yaml", 1),
    ("protein/paging.yaml", 0),
    ("protein/examples.yaml", 0),
    ("protein/examples.yaml", 1),
    ("protein/examples.yaml", 2),
    ("protein/examples.yaml", 3),
    ("protein/examples.yaml", 4),
    ("protein/examples.yaml", 5),
    ("protein/examples.yaml", 6),
    ("protein/examples.yaml", 7),
    ("protein/examples.yaml", 8),
    ("protein/examples.yaml", 9),
    ("protein/examples.yaml", 10),
    ("protein/examples.yaml", 11),
    ("protein/examples.yaml", 12),
    ("protein/examples.yaml", 13),
    ("phenotype/set-ranks.yaml", 0),
    ("phenotype/examples.yaml", 1),
    ("phenotype/examples.yaml", 3),
    ("pathway/examples.yaml", 0),
    ("pathway/examples.yaml", 1),
    ("pathway/examples.yaml", 2),
    ("pathway/examples.yaml", 3),
    ("pathway-sections/examples.yaml", 0),
    ("pathway-sections/examples.yaml", 1),
    ("pathway-sections/examples.yaml", 2),
    ("pathway-sections/examples.yaml", 3),
    ("pathway/sync-examples.yaml", 0),
    ("pathway/sync-examples.yaml", 1),
    ("pgx/examples.yaml", 0),
    ("pgx/examples.yaml", 1),
    ("pgx/examples.yaml", 2),
    ("pgx/examples.yaml", 3),
    ("diagnostic/fda-cdx.yaml", 0),
    ("diagnostic/fda-cdx.yaml", 3),
    ("diagnostic/who.yaml", 0),
    ("diagnostic/who.yaml", 2),
    ("diagnostic/gtr.yaml", 0),
    ("diagnostic/gtr.yaml", 9),
    ("diagnostic/gtr.yaml", 1),
    ("diagnostic/gtr.yaml", 4),
    ("diagnostic/gtr.yaml", 5),
    ("adverse-event/examples.yaml", 0),
    ("adverse-event/examples.yaml", 1),
    ("article/pdf/synthetic.yaml", 0),
    ("article/pdf/synthetic.yaml", 1),
    ("drug/ema.yaml", 1),
    ("drug/ema.yaml", 2),
    ("drug/ema.yaml", 3),
    ("drug/ema.yaml", 4),
    ("drug/who-sync.yaml", 0),
    ("drug/who-sync.yaml", 1),
    ("drug/ema-sync.yaml", 0),
    ("drug/ema-sync.yaml", 1),
    ("drug/ddinter.yaml", 0),
    ("drug/ddinter.yaml", 2),
    ("drug/markets.yaml", 2),
    ("drug/approvals-brand.yaml", 0),
    ("drug/label-history-example.yaml", 0),
    ("disease/examples.yaml", 0),
    ("disease/examples.yaml", 1),
    ("disease/examples.yaml", 2),
    ("disease/examples.yaml", 3),
    ("readme/gene.yaml", 0),
    ("gene/braf.yaml", 0),
    ("gene/search.yaml", 0),
    ("gene/search.yaml", 1),
    ("readme/article.yaml", 0),
    ("article/filters/since.yaml", 0),
    ("article/get/card.yaml", 0),
    ("article/preprint/reader.yaml", 0),
    ("article/fulltext/outline.yaml", 0),
    ("article/fulltext/outline.yaml", 1),
    ("article/supplements/workbook.yaml", 0),
    ("article/supplements/protein-change.yaml", 0),
    ("article/citations/reach/citing.yaml", 0),
    ("article/edges/window.yaml", 0),
    ("article/citations/references.yaml", 0),
    ("article/edges/references.yaml", 0),
    ("article/evidence/source.yaml", 0),
    ("article/evidence/source.yaml", 1),
    ("article/recommendations/single.yaml", 0),
    ("article/recommendations/multi.yaml", 0),
    ("readme/trial.yaml", 0),
    ("trial/nci-facility-native.yaml", 0),
    ("trial/intervention.yaml", 0),
    ("trial/or-options.yaml", 0),
    ("trial/get/NCT04303780.yaml", 0),
    ("trial/documents.yaml", 0),
    ("trial/document-examples.yaml", 0),
    ("trial/document-examples.yaml", 1),
    ("variant/assertions-domains.yaml", 0),
    ("variant/assertions-erepo-current.yaml", 0),
    ("variant/search-L858R.yaml", 0),
    ("variant/search-Arg117Gly.yaml", 0),
    ("variant/help-assertions-clinvar.yaml", 0),
    ("variant/help-assertions-erepo.yaml", 0),
    ("variant/help-population.yaml", 0),
    ("variant/help-population.yaml", 1),
    ("variant/help-normalize-mutalyzer.yaml", 0),
    ("variant/help-normalize-variantvalidator.yaml", 0),
    ("variant/recurrence-source-query.yaml", 0),
    ("variant/help-recurrence.yaml", 0),
];

const GUIDE_CASES: &[(&str, usize)] = &[
    ("saved/changed.yaml", 1),
    ("saved/delete-target.yaml", 0),
    ("variant/search-coding-flcn.yaml", 0),
    ("drug/label-discovery.yaml", 0),
    ("drug/label-controls.yaml", 1),
    ("trial/or-options.yaml", 1),
    ("trial/wider-zero.yaml", 0),
    ("trial/wider-zero.yaml", 1),
    ("article/filters/since.yaml", 1),
    ("gene/sections/clingen-validity.yaml", 0),
    ("gene/band.yaml", 0),
    ("gene/band.yaml", 1),
    ("gene/p16.yaml", 0),
    ("gene/search.yaml", 2),
    ("gene/sections/expression-mir21.yaml", 0),
    ("gene/sections/pathways-mir21.yaml", 0),
    ("variant/search-region.yaml", 0),
    ("phenotype/worked-headache.yaml", 0),
    ("phenotype/worked-headache.yaml", 1),
];

fn embed_examples() -> Result<(), Box<dyn Error>> {
    let cases = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("../../tests/cases");
    let mut examples = BTreeMap::<String, Vec<Vec<String>>>::new();
    for (entries, help) in [(EXAMPLE_CASES, true), (GUIDE_CASES, false)] {
        for &(file, index) in entries {
            let path = cases.join(file);
            println!("cargo:rerun-if-changed={}", path.display());
            let case: serde_json::Value = serde_saphyr::from_str(&fs::read_to_string(path)?)?;
            let steps = case
                .get("steps")
                .and_then(serde_json::Value::as_array)
                .ok_or("case steps required")?;
            let run: Vec<String> = serde_json::from_value(
                steps
                    .get(index)
                    .and_then(|step| step.get("run"))
                    .ok_or("missing example step")?
                    .clone(),
            )?;
            let command = run
                .get(..2)
                .ok_or("example needs a verb and entity")?
                .join(" ");
            if help {
                examples.entry(command).or_default().push(run);
            }
        }
    }
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let mut published = examples.clone();
    published
        .entry("get diagnostic".into())
        .or_default()
        .insert(
            0,
            ["get", "diagnostic", "0466-046-00", "--source", "who-ivd"]
                .map(String::from)
                .to_vec(),
        );
    // A source whose bundle is too large to download on first use needs its sync first; the
    // published list shows that step before the first example that reads the source, and the
    // help-example gate runs each list in order from a clean store.
    for calls in published.values_mut() {
        for &(source, setup) in EXAMPLE_SETUP {
            let setup: Vec<String> = setup.iter().map(|word| (*word).to_owned()).collect();
            if let Some(first) = calls
                .iter()
                .position(|call| call.windows(2).any(|pair| pair == ["--source", source]))
                && !calls.iter().take(first).any(|call| *call == setup)
            {
                calls.insert(first, setup);
            }
        }
    }
    fs::write(
        out.join("published-examples.json"),
        serde_json::to_vec(&published)?,
    )?;
    argument_examples::append(&cases, &mut examples)?;
    fs::write(
        PathBuf::from(env::var("OUT_DIR")?).join("examples.json"),
        serde_json::to_vec(&examples)?,
    )?;
    Ok(())
}

fn embed_build() -> Result<(), Box<dyn Error>> {
    println!(
        "cargo:rustc-env=BIOMCP_BUILD_TARGET={}",
        env::var("TARGET")?
    );
    println!("cargo:rerun-if-env-changed=BIOMCP_BUILD_REVISION");
    let revision = match env::var("BIOMCP_BUILD_REVISION") {
        Ok(revision) => revision,
        Err(env::VarError::NotPresent) => git_revision()?,
        Err(error) => return Err(error.into()),
    };
    if revision.len() != 40 || !revision.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("build revision must be a full Git commit".into());
    }
    println!("cargo:rustc-env=BIOMCP_BUILD_COMMIT={revision}");
    Ok(())
}
fn git_revision() -> Result<String, Box<dyn Error>> {
    use std::process::Command;
    let commit = Command::new("git").args(["rev-parse", "HEAD"]).output()?;
    if !commit.status.success() {
        return Err("cannot resolve build commit".into());
    }
    for name in ["HEAD", "refs/heads"] {
        let output = Command::new("git")
            .args(["rev-parse", "--git-path", name])
            .output()?;
        if !output.status.success() {
            return Err("cannot resolve build revision inputs".into());
        }
        println!(
            "cargo:rerun-if-changed={}",
            String::from_utf8(output.stdout)?.trim()
        );
    }
    Ok(String::from_utf8(commit.stdout)?.trim().to_owned())
}

fn embed_skills() -> Result<(), Box<dyn Error>> {
    let directory = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("../../skills");
    println!("cargo:rerun-if-changed={}", directory.display());
    let mut assets = BTreeMap::new();
    skill_files(&directory, &directory, &mut assets)?;
    let guide = assets.get("SKILL.md").ok_or("missing skill guide")?;
    // The guide is served as written, by the plugin marketplace too; the map is on request.
    if guide.contains("{{") {
        return Err("skill guide must hold no template marker".into());
    }
    // Ticket 1129 PM ruling: allow 4,600 bytes to keep the full command map and FDA examples.
    if guide.len() > 4_600 {
        return Err("agent skill template exceeds 4,600 bytes".into());
    }
    let examples = first_read::examples(&directory.join("use-cases"))?;
    let out = PathBuf::from(env::var("OUT_DIR")?);
    embed_research_frontmatter(&out)?;
    fs::write(
        out.join("question-map.txt"),
        first_read::question_map(&biomcp_types::command_paths())?,
    )?;
    fs::write(
        out.join("first-read-examples.json"),
        serde_json::to_vec(&first_read::embedded(&examples)?)?,
    )?;
    let entries = assets
        .iter()
        .map(|(name, text)| format!("({name:?}, {text:?}),\n"))
        .collect::<String>();
    fs::write(
        PathBuf::from(env::var("OUT_DIR")?).join("skills.rs"),
        format!("&[\n{entries}]\n"),
    )?;
    Ok(())
}

fn embed_research_frontmatter(out: &std::path::Path) -> Result<(), Box<dyn Error>> {
    let guide = "src/skill/biomcp-research/SKILL.md";
    println!("cargo:rerun-if-changed={guide}");
    let text = fs::read_to_string(guide)?;
    let (frontmatter, _) = text
        .strip_prefix("---\n")
        .and_then(|text| text.split_once("\n---\n"))
        .ok_or("research skill must start with YAML frontmatter")?;
    let fields: serde_json::Value = serde_saphyr::from_str(frontmatter)?;
    if fields.get("name").and_then(serde_json::Value::as_str) != Some("biomcp-research")
        || fields
            .get("description")
            .and_then(serde_json::Value::as_str)
            .is_none_or(|text| text.trim().is_empty() || text.chars().count() > 1024)
    {
        return Err(
            "research skill requires its name and a description of 1–1,024 characters".into(),
        );
    }
    fs::write(out.join("research-frontmatter.json"), fields.to_string())?;
    Ok(())
}
fn skill_files(
    directory: &std::path::Path,
    root: &std::path::Path,
    assets: &mut BTreeMap<String, String>,
) -> Result<(), Box<dyn Error>> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_symlink() {
            return Err("skill source must not contain symbolic links".into());
        }
        if path.is_dir() {
            skill_files(&path, root, assets)?;
        } else {
            assets.insert(
                path.strip_prefix(root)?
                    .to_str()
                    .ok_or("non-Unicode skill path")?
                    .replace('\\', "/"),
                fs::read_to_string(&path)?,
            );
        }
    }
    Ok(())
}
