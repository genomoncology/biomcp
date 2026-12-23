//! Tell a label section name BioMCP does not know from a known section the label lacks.
//! A call naming only unknown sections is refused before any source is read; beside a known
//! section, each unknown name makes its own part `partial` (1638).
use crate::{Action, Outcome, status};
use biomcp_adapters::ema::smpc;
use biomcp_types::{DrugGet, DrugSection, DrugSource, Problem, ProblemCode, Request, Source};
use biomcp_types::{Step, StepKind, UsageError};

/// Refuse a label read whose every section name is unknown.
pub(crate) fn check(action: &Action) -> Result<(), UsageError> {
    let Action::Run { request, .. } = action else {
        return Ok(());
    };
    let (query, inputs) = match request {
        Request::GetDrug(query) => (query.clone(), Vec::new()),
        Request::GetDrugBatch(batch) => match batch.item_request(0) {
            Ok(Request::GetDrug(query)) => (query, batch.input().to_vec()),
            _ => return Ok(()),
        },
        _ => return Ok(()),
    };
    let parts = query.parts().unwrap_or_default();
    let mut unknown: Vec<&str> = Vec::new();
    for part in &parts {
        if part.sections() != [DrugSection::Label] {
            continue;
        }
        let Some(name) = part.label_section().map(|name| name.as_str().trim()) else {
            continue;
        };
        if known(part, name) {
            return Ok(());
        }
        if !unknown.contains(&name) {
            unknown.push(name);
        }
    }
    if unknown.is_empty() {
        return Ok(());
    }
    // One call lists several drugs' labels; SPL sets searched together are each read alone.
    let next = if !inputs.is_empty() {
        vec![list(
            inputs.iter().map(|input| input.as_str().into()),
            &query,
        )]
    } else if query.label_batch().is_empty() {
        vec![list([query.input().as_str().into()], &query)]
    } else {
        let sets = query.label_batch().iter();
        sets.map(|id| list([id.to_string().into()], &query))
            .collect()
    };
    Err(UsageError::LabelSectionUnknown {
        source: query.source().source(),
        names: unknown.join(", "),
        next,
    })
}

/// The plain label read, which lists the label's sections.
fn list(inputs: impl IntoIterator<Item = Box<str>>, query: &DrugGet) -> Step {
    let mut args: Vec<Box<str>> = vec!["get".into(), "drug".into()];
    args.extend(inputs);
    args.extend(["label", "--source", query.source().as_str()].map(Into::into));
    Step {
        kind: StepKind::Configure,
        args: args.into(),
        options: Default::default(),
    }
}

/// Whether the source's labels use this section name. `--find` searches whole sections, so
/// there a subsection selector names none.
fn known(query: &DrugGet, name: &str) -> bool {
    match query.source() {
        DrugSource::OpenfdaLabel => {
            let field = match name.split_once(':') {
                Some((field, _)) if query.label_find().is_empty() => field.trim(),
                _ => name,
            };
            biomcp_types::openfda_label_field(field).is_some()
        }
        DrugSource::Ema => smpc::known_section(name),
        _ => true,
    }
}

/// Name the unknown section in the part that asked for it, which is then not `complete`.
pub(super) fn report(out: &mut Outcome, source: Source, name: &str) {
    out.problems.push(Problem {
        source,
        record: None,
        field: format!("label_section: {name}").into(),
        code: ProblemCode::ValueUnknown,
    });
    if out.status() == biomcp_types::Status::Complete {
        status::item(out, true, false, true);
    }
    status::missing(out, biodata::text!("/result/label"), source, None);
}

/// Say that the name, not the label, is at fault.
pub(super) fn hint(source: Source, name: &str) -> String {
    let user = if source == Source::Ema {
        "European labels use"
    } else {
        "BioMCP knows"
    };
    format!(
        "{name} is not a section name {user}; sections lists the sections this label has, and label_section (--label-section on the command line) reads one"
    )
}
