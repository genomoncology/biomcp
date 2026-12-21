# What is the release run for?

**Answer:** Confirming a candidate, never finding its faults. Each release section has one command, runs alone against main on its real host, and passes before a candidate is cut. Nothing runs for the first time in the release: a proof only the release would run moves earlier.

When a section fails, only that section runs again. A fix that touches only tooling reruns its own section, and a product change means a new candidate. A change to a section's tooling is finished only when that section has passed from end to end on its real host. Publishing commands do nothing until the tag, with read-only checks before it.

**Why:** Ian, November 5, 2026: "All the bugs should be found before the release process ... just run that particular part till it's done." One candidate had turned up nine problems, one run at a time, and eight were in release tooling.
