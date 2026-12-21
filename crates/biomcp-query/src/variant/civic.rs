use crate::{Ctx, status};

use biomcp_adapters::civic::ProfileMatch;
use biomcp_fetch::{Deadline, RequestError};
use biomcp_types::{
    CivicMembership, Problem, Reason, Section, Source, SourceOutcome, SourceRecord, SourceStatus,
    VariantCivic, VariantGet, VariantHeader, VariantNamespace,
};

const JOIN_HINT: &str = "A CIViC profile may exist even when this allele cannot be joined. Use its CIViC profile ID or exact name with civic alone.";

pub(super) fn section(
    cx: &Ctx<'_>,
    query: &VariantGet,
    candidates: &[VariantHeader],
    deadline: Deadline<'_>,
) -> (
    Section<VariantCivic>,
    Vec<SourceOutcome>,
    Vec<Problem>,
    Option<RequestError>,
    bool,
) {
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::civic::SPEC, deadline)
        .fresh(cx.fresh);
    let result = candidates.first().map_or_else(
        || {
            Err(biomcp_fetch::SourceError {
                source: Source::Civic,
                reason: Reason::NoJoinId,
                status: None,
                tls_cause: None,
                retry_after: None,
            }
            .into())
        },
        |candidate| biomcp_adapters::civic::variant(&leg, query, candidate),
    );
    let error = result.as_ref().err().copied();
    let incomplete = result.as_ref().is_ok_and(|mapped| {
        mapped.refusals == biomcp_adapters::Refusal::Refused
            || mapped.value.profiles.iter().any(|profile| {
                profile
                    .statements
                    .iter()
                    .any(|claim| biomcp_types::civic_mapping_incomplete(claim, &mapped.problems))
            })
    });
    let mut source = status::source(Source::Civic, leg.finish(), error);
    let no_join = error.and_then(crate::status::reason) == Some(Reason::NoJoinId)
        || query.input().namespace() != VariantNamespace::CivicProfile
            && result.as_ref().is_ok_and(|mapped| {
                (query.civic_profile().is_some() || !mapped.value.profiles.is_empty())
                    && mapped
                        .value
                        .profiles
                        .iter()
                        .all(|profile| profile.membership == CivicMembership::Candidate)
            });
    if no_join {
        source.set_status(SourceStatus::Failed(Some(Reason::NoJoinId)));
        source.guide(JOIN_HINT);
    }
    let (value, problems) = match result {
        Ok(mapped) => (
            if no_join {
                Section::unavailable(Source::Civic, Reason::NoJoinId)
            } else if mapped.value.profiles.is_empty() && mapped.value.near.is_empty() {
                Section::Empty {
                    source: Source::Civic,
                    record: if mapped.value.page.total == 0 {
                        empty_record(query, candidates.first(), &mut source)
                    } else {
                        None
                    },
                }
            } else {
                Section::Data {
                    source: Source::Civic,
                    data: mapped.value,
                }
            },
            mapped.problems,
        ),
        Err(error) => (
            Section::unavailable(
                Source::Civic,
                crate::status::reason(error).unwrap_or(biomcp_types::Reason::Unavailable),
            ),
            Vec::new(),
        ),
    };
    (
        value,
        vec![source],
        problems,
        error.and_then(status::local),
        incomplete,
    )
}

fn empty_record(
    query: &VariantGet,
    candidate: Option<&VariantHeader>,
    source: &mut SourceOutcome,
) -> Option<SourceRecord> {
    if let Some(id) = query.input().civic_profile_id() {
        return SourceRecord::asked(Some("civic-molecular-profile"), id);
    }
    let allele = biomcp_adapters::civic::allele(candidate?)?;
    source.guide("CIViC returned no profile joined to this CAid. Other CIViC profiles may exist for related alleles.");
    SourceRecord::asked(None, allele)
}

pub(super) fn absent_profile(query: &VariantGet, candidates: &[VariantHeader]) -> bool {
    query.input().civic_profile_id().is_some()
        && matches!(
            candidates
                .first()
                .and_then(|candidate| candidate.sections.as_ref())
                .and_then(|sections| sections.civic.as_ref()),
            Some(Section::Empty {
                record: Some(_),
                ..
            })
        )
}

/// The exact-name profile lookup a selected `civic_profile` is checked against.
pub(super) enum ProfileCheck {
    /// The selected profile is not the input's; the reply names the input's profile or both options.
    Refused(Box<crate::Outcome>),
    /// The lookup failed; the CIViC section reports that failure.
    Failed(Box<(SourceOutcome, RequestError)>),
}

