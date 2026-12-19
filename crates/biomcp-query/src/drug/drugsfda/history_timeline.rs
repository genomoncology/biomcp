//! Assemble the label timeline from published FDA submission documents.
use super::history::text;
use crate::{Ctx, Outcome, status};
use biomcp_adapters::drugsfda as source;
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{DrugFdaDocument, DrugFdaSubmission, DrugNameMatch, Source, SourceState};
use std::collections::{BTreeMap, btree_map::Entry};

/// One label version: a distinct label PDF and the supplement it came with.
pub(super) struct Version {
    pub(super) approved: Option<biodata::PartialDate>,
    pub(super) submission: biodata::Text,
    pub(super) label: Option<biodata::Text>,
    pub(super) letter: Option<biodata::Text>,
    pub(super) document_id: Option<biodata::Text>,
    pub(super) change: Option<biodata::Text>,
}

/// Include Type 9 approvals for a product whose original document was indexed as a supplement.
pub(super) fn timeline(
    cx: &Ctx<'_>,
    row: &source::Application,
    deadline: Deadline<'_>,
    out: &mut Outcome,
) -> Result<(Vec<Version>, bool), RequestError> {
    let (submissions, _) = row.submissions((None, None), 0, u32::MAX)?;
    let id = row.header().id.to_string();
    let mut versions = Versions::default();
    let mut aliased = false;
    for submission in submissions.iter() {
        let original = original_letter(submission, &id);
        aliased |= original && is_kind(submission, "SUPPL");
        versions.add(submission, original, None)?;
    }
    let gap = aliased && !related(cx, row, &id, deadline, out, &mut versions)?;
    Ok((versions.finish(), gap))
}

fn related(
    cx: &Ctx<'_>,
    row: &source::Application,
    id: &str,
    deadline: Deadline<'_>,
    out: &mut Outcome,
    versions: &mut Versions,
) -> Result<bool, RequestError> {
    let Some(brand) = row.candidate().application.name else {
        return Ok(false);
    };
    let leg = cx.fetch.leg(&source::SPEC, deadline).fresh(cx.fresh);
    let result = source::search_names(&leg, &brand, 50, 0);
    let observed = status::source(
        Source::Drugsfda,
        leg.finish(),
        result.as_ref().err().copied(),
    );
    let Some(report) = out
        .sources
        .iter_mut()
        .find(|s| s.source == Source::Drugsfda)
    else {
        return Ok(false);
    };
    let complete = observed.state == SourceState::Ok;
    if !complete {
        report.guide(
            "Could not check for separate FDA approvals consolidated into this application.",
        );
    }
    report.notices.extend(observed.notices);
    let page = match result {
        Ok(page) => page,
        Err(error) => {
            status::missing(
                out,
                text("/result/versions")?,
                Source::Drugsfda,
                status::reason(error),
            );
            return Ok(false);
        }
    };
    out.problems.extend(page.problems);
    let complete = complete
        && page.refusals == biomcp_adapters::Refusal::None
        && page.total == page.records.len() as u64;
    if !complete {
        return Ok(false);
    }
    let products = row.candidate().application.products;
    for other in page.records {
        let candidate = other.candidate();
        let application = candidate.id.to_string();
        if application == id
            || !candidate
                .application
                .name
                .as_ref()
                .is_some_and(|name| DrugNameMatch::same_identity(name.as_str(), brand.as_str()))
            || !candidate.application.products.iter().any(|product| {
                !product.active_ingredients.is_empty()
                    && products
                        .iter()
                        .any(|original| original.active_ingredients == product.active_ingredients)
            })
        {
            continue;
        }
        let (submissions, _) = other.submissions((None, None), 0, u32::MAX)?;
        for submission in submissions.iter().filter(|s| consolidated(s)) {
            versions.add(submission, false, Some(&application))?;
        }
    }
    Ok(true)
}

fn consolidated(submission: &DrugFdaSubmission) -> bool {
    is_kind(submission, "ORIG")
        && submission
            .submission_class_code
            .as_ref()
            .is_some_and(|class| class.as_str() == "TYPE 9")
        && approved(submission).is_some()
}

fn is_kind(submission: &DrugFdaSubmission, kind: &str) -> bool {
    submission
        .event
        .kind
        .as_ref()
        .is_some_and(|value| value.as_str() == kind)
}

