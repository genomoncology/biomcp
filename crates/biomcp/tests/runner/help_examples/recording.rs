//! Recording: run each page live, save its replies when they also replay, and keep out the
//! replies whose source terms forbid saving them.
use super::{Outcome, Page, RETRY_PAUSE, Replies, SAVED_REPLIES, run_page, run_pages_keeping};
use crate::runner::{launch, saved_terms};
use serde_json::Value;
use std::path::Path;

/// Record every page live and save the replies of the pages whose examples all answered. When
/// every page answered, the saved replies are replaced; otherwise the answered pages' replies
/// are written over the old ones and the failures are reported, so a rerun can finish the rest.
pub(super) fn record(pages: &[Page]) -> (Vec<String>, Vec<String>) {
    let (mut failures, keyed, kept) = run_pages_keeping(pages, record_page);
    let saved = launch::checkout().join("../../tests").join(SAVED_REPLIES);
    if failures.is_empty() {
        match std::fs::remove_dir_all(&saved) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => failures.push(format!("{}: {error}", saved.display())),
        }
    }
    let written = kept.iter().try_for_each(|page| {
        copy_tree(page.path(), &saved)?;
        // Replay reads this as today, so recorded publisher dates never age past their limits.
        std::fs::write(saved.join("today.txt"), format!("{}\n", today()))
    });
    // Saved replies kept from an earlier recording follow the same terms.
    let written = written.and_then(|()| {
        if saved.exists() {
            drop_synthetic(&saved)
        } else {
            Ok(())
        }
    });
    if let Err(error) = written {
        failures.push(format!("{}: {error}", saved.display()));
    }
    (failures, keyed)
}

/// Record one page live, each example into its own folder because a recording folder accepts
/// one process, and keep the merged folder only when every example answered live and again from
/// the merged folder, so a passing outage never becomes a saved reply. Two more tries absorb such
/// an outage.
fn record_page(page: &str, examples: &[Vec<String>]) -> Outcome {
    let mut outcome = (vec![format!("help {page}: not recorded")], Vec::new(), None);
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(RETRY_PAUSE);
        }
        let scratch = match tempfile::Builder::new().prefix("biomcp-help-").tempdir() {
            Ok(scratch) => scratch,
            Err(error) => return (vec![format!("help {page}: {error}")], Vec::new(), None),
        };
        let (failed, keyed) = run_page(page, examples, Replies::Recording(scratch.path()));
        if !failed.is_empty() {
            outcome = (failed, keyed, None);
            continue;
        }
        let merged = tempfile::Builder::new()
            .prefix("biomcp-help-")
            .tempdir()
            .and_then(|merged| {
                // Steps are named in run order, so a later step's reply wins.
                let mut steps: Vec<_> = std::fs::read_dir(scratch.path())?
                    .map(|entry| entry.map(|entry| entry.path()))
                    .collect::<Result<_, _>>()?;
                steps.sort();
                for step in steps.iter().filter(|step| step.is_dir()) {
                    copy_tree(step, merged.path())?;
                }
                drop_synthetic(merged.path())?;
                Ok(merged)
            });
        let merged = match merged {
            Ok(merged) => merged,
            Err(error) => return (vec![format!("help {page}: {error}")], keyed, None),
        };
        // A recording is kept only when the page also passes replaying it.
        let (replayed, unchecked) = run_page(page, examples, Replies::Saved(merged.path()));
        if replayed.is_empty() {
            return (failed, unchecked, Some(merged));
        }
        let replayed = replayed
            .into_iter()
            .map(|failure| format!("{failure} (replaying it)"));
        outcome = (replayed.collect(), keyed, None);
    }
    outcome
}

/// Remove the recordings whose source or fields the repository may hold only as synthetic
/// replies (`saved_terms`), with their binary bodies; replaying then skips their examples.
fn drop_synthetic(folder: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            drop_synthetic(&path)?;
            continue;
        }
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let record: Value = serde_json::from_slice(&std::fs::read(&path)?).unwrap_or(Value::Null);
        if saved_terms::synthetic_recording(&record).is_none() {
            continue;
        }
        let stem = path
            .file_stem()
            .map(|stem| format!("{}-", stem.to_string_lossy()));
        if let (Some(stem), Some(parent)) = (stem, path.parent()) {
            for sibling in std::fs::read_dir(parent)? {
                let sibling = sibling?;
                if sibling.file_name().to_string_lossy().starts_with(&stem) {
                    std::fs::remove_file(sibling.path())?;
                }
            }
        }
        std::fs::remove_file(&path)?;
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_name() == ".record-owner" {
            continue;
        }
        let destination = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &destination)?;
        } else {
            std::fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}

/// Today's UTC date as YYYY-MM-DD (civil-from-days, Howard Hinnant).
fn today() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let days = i64::try_from(seconds / 86_400).unwrap_or(0) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
