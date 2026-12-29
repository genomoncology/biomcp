//! Select one offline snapshot and import only validated newer releases.
use super::decode::{FULL_ROSTER_SUFFIX, Release, ReleaseMonth, decode};
use super::notice::{self, unavailable_notice};
use super::stored::{Stored, is_unlinked};
use crate::decl::BundleReply;
use biomcp_fetch::{
    Bundle, CacheError, Fetch, Find, Freshness, KeyKind, KeyUse, Leg, RequestError, RowFormat,
    SourceError, SourceSpec,
};
use biomcp_types::{DrugSearch, PurpleBookPresentation, Reason, Source, SourceNotice};
use std::{
    collections::{BTreeSet, HashSet},
    marker::PhantomData,
    path::Path,
    time::Duration,
};

const SOURCE: Source = Source::PurpleBook;
pub(super) const NAME: &str = "purple-book";
const PATH: &str = "/downloads";
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
pub(super) use super::notice::HELP;

/// Local Purple Book source identity and attribution.
pub static SPEC: SourceSpec = SourceSpec {
    source: Source::PurpleBook,
    base: "https://purplebooksearch.fda.gov",
    terms: crate::fda_cdx::SPEC.terms,
    quota: &crate::quotas::FDA_WEBSITE,
    key: KeyUse::None,
    destinations: biomcp_fetch::Destinations::Primary,
    user_agent: None,
    deadline: Duration::from_secs(15),
    command_budget: None,
};
const BUNDLE: Bundle<Stored> = Bundle {
    spec: &SPEC,
    name: NAME,
    path: PATH,
    format: RowFormat::NativeCsv {
        max_bytes: MAX_FILE_BYTES,
    },
    fresh: Freshness::Days(31),
    row: PhantomData,
};

fn seed() -> Result<Release, RequestError> {
    decode(include_bytes!("seed.csv")).map_err(|_| biomcp_fetch::bad_reply(SOURCE, None))
}

struct Selected {
    rows: Vec<Stored>,
    month: ReleaseMonth,
    full_roster: bool,
}

/// Every row of the newest list, whatever keys the version that imported it stored.
fn snapshot(leg: &Leg<'_>) -> Result<Selected, RequestError> {
    let stored = leg.manual_rows(&BUNDLE, Find::PrefixOrUnindexed(KeyKind::Alias, ""))?;
    let seed = seed()?;
    if let Some((rows, info)) = stored {
        let date = info.data_date.as_deref().ok_or(CacheError::Encoding)?;
        let full_date = date.strip_suffix(FULL_ROSTER_SUFFIX);
        let month =
            ReleaseMonth::from_key(full_date.unwrap_or(date)).map_err(|_| CacheError::Encoding)?;
        if month > seed.month {
            return Ok(Selected {
                rows,
                month,
                full_roster: full_date.is_some(),
            });
        }
    }
    Ok(Selected {
        rows: seed.rows,
        month: seed.month,
        full_roster: true,
    })
}

pub(super) fn probe(leg: &Leg<'_>) -> Result<(), RequestError> {
    snapshot(leg).map(drop)
}

/// Matching presentations and the age of the snapshot searched.
#[derive(Debug)]
pub struct SnapshotSearch {
    /// FDA release month in the publisher's report.
    pub release_month: biodata::SourceReleaseDate,
    /// Matching licensed presentations in the snapshot.
    pub rows: Vec<PurpleBookPresentation>,
    /// Snapshot age and, for an empty result, its coverage and import instructions.
    pub notice: SourceNotice,
}