fn original_letter(submission: &DrugFdaSubmission, id: &str) -> bool {
    if submission.submission_number.as_str() != "1" {
        return false;
    }
    let Some(number) = id.get(3..) else {
        return false;
    };
    let expected = format!("{number}Orig1s000ltr.pdf");
    letter(submission).is_some_and(|url| url.as_str().rsplit('/').next() == Some(&expected))
}

fn approved(submission: &DrugFdaSubmission) -> Option<biodata::PartialDate> {
    submission
        .event
        .status
        .as_ref()
        .filter(|status| status.as_str() == "AP")
        .and_then(|_| submission.event.dates.first().and_then(|d| d.date.date()))
}

fn letter(submission: &DrugFdaSubmission) -> Option<biodata::Text> {
    of(
        submission.application_docs.as_deref().unwrap_or_default(),
        "Letter",
    )
    .find_map(|doc| doc.url.clone())
}

#[derive(Default)]
struct Versions {
    unlinked: Vec<Version>,
    linked: BTreeMap<String, Version>,
}

impl Versions {
    fn add(
        &mut self,
        submission: &DrugFdaSubmission,
        original: bool,
        related: Option<&str>,
    ) -> Result<(), RequestError> {
        let kind = if original {
            "ORIG"
        } else {
            submission.event.kind.as_ref().map_or("", |k| k.as_str())
        };
        let name = format!("{kind} {}", submission.submission_number);
        let name = match related {
            Some(id) => text(&format!("{id} {name}"))?,
            None => text(name.trim())?,
        };
        let change = submission
            .submission_class_code_description
            .clone()
            .or_else(|| submission.submission_class_code.clone());
        let docs = submission.application_docs.as_deref().unwrap_or_default();
        let mut labels = of(docs, "Label").peekable();
        if labels.peek().is_none() && related.is_some() {
            self.unlinked.push(Version {
                approved: approved(submission),
                submission: name,
                label: None,
                letter: letter(submission),
                document_id: None,
                change,
            });
            return Ok(());
        }
        for label in labels {
            let version = Version {
                approved: approved(submission),
                submission: name.clone(),
                label: label.url.clone(),
                letter: letter(submission),
                document_id: Some(label.id.clone()),
                change: change.clone(),
            };
            if let Some(url) = &label.url {
                match self.linked.entry(document(url.as_str()).to_owned()) {
                    Entry::Vacant(entry) => {
                        entry.insert(version);
                    }
                    Entry::Occupied(mut entry) => {
                        let rank = |v: &Version| (v.approved.is_none(), version_key(v));
                        if rank(&version) < rank(entry.get()) {
                            entry.insert(version);
                        }
                    }
                }
            } else {
                self.unlinked.push(version);
            }
        }
        Ok(())
    }

    fn finish(self) -> Vec<Version> {
        let mut found = self.unlinked;
        found.extend(self.linked.into_values());
        found.sort_by_cached_key(version_key);
        found
    }
}

/// One document under the links Drugs@FDA gives it: without its scheme or a `#page=` part.
fn document(url: &str) -> &str {
    let url = url.split('#').next().unwrap_or(url);
    url.strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url)
}

/// FDA Reference ID 4271150 has two archive copies. The application-linked PDF has
/// image-only pages for the contents and the full boxed warning. Use FDA's text-bearing copy
/// for that warning, retaining the same submission, approval date and one-PDF read.
pub(super) fn readable_boxed_warning(versions: &mut [Version]) -> Result<(), RequestError> {
    const ORIGINAL: &str =
        "www.accessdata.fda.gov/drugsatfda_docs/label/2018/207924Orig1s000lbl.pdf";
    const TEXT_COPY: &str =
        "https://www.accessdata.fda.gov/drugsatfda_docs/label/2018/207924s000lbl.pdf";
    for version in versions {
        if version
            .label
            .as_ref()
            .is_some_and(|url| document(url.as_str()) == ORIGINAL)
        {
            version.label = Some(text(TEXT_COPY)?);
        }
    }
    Ok(())
}

fn version_key(v: &Version) -> (Option<String>, usize, String) {
    let n = v
        .submission
        .as_str()
        .rsplit(' ')
        .next()
        .unwrap_or_default()
        .trim_start_matches('0');
    (v.approved.map(|d| d.to_string()), n.len(), n.to_owned())
}

/// The documents of one kind, including those without a link.
fn of<'a>(
    docs: &'a [DrugFdaDocument],
    kind: &'a str,
) -> impl Iterator<Item = &'a DrugFdaDocument> + 'a {
    docs.iter()
        .filter(move |d| d.r#type.as_ref().is_some_and(|t| t.as_str() == kind))
}