/// A selected profile that is not the one an exact-name input names is refused with the input's
/// own profile ID, or with both options when no profile has that name, never answered as a
/// complete empty page (1251). Numeric inputs are refused before any source is read. `None`
/// means the section reads as usual.
pub(super) fn profile_check(
    cx: &Ctx<'_>,
    query: &VariantGet,
    deadline: Deadline<'_>,
) -> Option<ProfileCheck> {
    query.civic_profile()?;
    if query.input().namespace() != VariantNamespace::CivicProfile
        || query.input().as_str().parse::<u64>().is_ok()
    {
        return None;
    }
    let leg = cx
        .fetch
        .leg(&biomcp_adapters::civic::SPEC, deadline)
        .fresh(cx.fresh);
    let found = biomcp_adapters::civic::other_profile(&leg, query);
    let error = found.as_ref().err().copied();
    let source = status::source(Source::Civic, leg.finish(), error);
    let (argument, valid_values) = match (found, error) {
        (_, Some(error)) => return Some(ProfileCheck::Failed(Box::new((source, error)))),
        (Ok(ProfileMatch::Other(id)), None) => ("--civic-profile", Ok(vec![id])),
        (Ok(ProfileMatch::Missing), None) => ("input", both()),
        _ => return None,
    };
    let valid_values = match valid_values {
        Ok(values) => values,
        Err(_) => {
            let error = RequestError::from(biomcp_fetch::SourceError {
                source: Source::Civic,
                reason: Reason::BadReply,
                status: None,
                tls_cause: None,
                retry_after: None,
            });
            return Some(ProfileCheck::Failed(Box::new((source, error))));
        }
    };
    Some(ProfileCheck::Refused(Box::new(refused(
        argument,
        valid_values,
        vec![source],
    ))))
}

/// The input and `--civic-profile`, named together when the profile does not belong to the input.
fn both() -> Result<Vec<biodata::Text>, biodata::Error> {
    ["input", "--civic-profile"]
        .into_iter()
        .map(biodata::Text::new)
        .collect()
}

fn refused(
    argument: &str,
    valid_values: Vec<biodata::Text>,
    sources: Vec<SourceOutcome>,
) -> crate::Outcome {
    let mut out = status::ready(biomcp_types::ReplyData::Usage(
        biomcp_types::UsageError::Arguments(biomcp_types::UsageArguments {
            argument: Some(argument.into()),
            message: Some(if argument == "input" {
                biomcp_types::ErrorMessage::ArgumentCombination
            } else {
                biomcp_types::ErrorMessage::ArgumentValue
            }),
            valid_values: Some(valid_values.into()),
            next: Vec::new(),
        }),
    ));
    out.sources = sources;
    out
}

/// An allele input whose every candidate CIViC read came back without the selected profile is
/// refused naming the input and `--civic-profile`, never answered as an empty page (1251). With
/// the profile selected, the CIViC read of a candidate that has a CAid is unavailable for want of
/// a join only when that profile carries neither the allele nor its protein change. A candidate
/// `page` that leaves some candidates out is never refused, since one of them may carry it.
pub(super) fn mismatch(
    query: &VariantGet,
    candidates: &[VariantHeader],
    sources: &[SourceOutcome],
    page: Option<&biomcp_types::PageInfo>,
) -> Option<crate::Outcome> {
    query.civic_profile()?;
    let complete =
        page.is_none_or(|page| page.offset == 0 && u64::from(page.returned) == page.total);
    let mismatched = |candidate: &VariantHeader| {
        biomcp_adapters::civic::allele(candidate).is_some()
            && matches!(
                candidate.sections.as_ref().and_then(|s| s.civic.as_ref()),
                Some(Section::Unavailable {
                    source: Source::Civic,
                    reason: Reason::NoJoinId,
                })
            )
    };
    if !complete
        || query.input().namespace() == VariantNamespace::CivicProfile
        || candidates.is_empty()
        || !candidates.iter().all(mismatched)
    {
        return None;
    }
    let sources = sources
        .iter()
        .filter(|source| source.source == Source::Civic)
        .cloned()
        .collect();
    // The refusal stands even if its option names could not be listed.
    let values = both().unwrap_or_default();
    Some(refused("input", values, sources))
}
