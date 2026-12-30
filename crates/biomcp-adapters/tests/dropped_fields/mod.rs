//! Native fields that disappear across the public adapter boundary.
//!
//! Each inventory describes one retained reply and adapter operation. A JSON
//! path containing `*` denotes the same field in every array member. XML paths
//! name elements or attributes, and table paths name publisher columns.
use biomcp_fetch::{Fetch, Leg, SourceSpec};
use libtest_mimic::Trial;
use std::{collections::BTreeSet, fmt::Debug};

mod body;
mod replay;
use body::Format;
use replay::Replay;

type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn check<T: Debug>(
    recording: &str,
    format: Format,
    companions: bool,
    dropped: &str,
    project: impl Fn(&Fetch, &Leg<'_>) -> Check<T>,
) -> Check {
    let mut replay = Replay::open(recording, companions)?;
    let body = replay.body()?;
    let actual = inventory(recording, &mut replay, &body, format, project)?;
    verify(recording, dropped, &actual)
}

fn check_request<T: Debug>(
    spec: &'static SourceSpec,
    recording: &str,
    format: Format,
    companions: bool,
    dropped: &str,
    project: impl Fn(&Fetch, &Leg<'_>) -> Check<T>,
) -> Check {
    let mut replay = Replay::open(recording, companions)?.with_spec(spec)?;
    let body = replay.body()?;
    let actual = inventory(recording, &mut replay, &body, format, project)?;
    verify(recording, dropped, &actual)
}

fn inventory<T: Debug>(
    recording: &str,
    replay: &mut Replay,
    body: &serde_json::Value,
    format: Format,
    project: impl Fn(&Fetch, &Leg<'_>) -> Check<T>,
) -> Check<BTreeSet<String>> {
    let baseline = replay
        .project(body, &project)?
        .map_err(|error| format!("{recording}: baseline replay failed: {error}"))?;
    if replay
        .project(&serde_json::Value::from(""), &project)?
        .is_ok_and(|empty| empty == baseline)
    {
        return Err(
            format!("{recording}: clearing the recorded body did not affect the adapter").into(),
        );
    }
    body::dropped(body, format, |candidate| {
        Ok(replay
            .project(&candidate, &project)?
            .is_ok_and(|projection| projection == baseline))
    })
}

fn verify(recording: &str, dropped: &str, actual: &BTreeSet<String>) -> Check {
    let expected: BTreeSet<_> = dropped
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect();
    if *actual != expected {
        return Err(format!(
            "{recording} dropped fields changed\n{}",
            actual
                .iter()
                .map(|path| format!("DROPPED {path}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
        .into());
    }
    Ok(())
}

// A fresh replay runs the actual parser and adapter mapping for every removal.
macro_rules! source {
    ($name:ident, $recording:literal, |$leg:ident| $projection:expr) => {
        source!($name, $recording, Format::Json, false, |_fetch, $leg| {
            $projection
        })
    };
    ($name:ident, $recording:literal, $format:expr, $companions:expr,
        |$fetch:ident, $leg:ident| $projection:expr) => {
        trial(stringify!($name), || {
            check(
                $recording,
                $format,
                $companions,
                include_str!(concat!(stringify!($name), ".txt")),
                |$fetch, $leg| Ok($projection?),
            )
        })
    };
}

macro_rules! inventory_trials {
    ($($case:expr),+ $(,)?) => {
        pub(super) fn trials() -> Vec<libtest_mimic::Trial> {
            vec![$($case),+]
        }
    };
}

fn trial(name: &str, run: impl FnOnce() -> Check + Send + 'static) -> Trial {
    super::trial(&format!("dropped-fields/{name}"), move || {
        run().map_err(Into::into)
    })
}

pub(super) fn trials() -> Vec<Trial> {
    let mut cases = sources::trials();
    cases.extend(bundles::trials());
    cases.extend(private::trials());
    cases.extend(auxiliary::requests().into_iter().map(|(_, trial)| trial));
    cases.extend([
        trial("alphagenome", protobuf::alphagenome),
        trial("purple_book", local::purple_book),
        trial(
            "every_structured_request_has_an_inventory",
            every_structured_request_has_an_inventory,
        ),
    ]);
    cases
}

mod auxiliary;
mod bundles;
mod documents;
mod local;
mod private;
mod protobuf;
mod sources;

#[expect(
    clippy::disallowed_methods,
    reason = "Read the inventory filenames to check their coverage of the source registry"
)]
fn every_structured_request_has_an_inventory() -> Check {
    use biomcp_adapters::{interpro, registry, semantic_scholar};
    use biomcp_types::Source;

    let extra = auxiliary::requests();
    let mut registered = BTreeSet::new();
    for spec in registry::requests() {
        if let Some((_, trial)) = extra
            .iter()
            .find(|(request, _)| std::ptr::eq(*request, spec))
        {
            let name = trial
                .name()
                .strip_prefix("dropped-fields/")
                .ok_or("inventory name")?;
            assert!(
                registered.insert(name.to_owned()),
                "duplicate inventory {name}"
            );
        } else if std::ptr::eq(spec, &semantic_scholar::PUBLISHER) {
            // External publisher PDFs are unstructured article text from arbitrary admitted publishers.
        } else if std::ptr::eq(spec, &interpro::DOMAINS) {
            // The same InterPro page with a longer wait. It is inventoried once, as InterPro.
        } else if spec.source == Source::FdaSafetySignals
            && matches!(
                spec.base,
                "https://web.archive.org" | "https://wayback.archive-it.org"
            )
        {
            // Wayback and Archive-It return archived copies of FDA pages. The FDA list is
            // inventoried once, against its native FDA reply.
        } else {
            assert!(
                std::ptr::eq(biomcp_adapters::decl::decl(spec.source).spec, spec),
                "auxiliary request without an inventory: {} ({})",
                spec.source,
                spec.base,
            );
            registered.insert(spec.source.to_string().replace('-', "_"));
        }
    }
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dropped_fields");
    let mut inventories = BTreeSet::new();
    for entry in std::fs::read_dir(directory)? {
        let filename = entry?.file_name();
        if let Some(name) = filename.to_str().and_then(|name| name.strip_suffix(".txt")) {
            inventories.insert(name.to_owned());
        }
    }
    assert_eq!(
        inventories, registered,
        "structured request inventory coverage"
    );
    Ok(())
}
