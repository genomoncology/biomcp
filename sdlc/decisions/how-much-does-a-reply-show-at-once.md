# How much does a reply show at once?

**Answer:** Just enough, with the next command that goes deeper. The densest, most useful facts sit at the top of the command tree, and bulky or rare data sits deepest. Each command has a size limit that its cases enforce.

There are four layers: a search header, a card, named sections, and pages or links to other entities.

- Facts from the source that owns the identity go on the card. Facts from another source or request go in a section.
- A list that can grow is capped, with its total and a next step. A list of other entities becomes a link to their own search.
- Entities refer to each other only by ID and label.
- A missing optional value means the source has none, never "not requested".

BioData records stay complete and know nothing of these layers. The layers live in BioMCP's reply types. Choosing row fields with `--fields` narrows a reply; it doesn't add a layer.

**Why:** Ian, October 23 and 24, 2026: the ideal is speed and progressive disclosure. An agent pays for every reply again on each turn.
