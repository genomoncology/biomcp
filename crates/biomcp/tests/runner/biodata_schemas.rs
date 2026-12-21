//! Every `biodata.*` schema the binary prints is the pinned BioData crate's published document.
use super::launch::Environment;
use serde_json::Value;

type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) fn trial() -> libtest_mimic::Trial {
    super::transcript::trial(
        "schema-discovery/schema/biodata-published-documents",
        || check().map_err(|error| error.to_string().into()),
    )
}

fn run(env: &Environment, args: &[&str]) -> Check<Vec<u8>> {
    let args = args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
    let output = env.command(env!("CARGO_BIN_EXE_biomcp"), &args).output()?;
    if !output.status.success() {
        return Err(format!("schema command failed: {args:?}").into());
    }
    Ok(output.stdout)
}

fn check() -> Check {
    let env = Environment::new()?;
    let catalog: Value = serde_json::from_slice(&run(&env, &["schema"])?)?;
    let served = catalog
        .pointer("/result/schemas")
        .and_then(Value::as_array)
        .ok_or("the schema catalog lists no schemas")?
        .iter()
        .filter_map(|entry| entry.get("id").and_then(Value::as_str))
        .filter(|id| id.starts_with("biodata."))
        .collect::<Vec<_>>();
    if served.is_empty() {
        return Err("the schema catalog lists no biodata.* schema".into());
    }
    for id in served {
        let published = biodata::schema::published()
            .iter()
            .find_map(|(published, document)| (*published == id).then_some(*document))
            .ok_or_else(|| format!("{id} is served but the pinned BioData does not publish it"))?;
        if run(&env, &["schema", id])? != published.as_bytes() {
            return Err(format!("{id} differs from BioData's published document").into());
        }
    }
    Ok(())
}