/// Search the roster of a named reference and any other license the query names directly.
pub fn search(leg: &Leg<'_>, query: &DrugSearch) -> Result<SnapshotSearch, RequestError> {
    let input = query.query().map_or("", biodata::Text::as_str);
    let upper = input.to_ascii_uppercase();
    let number = upper.strip_prefix("BLA").unwrap_or(&upper).trim();
    let key = if number.len() == 6 && number.bytes().all(|byte| byte.is_ascii_digit()) {
        format!("BLA{number}")
    } else {
        upper
    };
    let snapshot = snapshot(leg)?;
    let named = |row: &Stored| row.matches_reference(&key) || row.matches_product(&key);
    let unprefixed = !snapshot.rows.iter().any(named);
    // A named reference appears once, as the roster's reference, not as one of its items.
    let references: HashSet<_> = snapshot
        .rows
        .iter()
        .filter(|row| row.matches_reference(&key))
        .flat_map(Stored::reference_blas)
        .cloned()
        .collect();
    let names: BTreeSet<_> = snapshot
        .rows
        .iter()
        .filter_map(|row| row.reference_named(&key))
        .map(str::to_ascii_uppercase)
        .collect();
    let strength = query.strength().map(|value| strength_key(value.as_str()));
    let device = query.device();
    let fits = |row: &PurpleBookPresentation| {
        strength.as_ref().is_none_or(|strength| {
            row.strength
                .as_deref()
                .is_some_and(|cell| strength_key(cell) == *strength)
        }) && device.is_none_or(|device| {
            row.device
                .as_deref()
                .is_some_and(|cell| cell.eq_ignore_ascii_case(device.as_str()))
        })
    };
    let (found, others): (Vec<_>, Vec<_>) = snapshot.rows.into_iter().partition(|stored| {
        (stored.matches_reference(&key)
            || (stored.matches_product(&key) && !references.contains(&stored.row.bla))
            || (unprefixed && stored.matches_unprefixed(&key)))
            && fits(&stored.row)
    });
    let rows: Vec<_> = found.into_iter().map(|stored| stored.row).collect();
    let omitted = |leaves_out: &dyn Fn(&Stored) -> bool| {
        others
            .iter()
            .filter(|stored| leaves_out(stored))
            .map(|stored| &stored.row)
            .filter(|row| fits(row) && rows.iter().all(|found| found.bla != row.bla))
            .collect()
    };
    let beside = notice::Beside {
        unlinked: rows.iter().filter(|row| is_unlinked(row)).collect(),
        unlinked_omitted: omitted(&|stored| shares_name(stored, &names)),
        combined_omitted: omitted(&|stored| stored.combines(&key)),
        asked: input,
    };
    let release_month = snapshot.month.label();
    let notice = notice::for_search(
        leg,
        &snapshot.month,
        &release_month,
        snapshot.full_roster,
        rows.is_empty(),
        &beside,
    );
    Ok(SnapshotSearch {
        release_month: release_month.into(),
        rows,
        notice,
    })
}

/// Whether FDA names no reference product for a biosimilar that shares one of these proper names.
fn shares_name(stored: &Stored, names: &BTreeSet<String>) -> bool {
    stored
        .unlinked_base()
        .is_some_and(|base| names.contains(&base.to_ascii_uppercase()))
}

/// The BLAs among `blas` that the Purple Book names as the reference product of a biosimilar
/// or interchangeable license, read from the newest snapshot BioMCP holds.
pub fn reference_products(leg: &Leg<'_>, blas: &[&str]) -> Result<Vec<String>, RequestError> {
    let rows = snapshot(leg)?.rows;
    Ok(blas
        .iter()
        .map(|bla| bla.to_ascii_uppercase())
        .filter(|key| rows.iter().any(|row| row.matches_reference(key)))
        .collect())
}

fn strength_key(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<String>()
        .to_ascii_uppercase()
}

/// Import an FDA release from a local file, or explain manual synchronization.
pub fn sync_file(fetch: &Fetch, path: Option<&Path>) -> BundleReply {
    let leg = fetch.sync_leg(&SPEC);
    let result = if fetch.disabled(SOURCE) {
        Err((source_error(Reason::Disabled), ""))
    } else {
        path.map_or_else(
            || Err((source_error(Reason::Unsupported), HELP)),
            |path| import(&leg, path),
        )
    };
    let (result, message, month) = match result {
        Ok((info, month)) => (
            Ok(crate::mapped::bundle_sync(SOURCE, info)),
            "",
            Some(month),
        ),
        Err((error, message)) => match snapshot(&leg) {
            Ok(active) => (Err(error), message, Some(active.month)),
            Err(_) => (Err(error), message, None),
        },
    };
    let notice = month.map_or_else(unavailable_notice, |month| {
        notice::for_sync(&leg, &month, message)
    });
    BundleReply::Manual(result, notice)
}

fn import(
    leg: &Leg<'_>,
    path: &Path,
) -> Result<(biomcp_fetch::BundleInfo, ReleaseMonth), (RequestError, &'static str)> {
    const UNREADABLE: &str = "The requested release file is unavailable or unreadable.";
    const INVALID: &str = "The requested release is unavailable because the file is not a valid complete FDA monthly Purple Book CSV.";
    let body = leg
        .read_manual_file(path, MAX_FILE_BYTES)
        .map_err(|error| {
            if error == RequestError::Cache(CacheError::Limit) {
                (source_error(Reason::BadReply), INVALID)
            } else {
                (error, UNREADABLE)
            }
        })?;
    let release = decode(&body).map_err(|_| (source_error(Reason::BadReply), INVALID))?;
    let seed = seed().map_err(|error| (error, ""))?;
    let bundled_date = format!("{}{FULL_ROSTER_SUFFIX}", seed.date);
    let mut info = leg
        .import_manual_rows(&BUNDLE, &release.rows, body.len() as u64, &bundled_date)
        .map_err(|error| (error, "The requested release could not be stored."))?
        .ok_or((
            source_error(Reason::Rejected),
            "The supplied release is not newer than the active snapshot.",
        ))?;
    info.data_date = Some(release.date.into());
    Ok((info, release.month))
}

fn source_error(reason: Reason) -> RequestError {
    SourceError {
        source: SOURCE,
        reason,
        status: None,
        tls_cause: None,
        retry_after: None,
    }
    .into()
}
