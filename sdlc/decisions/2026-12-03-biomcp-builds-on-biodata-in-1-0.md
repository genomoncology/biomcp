# BioMCP builds on BioData, as part of 1.0

Date: 2026-12-03. Decided by: Ian.

Ian, 2026-12-03, after the automated lab's BioData review: "the whole project was based on the idea of we're building everything on biodata. Why wouldn't we build everything on biodata?" And: "Let's go ahead and pause all of like the agent runs and stuff, and let's go ahead and prioritize everything that needs to get fixed for the bio MCP thing."

- Moving BioMCP's domain types into BioData, mapping each source into BioData values first, naming fields in BioData's own words, and recording what each adapter drops are part of BioMCP 1.0, not later work.
- This replaces BioData's 2026-11-03 decision that the moves start after BioMCP 1.0. BioData's 2026-11-04 "goes idle" decision was about that day; Ian, 2026-12-03, on agents turning it into a lasting rule: "I tell you to stop doing something for a day, and it like turns into like the golden rule that should never be broken."
- The 1.0 release waits for this work. The automated lab's weighed findings (lab-business-strategy `analysis/biodata-review-2026-12/weighing.md`) set the scope: no shared trial status across registries (each keeps its own), no HGNC change to `Gene`.
