# How are review findings weighed?

**Answer:** An outside review supplies leads. Confirm each claim against the code or the source before accepting it.

A finding about the hosted service is judged on the real path, where BioMCP sits on loopback behind the hosting front end. One that needs a raw socket or a forged header is fixed in the docs or cheaply. One that reaches through the front end keeps its full weight.

Small faults count too, including ones no user sees.

**Why:** Ian, November 10, 2026, asked to "chase down and hunt down every remaining problem from a maintainability perspective, from a usability and accuracy perspective". On small faults, November 6, 2026: "if there are any cosmetic issues that we can get done, prioritize them and work on them." The path rule is the PM's, from the same review.
