# Drugs@FDA approvals by date

Recorded unchanged from the public openFDA Drugs@FDA endpoint on 2026-12-18 by `biomcp --record`, without a key. The publisher's dataset date was 2026-12-16. Each request selects applications with any submission dated in the window, 250 per read in application number order; BioMCP keeps those whose earliest approved original (ORIG, status AP) submission falls in it.

| Window | Types | Status | Applications read | First approved in the window |
| --- | --- | --- | --- | --- |
| 2026-11-23 to 2026-11-24 | NDA, BLA | 200 | 12 | 4: NDA220740 and NDA221283 (2026-11-24), NDA220905 (WELGEMDA) and NDA221325 (2026-11-23) |
| 2026-11-23 | all | 200 | 15 | 8: six ANDAs, NDA220905 and NDA221325 |
| 2026-12-09 to 2026-12-13 | all | 200 | 17 | none; every submission dated in the window belongs to an application approved earlier |
| 2026-12-12 to 2026-12-13 | all | 404 | none | none; openFDA answers "No matches found!" |

The counts and rows were computed separately from replies fetched with curl the same day.
