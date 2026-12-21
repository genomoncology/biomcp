# How does BioMCP read a cancer study?

**Answer:** As cBioPortal states it: the study, its profiles, sample lists and files, and rows or counts for a named gene. `sync cbioportal-studies` keeps the catalog locally. BioMCP [computes no statistics of its own](what-does-biomcp-leave-out.md).

An aggregate over every gene is not offered. cBioPortal has no per-gene filter for it, and one study's reply is 4.2 MB.

A study's own license link is shown as a notice. Studies whose text limits their purpose are left out [when hosted](which-sources-may-the-hosted-service-use.md).

**Why:** Ian's boundary of October 25, 2026, and the PM's rulings of October 26, 2026.
