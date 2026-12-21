# How does BioMCP read phenotypes?

**Answer:** By exact HPO term. HPO is the default for the card, synonyms and cross-references, and Monarch gives the hierarchy, diseases and genes. OLS gives the full list of ancestors. Asking HPO for a Monarch section is refused before any request.

A set of HPO terms may be ranked against genes or diseases, but only as Monarch's own list: its score, the measure's name and its 50-row limit are shown. BioMCP does no ranking of its own.

Translations are left out.

**Why:** The PM's rulings, October 26, 2026. Ranking was first refused because it reads like a diagnosis. It came back as the source's own stated result when real questions needed it.
