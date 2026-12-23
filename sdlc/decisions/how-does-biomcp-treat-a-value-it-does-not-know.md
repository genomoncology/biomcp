# What does BioMCP do with a value it doesn't know or can't read?

**Answer:** It depends on whether BioMCP calculates with it.

1. **A value from the publisher's own vocabulary** (a code, label, status, category, date or named assembly) that BioMCP doesn't recognize is kept as the publisher wrote it, with no problem raised.
2. **A value BioMCP calculates, fetches, joins or links with** (a coordinate, count, sequence, genome build or identifier) is refused when it can't be read, with a problem naming the field. BioMCP never guesses one.
3. **When one value does both jobs,** the reply keeps the text and leaves the calculated value empty with its problem. The publisher's text is never lost.

Numbers keep the publisher's exact unit or code beside them and are never converted. An unstated unit stays absent. A stated unit that can't be read rejects that quantity. Raw text and marker values, such as NCI's age 999, stay as they are.

**Why:** Ian, December 12, 2026: "Agree with BioMCP recommendations." The case was `get variant "TP53 R213X"`: the registry said the build was `NCBI36`, and BioMCP dropped it. Two others were rejected: keep text everywhere, and keep text only in whole records. The unit rule rests on the publishers' own field definitions (HPA, SEER, NCI and openFDA, October 29, 2026).
