//! Find the eEML medicine by name, then read its JSON-LD medicine and recommendation pages.
use super::matching::matching_medicine;
use super::medicine::Medicine;
use super::raw::Recommendation;
use super::search::medicines;
use crate::{Mapped, Refusal, mapped::Problems, quotas};
use biomcp_fetch::{
    BadReply, Endpoint, Freshness, Input, KeyUse, Leg, PathSegment, Read, RequestError, SourceSpec,
};
use biomcp_types::{
    DrugEssentialMedicineListing, DrugEssentialMedicines, DrugHeader, DrugRecords, DrugSource,
    Section, Source, Use,
};
use std::time::Duration;

/// The eEML is CC BY 3.0 IGO, commercial use included, but not for advertising or promoting
/// commercial products or suggesting WHO endorsement (<https://list.essentialmeds.org/licencing>).
pub static SPEC: SourceSpec = SourceSpec {
    source: Source::WhoEml,
    base: super::raw::BASE,
    terms: biomcp_fetch::Terms {
        name: "CC BY 3.0 IGO; not for promoting commercial products or implying WHO endorsement",
        url: "https://list.essentialmeds.org/licencing",
        usage: Use::Attribution,
    },
    quota: &quotas::WHO_EML,
    key: KeyUse::None,
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    // Each listing's status is on its own page, read at one a second, so a medicine with many
    // applications (pembrolizumab: 14 pages) needs a longer leg and command than the default.
    deadline: Duration::from_secs(60),
    command_budget: Some(Duration::from_secs(60)),
};
const MEDICINE: Endpoint = SPEC.get("/medicines").fresh(Freshness::Days(7));
const RECOMMENDATION: Endpoint = SPEC.get("/recommendations").fresh(Freshness::Days(7));
const HINT: &str = "WHO electronic Essential Medicines List (eEML), World Health Organization, \
                    2020. https://list.essentialmeds.org/ (beta version 1.0). Licence: CC BY 3.0 \
                    IGO. WHO says the PDF Model Lists (EML and EMLc) are the binding versions and \
                    the eEML may differ from them. Listings only: rejected applications are left out.";

/// Scope shared by medicine searches and listing reads.
pub const LISTINGS_SCOPE: &str = "eEML Model List listings only. Removed medicines and rejected applications are hidden. WHO's PDF lists are binding.";

/// One lookup of the visible Model List listings.
#[derive(Debug)]
pub struct Listings {
    /// A selected medicine and its requested listings page, if visible.
    pub medicine: Mapped<Option<DrugEssentialMedicines>>,
    /// The source explicitly hid every hit for the typed search.
    pub hidden: bool,
}

/// One page of eEML listings by name or eEML number.
pub fn essential_medicines(
    leg: &Leg<'_>,
    input: &str,
    limit: u32,
    offset: u32,
) -> Result<Listings, RequestError> {
    let mut out = Mapped {
        value: None,
        problems: Vec::new(),
        refusals: Refusal::None,
    };
    let (number, hidden) = if input.bytes().all(|b| b.is_ascii_digit()) {
        (Some(input.to_owned()), false)
    } else {
        let search = medicines(leg, input)?;
        let number = matching_medicine(&search.hits, input).map(|header| header.id.to_string());
        (number, search.hidden)
    };
    let Some(number) = number else {
        return Ok(Listings {
            medicine: out,
            hidden,
        });
    };
    let segment = PathSegment::new(&number).map_err(RequestError::Input)?;
    let medicine: Medicine = leg
        .call(
            &MEDICINE.clone().with_segments(&[segment]),
            Input::Params(&[]),
            Read::<Medicine>::json().check(&|reply| check_id(&reply.id, "/medicines", &number)),
        )?
        .value;
    let mut cx = Problems {
        source: Source::WhoEml,
        record: crate::mapped::record(&number),
        list: Vec::new(),
    };
    let listed = medicine
        .map(&mut cx)
        .map_err(|_| biomcp_fetch::bad_reply(Source::WhoEml, None))?;
    let all = listings(leg, &listed.numbers, &mut cx)?;
    let total = all.len() as u64;
    let mut records: Vec<DrugEssentialMedicineListing> = all
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .collect();
    // Listings for related indications often share one Committee text; a page gives it once.
    let mut previous = None;
    for listing in &mut records {
        if listing.committee.is_some() && listing.committee == previous {
            listing.committee = None;
        } else {
            previous.clone_from(&listing.committee);
        }
    }
    let data = DrugRecords {
        offset,
        total: Some(total),
        truncated: None,
        records: records.into(),
        release: unstated_release(),
        content_revision: None,
        retrieved: None,
    };
    let listings = if total == 0 {
        Section::Empty {
            source: Source::WhoEml,
            record: None,
        }
    } else {
        Section::Data {
            source: Source::WhoEml,
            data,
        }
    };
    out.value = Some(DrugEssentialMedicines {
        identity: header(&number, listed.name)?,
        listings,
        hint: crate::mapped::record(HINT),
    });
    out.problems = cx.list;
    Ok(Listings {
        medicine: out,
        hidden,
    })
}

/// Every Model List listing among the medicine's recommendations, in order. The status of each
/// is on its own page, so every page is read: the medicine page also links rejected
/// applications, and the total counts listings only.
fn listings(
    leg: &Leg<'_>,
    numbers: &[(u32, bool)],
    cx: &mut Problems,
) -> Result<Vec<DrugEssentialMedicineListing>, RequestError> {
    let mut listings = Vec::new();
    for (id, alternative) in numbers {
        let number = id.to_string();
        let segment = PathSegment::new(&number).map_err(RequestError::Input)?;
        let recommendation: Recommendation = leg
            .call(
                &RECOMMENDATION.clone().with_segments(&[segment]),
                Input::Params(&[]),
                Read::<Recommendation>::json()
                    .check(&|reply| check_id(&reply.id, "/recommendations", &number)),
            )?
            .value;
        let url = format!("{}/recommendations/{id}", SPEC.base);
        listings.extend(recommendation.map(*id, &url, *alternative, cx));
    }
    Ok(listings)
}

fn check_id(observed: &str, path: &str, number: &str) -> Result<(), BadReply> {
    let observed = observed.strip_prefix(SPEC.base).unwrap_or(observed);
    if observed == format!("{path}/{number}") {
        Ok(())
    } else {
        Err(BadReply)
    }
}

/// The eEML medicine's identity: its number, name and page.
pub(super) fn header(
    number: &str,
    name: Option<biodata::Text>,
) -> Result<DrugHeader, RequestError> {
    Ok(DrugHeader {
        name_resolution: None,
        matched_name: None,
        matched_sentence: None,
        currency_notice: None,
        name_status: None,
        application_type_status: None,
        identity: {
            let mut converted = biodata::DrugIdentity::new(
                number
                    .parse()
                    .map_err(|_| biomcp_fetch::bad_reply(Source::WhoEml, None))?,
                DrugSource::WhoEml.source().text(),
                biodata::DrugIdentityLevel::Unknown,
            );
            converted.name = name;

            converted.url = crate::mapped::record(format!("{}/medicines/{number}", SPEC.base));
            converted
        },
    })
}

#[cfg(test)]
#[path = "matching_tests.rs"]
mod matching_tests;

/// The WHO eEML states no database release for its listings.
fn unstated_release() -> biodata::SourceRelease {
    biodata::SourceRelease::default()
}
