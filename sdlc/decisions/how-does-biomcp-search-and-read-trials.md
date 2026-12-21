# How does BioMCP search and read trials?

**Answer:** ClinicalTrials.gov is the default, and its own search decides what matches.

- **Gene and variant options are discovery aids.** They send checked text, and other spellings of a protein change unless `--exact-term`. The reply names the fields and words searched. `--criteria` searches eligibility text. BioMCP never decides that a trial [requires or excludes](does-biomcp-match-patients-to-trials.md) anything. There are no therapy-line options.
- **`--condition` searches conditions only.** Plain words search the registry's general text.
- **Age:** a missing bound counts as no limit, because the registry defines it so. A malformed one never does.
- **Facility and distance** are separate filters over the whole trial. Asking for both is refused, because the registry can't tie them to one site.
- **A trial ID with other filters** searches with all of them, so no filter is silently ignored.
- **NCI is a separate source.** It needs the user's key, keeps its own statuses and counts, and never mixes with or stands in for ClinicalTrials.gov. A disease filter there needs an NCIt code.
- **Sections page** by whole records or characters. No criterion is split by guessing at headings.
- **Registry update dates** use `--updated-since` and `--updated-until`, because `--since` means publication date for articles.

**Why:** The PM's rulings, October 24, 2026. A filter sent to the wrong field returns a believable zero, which was 0.9's worst fault.
