---
title: Error and exit codes
head:
  - tag: title
    content: BioMCP exit codes and error codes
description: What each BioMCP exit code means and what a script or agent should do next.
goal: Find what a BioMCP exit code means and what to do next.
reader: A developer or agent scripting BioMCP
kind: reference
verified: 2026-12-21
---

BioMCP sets each command's exit code from the reply's `status`. A script can branch on the exit code without reading the output.

| Exit code | Status | Meaning |
| --- | --- | --- |
| 0 | Success | The command finished with status `complete` or `partial`. A partial reply's `incomplete` list names what it is missing and where; read it and the source outcomes. [How status is decided](/reference/envelope/#how-status-is-decided) gives the rules. |
| 1 | Absent | The command finished and the sources returned no matching record. Status `absent`. This is the answer for that source, query and filters, not proof that the thing does not exist. |
| 2 | Usage | The arguments were wrong, a selector is retired, or a [pool](/concepts/glossary/#pool) cursor does not match its search. A rejected ClinicalTrials.gov continuation request can also return this code. The error names a code such as `usage.arguments` and often the replacement command. |
| 3 | Expired | A retained pool or snapshot expired. The reply carries the command that restarts the search. |
| 4 | Failed | No source the command needed answered: each failed or was skipped. Status `failed`. Each source outcome names its reason, such as `deadline-exceeded` or `rejected`. |
| 5 | Local | A local step failed: the configuration file, the cache, a saved file or writing the output. The error code is `local.failure`. |

Read [results](/results/) for the reply envelope and [troubleshooting](/troubleshooting/) for the common failures.
