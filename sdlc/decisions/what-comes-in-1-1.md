# What is 1.1 for?

**Answer:** Datasets, documents, and saved work kept in the cloud for each hosted account, in one SQLite file per account. Saved searches, lists and notes on a person's own computer shipped in 1.0. The order follows what measurement shows helps, against the last release. Saved record formats belong to BioMCP, not BioData. New sources come from [the running list](../planning/sources-to-add.md) once Ian has weighed what an evaluation shows is missing.

1.1 is also where breaking changes go. [A 1.0.x release makes none on purpose](does-biomcp-keep-old-names-and-formats-working.md), and 1.1's release notes list each one with what to use instead. Waiting so far:

- Stop [finding a gene by dropping a leading "c"](does-biomcp-guess-meaning-from-text.md), as in cMYC, which no source states. Count first [how often it is wrong](../ideas.md).

The website isn't part of any version. It changes on its own.

**Why:** Ian put datasets in 1.1 on November 11, 2026, and separated the website from versions on December 21. On the order: "BioMCP has got to be more efficient and effective, or else it's not worth the time." On state, he named "using S3 buckets or SQLite for managing data". On sources, November 5, 2026: an evaluation comes first, then he decides. On breaking changes, December 21, 2026: "that's what 1.1 will be for."
